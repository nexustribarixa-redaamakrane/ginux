//! Real kernel stack tracing and source-aware symbolization.
//!
//! A panic captures the live RIP, RSP, and RBP and walks the x86-64 frame
//! pointer chain emitted by the kernel build. Every captured return address is
//! resolved against the symbol and line tables generated from the linked
//! image's CodeView/PDB debug information. The tables are linked into the
//! kernel image itself, so a stripped binary still names the source file and
//! line for each frame; no external symbol file is read at runtime and no
//! frame is synthesized.
//!
//! The image is relocated as one unit by the UEFI loader, so the tables store
//! link-time `.text` offsets and are rebased at runtime from the address of
//! [`ginux_stack_anchor`].

use crate::stack_symbols;

/// Maximum number of frames reported for one panic or debugger backtrace.
pub const MAX_FRAMES: usize = 32;

/// Fixed capacities shared with the generated tables and the bootstrap
/// placeholder. Keeping the array lengths constant keeps the tracer's machine
/// code independent of the table contents, so a regenerated table never
/// invalidates the addresses it describes.
pub const LINE_CAPACITY: usize = 65_536;
pub const FUNCTION_CAPACITY: usize = 4_096;
pub const FILE_CAPACITY: usize = 256;

/// One reported stack frame.
#[derive(Clone, Copy)]
pub struct Frame {
    pub address: u64,
    pub function: Option<&'static str>,
    pub file: Option<&'static str>,
    pub line: u32,
}

impl Frame {
    pub const EMPTY: Frame = Frame {
        address: 0,
        function: None,
        file: None,
        line: 0,
    };
}

/// Address of a distinctive kernel function used to compute the image slide.
///
/// The generated tables record the link-time address of this symbol. At
/// runtime the difference between this address and the recorded one is the
/// relocation applied to the whole UEFI image.
#[no_mangle]
#[inline(never)]
pub extern "C" fn ginux_stack_anchor() -> usize {
    // The body is never executed for tracing; it exists so the linker and the
    // PDB keep a real, non-folded function at a known address.
    core::hint::black_box(0x0067_696e_7578)
}

/// The generated metadata is data, not an immediate. Reading it through an
/// opaque pointer keeps the tracer's instruction encoding identical between a
/// placeholder build and a fully generated build, which is what makes the
/// build-time address table and the final `.text` layout agree.
fn meta() -> &'static stack_symbols::StackMeta {
    core::hint::black_box(&stack_symbols::STACK_META)
}

fn image_slide() -> u64 {
    (ginux_stack_anchor as *const () as usize as u64).wrapping_sub(meta().anchor_link)
}

fn text_runtime_start() -> u64 {
    meta().text_link.wrapping_add(image_slide())
}

fn runtime_address(offset: u32) -> u64 {
    text_runtime_start().wrapping_add(u64::from(offset))
}

fn file_name(index: u16) -> Option<&'static str> {
    let names = &stack_symbols::STACK_FILE_NAMES;
    let name = names.get(usize::from(index))?;
    (!name.is_empty()).then_some(*name)
}

fn line_at(offset: u32) -> Option<&'static stack_symbols::StackLine> {
    let lines = &stack_symbols::STACK_LINES;
    let mut low = 0_usize;
    let mut high = lines.len();
    while low < high {
        let middle = low + (high - low) / 2;
        if lines[middle].offset <= offset {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    let row = lines.get(low.checked_sub(1)?)?;
    (row.offset != u32::MAX && row.offset <= offset).then_some(row)
}

fn function_at(offset: u32) -> Option<&'static stack_symbols::StackFunction> {
    let functions = &stack_symbols::STACK_FUNCTIONS;
    let mut low = 0_usize;
    let mut high = functions.len();
    while low < high {
        let middle = low + (high - low) / 2;
        if functions[middle].start <= offset {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    // Nested functions (closures and inlined helpers) can start inside an
    // enclosing function, so walk back until a range actually contains the
    // address instead of trusting only the nearest start.
    let mut index = low;
    let mut inspected = 0_usize;
    while index != 0 && inspected < 16 {
        index -= 1;
        inspected += 1;
        let function = &functions[index];
        if function.start == u32::MAX {
            continue;
        }
        if function.end > function.start && offset >= function.end {
            continue;
        }
        if !function.name.is_empty() {
            return Some(function);
        }
    }
    None
}

fn text_offset(address: u64) -> Option<u32> {
    let start = text_runtime_start();
    let offset = address.wrapping_sub(start);
    (address >= start && offset < meta().text_size).then_some(offset as u32)
}

fn function_for_address(address: u64) -> Option<&'static stack_symbols::StackFunction> {
    function_at(text_offset(address)?)
}

/// Returns the compiler-recorded offset from a function's RBP to the saved
/// caller RBP.
///
/// This UEFI build uses the Windows x64 ABI with forced frame pointers. LLVM
/// places the frame record at a function-specific offset instead of always
/// storing it at `[RBP]`; the generated function table records that real offset
/// from CodeView's `S_FRAMEPROC`, so the walk follows the actual chain. Public
/// code symbols without `S_FRAMEPROC` return `None`, which stops the walk
/// rather than reading a guessed stack slot.
fn frame_record_offset(address: u64) -> Option<usize> {
    function_for_address(address).and_then(|function| {
        (function.frame_offset != u32::MAX).then_some(function.frame_offset as usize)
    })
}

/// Resolves one runtime address to a function, source file, and line.
pub fn symbolize(address: u64) -> Frame {
    let Some(offset) = text_offset(address) else {
        return Frame {
            address,
            function: None,
            file: None,
            line: 0,
        };
    };
    let line = line_at(offset);
    Frame {
        address,
        function: function_at(offset).map(|function| function.name),
        file: line.and_then(|row| file_name(row.file)),
        line: line.map_or(0, |row| row.line),
    }
}

/// Finds the first embedded function whose name contains `needle`.
///
/// Returns the real runtime entry address and the function name. The debugger
/// uses this to resolve a symbol search without consulting any external file.
pub fn find_function(needle: &[u8]) -> Option<(&'static str, u64)> {
    if needle.is_empty() {
        return None;
    }
    stack_symbols::STACK_FUNCTIONS
        .iter()
        .take_while(|function| function.start != u32::MAX)
        .find(|function| {
            !function.name.is_empty()
                && function
                    .name
                    .as_bytes()
                    .windows(needle.len())
                    .any(|window| window == needle)
        })
        .map(|function| (function.name, runtime_address(function.start)))
}

/// Walks the live frame-pointer chain and symbolizes each return address.
///
/// `bounds` returns the mapped kernel stack range that contains an address, or
/// `None` when the address is not on a known kernel stack. The frame chain is
/// only followed inside such a range, so a corrupt frame pointer cannot make
/// the tracer read unrelated memory.
pub fn walk(
    rip: u64,
    rbp: u64,
    bounds: fn(usize) -> Option<(usize, usize)>,
    frames: &mut [Frame],
) -> usize {
    let Some(first) = frames.first_mut() else {
        return 0;
    };
    *first = symbolize(rip);
    let mut count = 1;
    let mut frame = rbp as usize;
    let mut address = rip;
    let alignment = core::mem::align_of::<u64>();
    while count < frames.len() {
        let Some((low, high)) = bounds(frame) else {
            break;
        };
        if frame < low || !frame.is_multiple_of(alignment) {
            break;
        }
        let Some(offset) = frame_record_offset(address) else {
            break;
        };
        let Some(record) = frame.checked_add(offset) else {
            break;
        };
        let Some(record_end) = record.checked_add(16) else {
            break;
        };
        if record < low || record % alignment != 0 || record_end > high {
            break;
        }
        // SAFETY: `bounds` proved this frame record lies inside a mapped kernel
        // stack, and the range was checked to contain both words we read.
        let (next, return_address) = unsafe {
            (
                core::ptr::read_volatile(record as *const u64),
                core::ptr::read_volatile((record + 8) as *const u64),
            )
        };
        if return_address == 0 {
            break;
        }
        frames[count] = symbolize(return_address);
        count += 1;
        let next = next as usize;
        if next <= frame {
            break;
        }
        frame = next;
        address = return_address;
    }
    count
}

/// Reads the current instruction, stack, and frame pointers.
#[inline(always)]
pub fn read_registers() -> (u64, u64, u64) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: the reads only inspect live architectural registers and do not
    // touch memory.
    unsafe {
        let rip: u64;
        let rsp: u64;
        let rbp: u64;
        core::arch::asm!(
            "lea {rip}, [rip]",
            "mov {rsp}, rsp",
            "mov {rbp}, rbp",
            rip = out(reg) rip,
            rsp = out(reg) rsp,
            rbp = out(reg) rbp,
            options(nomem, nostack, preserves_flags)
        );
        (rip, rsp, rbp)
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: the reads only inspect live architectural registers and do not
    // touch memory.
    unsafe {
        let pc: u64;
        let sp: u64;
        let fp: u64;
        core::arch::asm!(
            "adr {pc}, .",
            "mov {sp}, sp",
            "mov {fp}, x29",
            pc = out(reg) pc,
            sp = out(reg) sp,
            fp = out(reg) fp,
            options(nomem, nostack, preserves_flags)
        );
        (pc, sp, fp)
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        (0, 0, 0)
    }
}
