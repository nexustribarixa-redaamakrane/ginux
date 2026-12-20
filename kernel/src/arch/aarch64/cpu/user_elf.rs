//! AArch64 ELF64 user-image loader and Linux startup-stack builder.
//!
//! This is the bring-up loader used by the QEMU smoke path: it validates a
//! static ELF64 AArch64 executable, copies its `PT_LOAD` segments into a
//! dedicated user address window, and builds the Linux process startup stack
//! (`argc`, `argv`, `envp`, `auxv`). It is deliberately bounded and rejects
//! malformed images instead of trusting program headers.

/// Lowest address the loader accepts for user segments.
pub(crate) const USER_IMAGE_MIN: u64 = 0x6000_0000;
/// One past the highest address the loader accepts for user segments.
pub(crate) const USER_IMAGE_MAX: u64 = 0x7080_0000;
/// Initial user stack pointer (stack grows down from here).
pub(crate) const USER_STACK_TOP: u64 = 0x6fff_0000;
pub(crate) const USER_HEAP_BASE: u64 = 0x7100_0000;
pub(crate) const USER_HEAP_LIMIT: u64 = 0x7200_0000;
pub(crate) const USER_MMAP_BASE: u64 = 0x7300_0000;
pub(crate) const USER_MMAP_LIMIT: u64 = 0x7400_0000;

const PT_LOAD: u32 = 1;
const ET_EXEC: u16 = 2;
const ET_DYN: u16 = 3;
const EM_AARCH64: u16 = 183;
const ELFCLASS64: u8 = 2;
const ELFDATA2LSB: u8 = 1;

#[derive(Clone, Copy)]
pub(crate) struct LoadedUserImage {
    pub(crate) entry: u64,
    pub(crate) stack: u64,
}

fn read_u16(image: &[u8], offset: usize) -> Option<u16> {
    let bytes = image.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn read_u32(image: &[u8], offset: usize) -> Option<u32> {
    let bytes = image.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_u64(image: &[u8], offset: usize) -> Option<u64> {
    let bytes = image.get(offset..offset + 8)?;
    Some(u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ]))
}

fn clean_and_invalidate(start: u64, end: u64) {
    let mut address = start & !63;
    while address < end {
        unsafe {
            core::arch::asm!("dc cvau, {}", in(reg) address, options(nostack, preserves_flags));
        }
        address += 64;
    }
    unsafe {
        core::arch::asm!("dsb ish", options(nostack, preserves_flags));
    }
    let mut address = start & !63;
    while address < end {
        unsafe {
            core::arch::asm!("ic ivau, {}", in(reg) address, options(nostack, preserves_flags));
        }
        address += 64;
    }
    unsafe {
        core::arch::asm!("dsb ish", "isb", options(nostack, preserves_flags));
    }
}

/// Loads a static ELF64 AArch64 executable and builds its startup stack.
///
/// Returns `None` for any malformed, unsupported, or out-of-window image.
pub(crate) fn load(
    image: &[u8],
    argv: &[&[u8]],
    envp: &[&[u8]],
) -> Option<LoadedUserImage> {
    let entry = load_segments(image)?;
    let stack = build_startup_stack(argv, envp, USER_STACK_TOP)?;
    Some(LoadedUserImage { entry, stack })
}

/// Validates and copies the `PT_LOAD` segments, returning the entry point.
pub(crate) fn load_segments(image: &[u8]) -> Option<u64> {
    if image.get(0..4)? != b"\x7fELF" {
        return None;
    }
    if image[4] != ELFCLASS64 || image[5] != ELFDATA2LSB || image[6] != 1 {
        return None;
    }
    let e_type = read_u16(image, 16)?;
    if e_type != ET_EXEC && e_type != ET_DYN {
        return None;
    }
    if read_u16(image, 18)? != EM_AARCH64 {
        return None;
    }
    let entry = read_u64(image, 24)?;
    let phoff = read_u64(image, 32)? as usize;
    let phentsize = read_u16(image, 54)? as usize;
    let phnum = read_u16(image, 56)? as usize;
    if e_type == ET_DYN {
        // The bring-up loader has no relocation support: only fixed images.
        return None;
    }
    if phnum == 0 || phnum > 16 || phentsize < 56 {
        return None;
    }

    let mut loaded_segments = 0usize;
    for index in 0..phnum {
        let header = phoff.checked_add(index.checked_mul(phentsize)?)?;
        let p_type = read_u32(image, header)?;
        if p_type != PT_LOAD {
            continue;
        }
        let p_offset = read_u64(image, header + 8)? as usize;
        let p_vaddr = read_u64(image, header + 16)?;
        let p_filesz = read_u64(image, header + 32)? as usize;
        let p_memsz = read_u64(image, header + 40)? as usize;
        if p_filesz > p_memsz {
            return None;
        }
        let p_end = p_vaddr.checked_add(p_memsz as u64)?;
        if p_vaddr < USER_IMAGE_MIN || p_end > USER_IMAGE_MAX || p_memsz == 0 {
            return None;
        }
        let file_end = p_offset.checked_add(p_filesz)?;
        if file_end > image.len() {
            return None;
        }
        unsafe {
            let destination = p_vaddr as *mut u8;
            core::ptr::write_bytes(destination, 0, p_memsz);
            core::ptr::copy_nonoverlapping(image.as_ptr().add(p_offset), destination, p_filesz);
        }
        clean_and_invalidate(p_vaddr, p_end);
        loaded_segments += 1;
    }
    if loaded_segments == 0 || !(USER_IMAGE_MIN..USER_IMAGE_MAX).contains(&entry) {
        return None;
    }
    Some(entry)
}

#[repr(C, align(4096))]
struct ToolImage([u8; 256 * 1024]);
// One image buffer per user root so a parent tool keeps its mapping while a
// child runs in another root.
static mut TOOL_IMAGES: [ToolImage; 4] = [
    ToolImage([0; 256 * 1024]),
    ToolImage([0; 256 * 1024]),
    ToolImage([0; 256 * 1024]),
    ToolImage([0; 256 * 1024]),
];

/// Loads a measured-root native tool into the first user root.
pub(crate) fn load_measured_tool(image: &[u8]) -> Option<(u64, u64)> {
    load_measured_tool_at(0, image)
}

/// Writes a boot record into a measured-tool image buffer and returns the
/// user-visible virtual address to pass to the tool in `x19`.
pub(crate) fn write_measured_tool_record<T>(index: usize, offset: usize, record: T) -> Option<u64> {
    const TOOL_REGION: usize = 0x0020_0000;
    if index >= 4 || offset.checked_add(core::mem::size_of::<T>())? > TOOL_REGION {
        return None;
    }
    let base = unsafe { core::ptr::addr_of_mut!(TOOL_IMAGES[index].0) as u64 };
    unsafe {
        core::ptr::write_unaligned((base + offset as u64) as *mut T, record);
    }
    Some(0x0020_0000 + offset as u64)
}

/// Loads a measured-root native tool for execution at its `0x200000` link
/// address in the user root `index`. Returns `(root, entry)`.
pub(crate) fn load_measured_tool_at(index: usize, image: &[u8]) -> Option<(u64, u64)> {
    if index >= 4 {
        return None;
    }
    const TOOL_LINK: u64 = 0x0020_0000;
    if image.get(0..4)? != b"\x7fELF" || image[4] != ELFCLASS64 || image[5] != ELFDATA2LSB {
        return None;
    }
    if read_u16(image, 16)? != ET_EXEC || read_u16(image, 18)? != EM_AARCH64 {
        return None;
    }
    let entry = read_u64(image, 24)?;
    let phoff = read_u64(image, 32)? as usize;
    let phentsize = read_u16(image, 54)? as usize;
    let phnum = read_u16(image, 56)? as usize;
    if !(TOOL_LINK..TOOL_LINK + 0x20_0000).contains(&entry)
        || phnum == 0
        || phnum > 16
        || phentsize < 56
    {
        return None;
    }
    let buffer = unsafe { core::ptr::addr_of_mut!(TOOL_IMAGES[index].0) as *mut u8 };
    let capacity = 256 * 1024;
    unsafe { core::ptr::write_bytes(buffer, 0, capacity); }
    for index in 0..phnum {
        let header = phoff.checked_add(index.checked_mul(phentsize)?)?;
        if read_u32(image, header)? != PT_LOAD {
            continue;
        }
        let offset = read_u64(image, header + 8)? as usize;
        let vaddr = read_u64(image, header + 16)?;
        let filesz = read_u64(image, header + 32)? as usize;
        let memsz = read_u64(image, header + 40)? as usize;
        if filesz > memsz || vaddr < TOOL_LINK {
            return None;
        }
        let start = usize::try_from(vaddr - TOOL_LINK).ok()?;
        if start.checked_add(memsz)? > capacity || offset.checked_add(filesz)? > image.len() {
            return None;
        }
        unsafe {
            core::ptr::copy_nonoverlapping(image.as_ptr().add(offset), buffer.add(start), filesz);
        }
    }
    let root =
        unsafe { crate::arch::current::paging::map_measured_tool(index, buffer as u64, capacity) }?;
    Some((root, entry))
}

/// Builds the Linux AArch64 startup stack below `top` and returns the
/// initial SP.
pub(crate) fn build_startup_stack(argv: &[&[u8]], envp: &[&[u8]], top: u64) -> Option<u64> {
    let mut cursor = top;

    // Copy strings below the stack top, keeping the stack 16-byte aligned.
    let mut argv_pointers = [0u64; 16];
    let mut envp_pointers = [0u64; 16];
    if argv.len() > argv_pointers.len() || envp.len() > envp_pointers.len() {
        return None;
    }
    for (slot, argument) in argv_pointers.iter_mut().zip(argv.iter()) {
        let terminated = argument.len().checked_add(1)?;
        cursor = cursor.checked_sub(terminated as u64)?;
        unsafe {
            core::ptr::copy_nonoverlapping(argument.as_ptr(), cursor as *mut u8, argument.len());
            core::ptr::write((cursor as usize + argument.len()) as *mut u8, 0);
        }
        *slot = cursor;
    }
    for (slot, variable) in envp_pointers.iter_mut().zip(envp.iter()) {
        let terminated = variable.len().checked_add(1)?;
        cursor = cursor.checked_sub(terminated as u64)?;
        unsafe {
            core::ptr::copy_nonoverlapping(variable.as_ptr(), cursor as *mut u8, variable.len());
            core::ptr::write((cursor as usize + variable.len()) as *mut u8, 0);
        }
        *slot = cursor;
    }
    cursor &= !0xf;

    // Vector block: argc, argv[], NULL, envp[], NULL, auxv AT_NULL.
    let words = 1 + argv.len() + 1 + envp.len() + 1 + 2;
    let vector_bytes = (words * 8) as u64;
    let stack = cursor.checked_sub(vector_bytes)?;
    let base = stack as *mut u64;
    let mut index = 0usize;
    unsafe {
        core::ptr::write(base.add(index), argv.len() as u64);
        index += 1;
        for pointer in &argv_pointers[..argv.len()] {
            core::ptr::write(base.add(index), *pointer);
            index += 1;
        }
        core::ptr::write(base.add(index), 0);
        index += 1;
        for pointer in &envp_pointers[..envp.len()] {
            core::ptr::write(base.add(index), *pointer);
            index += 1;
        }
        core::ptr::write(base.add(index), 0);
        index += 1;
        core::ptr::write(base.add(index), 0); // AT_NULL
        index += 1;
        core::ptr::write(base.add(index), 0);
    }
    clean_and_invalidate(stack, top);
    Some(stack)
}
