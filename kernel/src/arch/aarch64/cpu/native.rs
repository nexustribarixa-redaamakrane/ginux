//! Native host ABI gate over `svc #0x80` - AArch64 bring-up subset.
//!
//! Tools enter with the `NativeToolBootV0` boot record in `x19`, use `x8` for
//! the operation and `x0..x3` for (capability, first, second), and receive the
//! result in `x0`. The Linux compatibility gate keeps `svc #0`.

use super::architecture::ExceptionFrame;
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

pub(crate) const NATIVE_SVC_IMMEDIATE: u64 = 0x80;

const NATIVE_CALL_FAILED: u64 = u64::MAX - 2;
const NATIVE_SERVICE_EXIT_OPERATION: u64 = 2;
const NATIVE_CONSOLE_WRITE_OPERATION: u64 = 9;
const NATIVE_CONTROL_DESCRIPTOR_OPERATION: u64 = 10;
const NATIVE_CONTROL_DISCOVERY_OPERATION: u64 = 0;
const NATIVE_HOST_INSPECT_OPERATION: u64 = 32;
const NATIVE_DOMAIN_CONTROL_OPERATION: u64 = 33;
const NATIVE_DISPLAY_OPERATION: u64 = 40;
const NATIVE_INPUT_OPERATION: u64 = 41;
const DISPLAY_WIDTH: u32 = 1024;
const DISPLAY_HEIGHT: u32 = 768;
const DISPLAY_FORMAT: u32 = 1;

/// Memory-backed display surface: the controller's display ABI works, there is
/// just no physical scanout on the headless bring-up target.
#[repr(C, align(4096))]
struct DisplayBuffer([u8; DISPLAY_WIDTH as usize * DISPLAY_HEIGHT as usize * 4]);
static mut DISPLAY_BUFFER: DisplayBuffer =
    DisplayBuffer([0; DISPLAY_WIDTH as usize * DISPLAY_HEIGHT as usize * 4]);

pub(crate) fn display_address() -> u64 {
    core::ptr::addr_of!(DISPLAY_BUFFER) as u64
}

pub(crate) fn display_length() -> u64 {
    core::mem::size_of::<DisplayBuffer>() as u64
}

const INPUT_QUEUE: usize = 8;
static mut INPUT_EVENTS: [ginux_native_abi::NativeInputEventV0; INPUT_QUEUE] =
    [ginux_native_abi::NativeInputEventV0::EMPTY; INPUT_QUEUE];
static INPUT_READ: AtomicUsize = AtomicUsize::new(0);
static INPUT_WRITE: AtomicUsize = AtomicUsize::new(0);
static INPUT_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Seeds a deterministic input event for the native input ABI (used by the
/// graphics-service validation probe).
pub(crate) fn push_input_event(event: ginux_native_abi::NativeInputEventV0) {
    let count = INPUT_COUNT.load(Ordering::Acquire);
    if count >= INPUT_QUEUE {
        return;
    }
    let write = INPUT_WRITE.load(Ordering::Relaxed);
    unsafe {
        INPUT_EVENTS[write] = event;
    }
    INPUT_WRITE.store((write + 1) % INPUT_QUEUE, Ordering::Release);
    INPUT_COUNT.store(count + 1, Ordering::Release);
}

pub(crate) fn reset_input_events() {
    INPUT_READ.store(0, Ordering::Release);
    INPUT_WRITE.store(0, Ordering::Release);
    INPUT_COUNT.store(0, Ordering::Release);
}
const NATIVE_DOMAIN_SPAWN_TOOL: u64 = 17;
const NATIVE_DOMAIN_SPAWN_TOOL_QUERY: u64 = 18;
const NATIVE_DOMAIN_HOST_SHUTDOWN: u64 = 4;
const NATIVE_DOMAIN_HOST_REBOOT: u64 = 16;
const SPAWN_BLOCK_TOKEN: u64 = 0x5350_4157; // "SPAW"

const NATIVE_CONSOLE_READ_LINE_OPERATION: u64 = 31;
const NATIVE_ROOT_OPERATION: u64 = 17;
const NATIVE_ROOT_READ: u64 = 2;
const NATIVE_ROOT_READ_DIRECTORY: u64 = 3;

/// Returned to the EL0 entry when a nested tool suspended itself for a spawn;
/// the runner services it and resumes the tool from the saved frame.
pub(crate) const NESTED_SPAWN_SENTINEL: u64 = u64::MAX - 7;
const NESTED_SLOTS: usize = 4;

static NESTED_DEPTH: AtomicU64 = AtomicU64::new(0);
static mut NESTED_FRAMES: [ExceptionFrame; NESTED_SLOTS] = [ExceptionFrame {
    regs: [0; 31],
    sp: 0,
    elr: 0,
    spsr: 0,
    esr: 0,
    far: 0,
}; NESTED_SLOTS];
static mut NESTED_SP: [u64; NESTED_SLOTS] = [0; NESTED_SLOTS];

/// Records the runner's nesting depth so a tool's spawn request unwinds to the
/// runner instead of blocking on the scheduler.
pub(crate) fn set_nested_depth(depth: u64) {
    NESTED_DEPTH.store(depth, Ordering::Release);
}

/// Returns the saved EL0 frame and SP_EL0 of a nested tool that suspended.
pub(crate) fn take_nested_frame(slot: usize) -> Option<(ExceptionFrame, u64)> {
    if slot >= NESTED_SLOTS {
        return None;
    }
    unsafe { Some((NESTED_FRAMES[slot], NESTED_SP[slot])) }
}

static CONSOLE_CAPABILITY: AtomicU64 = AtomicU64::new(0);
static HOST_MANAGE_CAPABILITY: AtomicU64 = AtomicU64::new(0);
static DISPLAY_CAPABILITY: AtomicU64 = AtomicU64::new(0);
static INPUT_CAPABILITY: AtomicU64 = AtomicU64::new(0);
static ROOT_CAPABILITY: AtomicU64 = AtomicU64::new(0);
static EXIT_STATUS: AtomicU64 = AtomicU64::new(u64::MAX);
static SYSCALL_TRACE: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);
static SYSCALL_TRACE_COUNT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn set_syscall_trace(enabled: bool) {
    SYSCALL_TRACE_COUNT.store(0, Ordering::Release);
    SYSCALL_TRACE.store(enabled, Ordering::Release);
}

/// Bounded diagnostic trace for the opt-in controller probe.
pub(crate) fn trace_syscall(number: u64, first: u64, second: u64, fifth: u64) {
    if !SYSCALL_TRACE.load(Ordering::Acquire) {
        return;
    }
    let count = SYSCALL_TRACE_COUNT.fetch_add(1, Ordering::Relaxed);
    if count < 300 {
        crate::serial_write("trace sys=");
        crate::serial_write_u64(number);
        crate::serial_write(" a0=");
        crate::serial_write_u64(first);
        crate::serial_write(" a1=");
        crate::serial_write_u64(second);
        crate::serial_write(" a4=");
        crate::serial_write_u64(fifth);
        crate::serial_write("\r\n");
    }
}

pub(crate) fn reset() {
    CONSOLE_CAPABILITY.store(0, Ordering::Release);
    HOST_MANAGE_CAPABILITY.store(0, Ordering::Release);
    DISPLAY_CAPABILITY.store(0, Ordering::Release);
    INPUT_CAPABILITY.store(0, Ordering::Release);
    ROOT_CAPABILITY.store(0, Ordering::Release);
    EXIT_STATUS.store(u64::MAX, Ordering::Release);
    reset_input_events();
}

pub(crate) fn set_root_capability(handle: u64) {
    ROOT_CAPABILITY.store(handle, Ordering::Release);
}

/// Measured-root read (`ROOT_READ`) against the published initramfs.
/// The sub-operation arrives in the first argument and the request pointer in
/// the second (matching the x86_64 root call convention).
fn root_call(capability: u64, sub_operation: u64, request_address: u64) -> u64 {
    if capability == 0
        || capability != ROOT_CAPABILITY.load(Ordering::Acquire)
        || request_address == 0
    {
        return NATIVE_CALL_FAILED;
    }
    let mut request = [0u8; ginux_native_abi::NATIVE_ROOT_READ_REQUEST_SIZE as usize];
    unsafe {
        core::ptr::copy_nonoverlapping(
            request_address as *const u8,
            request.as_mut_ptr(),
            request.len(),
        );
    }
    // The v4 root requests carry the control ABI version (4).
    if u32::from_le_bytes(request[0..4].try_into().unwrap())
        != ginux_native_abi::NATIVE_ROOT_READ_REQUEST_SIZE
        || u16::from_le_bytes(request[4..6].try_into().unwrap()) != 4
        || request[6..8] != [0, 0]
    {
        return NATIVE_CALL_FAILED;
    }
    let word = |offset: usize| u64::from_le_bytes(request[offset..offset + 8].try_into().unwrap());
    let (path_address, path_size, offset, output_address, output_size) =
        (word(8), word(16), word(24), word(32), word(40));
    let Ok(path_size) = usize::try_from(path_size) else {
        return NATIVE_CALL_FAILED;
    };
    if path_size == 0 || path_size > 255 || output_address < 4096 || output_size == 0 {
        return NATIVE_CALL_FAILED;
    }
    let mut path = [0u8; 255];
    unsafe {
        core::ptr::copy_nonoverlapping(path_address as *const u8, path.as_mut_ptr(), path_size);
    }
    let Ok(offset) = usize::try_from(offset) else {
        return NATIVE_CALL_FAILED;
    };
    if sub_operation == NATIVE_ROOT_READ {
        let output = unsafe {
            core::slice::from_raw_parts_mut(output_address as *mut u8, output_size as usize)
        };
        return match crate::initramfs::published_read(&path[..path_size], offset, output) {
            Some(read) => read as u64,
            None => NATIVE_CALL_FAILED,
        };
    }
    // READ_DIRECTORY uses the same field positions (cursor at 24, output at
    // 32, capacity at 40).
    match crate::initramfs::published_next_child_prefixed(&path[..path_size], offset) {
        Some(Some(entry)) => {
            let record_size =
                ginux_native_abi::NATIVE_ROOT_DIRECTORY_RECORD_HEADER_SIZE + entry.name.len();
            if record_size > output_size as usize {
                return NATIVE_CALL_FAILED;
            }
            let output = unsafe {
                core::slice::from_raw_parts_mut(output_address as *mut u8, record_size)
            };
            for byte in output.iter_mut() {
                *byte = 0;
            }
            output[0..4].copy_from_slice(&(record_size as u32).to_le_bytes());
            // The v4 directory record header carries the ABI version.
            output[4..6].copy_from_slice(&4u16.to_le_bytes());
            output[8..16].copy_from_slice(&(entry.next_cursor as u64).to_le_bytes());
            output[16..20].copy_from_slice(&entry.mode.to_le_bytes());
            output[20..24].copy_from_slice(&(entry.name.len() as u32).to_le_bytes());
            output[ginux_native_abi::NATIVE_ROOT_DIRECTORY_RECORD_HEADER_SIZE..]
                .copy_from_slice(entry.name);
            record_size as u64
        }
        Some(None) => 0,
        None => NATIVE_CALL_FAILED,
    }
}

pub(crate) fn set_console_capability(handle: u64) {
    CONSOLE_CAPABILITY.store(handle, Ordering::Release);
}

pub(crate) fn set_host_manage_capability(handle: u64) {
    HOST_MANAGE_CAPABILITY.store(handle, Ordering::Release);
}

pub(crate) fn set_display_capability(handle: u64) {
    DISPLAY_CAPABILITY.store(handle, Ordering::Release);
}

pub(crate) fn set_input_capability(handle: u64) {
    INPUT_CAPABILITY.store(handle, Ordering::Release);
}

pub(crate) fn take_exit_status() -> Option<u64> {
    let status = EXIT_STATUS.swap(u64::MAX, Ordering::AcqRel);
    (status != u64::MAX).then_some(status)
}

fn console_write(capability: u64, address: u64, length: u64) -> u64 {
    if capability == 0 || capability != CONSOLE_CAPABILITY.load(Ordering::Acquire) {
        return NATIVE_CALL_FAILED;
    }
    let Ok(length) = usize::try_from(length) else {
        return NATIVE_CALL_FAILED;
    };
    if length > 4096 || (address == 0 && length != 0) {
        return NATIVE_CALL_FAILED;
    }
    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, length) };
    crate::serial_write_bytes(bytes);
    length as u64
}

fn write_descriptor(address: u64, length: u64) -> u64 {
    if address == 0 || length < ginux_native_abi::NATIVE_CONTROL_DESCRIPTOR_SIZE as u64 {
        return NATIVE_CALL_FAILED;
    }
    let descriptor = ginux_native_abi::NativeControlDescriptorV4 {
        size: ginux_native_abi::NATIVE_CONTROL_DESCRIPTOR_SIZE,
        version: ginux_native_abi::NATIVE_CONTROL_ABI_VERSION,
        features: ginux_native_abi::NATIVE_CONTROL_REQUIRED_FEATURES
            | ginux_native_abi::NATIVE_CONTROL_FEATURE_PACKET_HANDOFF,
        max_buffered_console_bytes: ginux_native_abi::NATIVE_CONTROL_MAX_BUFFERED_CONSOLE_BYTES,
        reserved: 0,
    };
    unsafe {
        core::ptr::write_unaligned(
            address as *mut ginux_native_abi::NativeControlDescriptorV4,
            descriptor,
        );
    }
    ginux_native_abi::NATIVE_CONTROL_DESCRIPTOR_SIZE as u64
}

/// Copies a `NativeSpawnToolRequestV0` from the caller, stages it, and
/// suspends the caller until the managed loop completes the tool.
fn stage_spawn(frame: &mut ExceptionFrame, capability: u64, address: u64) -> bool {
    if capability == 0
        || capability != HOST_MANAGE_CAPABILITY.load(Ordering::Acquire)
        || address == 0
    {
        return false;
    }
    let mut request = [0u8; ginux_native_abi::NATIVE_SPAWN_TOOL_REQUEST_SIZE as usize];
    unsafe {
        core::ptr::copy_nonoverlapping(address as *const u8, request.as_mut_ptr(), request.len());
    }
    if u32::from_le_bytes(request[0..4].try_into().unwrap())
        != ginux_native_abi::NATIVE_SPAWN_TOOL_REQUEST_SIZE
        || u16::from_le_bytes(request[4..6].try_into().unwrap())
            != ginux_native_abi::NATIVE_SPAWN_TOOL_REQUEST_VERSION
        || request[6..8] != [0, 0]
    {
        return false;
    }
    let word = |offset: usize| u64::from_le_bytes(request[offset..offset + 8].try_into().unwrap());
    let (path_address, path_size, text_address, text_size) =
        (word(8), word(16), word(24), word(32));
    let (Ok(path_size), Ok(text_size)) = (usize::try_from(path_size), usize::try_from(text_size))
    else {
        return false;
    };
    if path_size == 0 || path_size > 255 || text_size > ginux_native_abi::NATIVE_TOOL_MAX_TEXT_SIZE
    {
        return false;
    }
    let mut path = [0u8; 255];
    let mut text = [0u8; ginux_native_abi::NATIVE_TOOL_MAX_TEXT_SIZE];
    unsafe {
        core::ptr::copy_nonoverlapping(path_address as *const u8, path.as_mut_ptr(), path_size);
        if text_size != 0 {
            core::ptr::copy_nonoverlapping(text_address as *const u8, text.as_mut_ptr(), text_size);
        }
    }
    if !super::stage_tool_spawn_request(&path[..path_size], &text[..text_size]) {
        return false;
    }
    // The suspended caller resumes with x0 = 0.
    frame.regs[0] = 0;
    let depth = NESTED_DEPTH.load(Ordering::Acquire);
    if depth > 0 && depth as usize <= NESTED_SLOTS {
        // A tool run by the managed loop wants to spawn: save its EL0 frame
        // and unwind to the runner, which runs the child and resumes us.
        let slot = depth as usize - 1;
        let sp: u64;
        unsafe {
            core::arch::asm!("mrs {}, sp_el0", out(reg) sp, options(nostack, preserves_flags));
            NESTED_FRAMES[slot] = *frame;
            NESTED_SP[slot] = sp;
        }
        return super::linux_syscall::return_to_kernel(frame, NESTED_SPAWN_SENTINEL);
    }
    crate::scheduler::aarch64_block_current(frame, SPAWN_BLOCK_TOKEN);
    true
}

/// Maps a Linux control descriptor to its capability handle.
pub(crate) fn capability_for_descriptor(descriptor: u64) -> Option<u64> {
    match descriptor {
        1 | 2 => {
            let capability = CONSOLE_CAPABILITY.load(Ordering::Acquire);
            (capability != 0).then_some(capability)
        }
        3..=7 => {
            // Bring-up: one sealed-envelope capability stands in for the
            // controller's host/root/network/display/input descriptors.
            let capability = HOST_MANAGE_CAPABILITY.load(Ordering::Acquire);
            (capability != 0).then_some(capability)
        }
        _ => None,
    }
}

/// Bridges `ioctl(/dev/ginuxctl, GINUX_CONTROL_IOCTL, request)` to the native
/// operations. Returns `None` when the caller was suspended and its frame
/// already holds the resumed context.
pub(crate) fn dispatch_ioctl(
    frame: &mut ExceptionFrame,
    descriptor: u64,
    request_address: u64,
) -> Option<u64> {
    let capability = capability_for_descriptor(descriptor)?;
    if request_address == 0 {
        return Some(NATIVE_CALL_FAILED);
    }
    let mut request = [0u8; ginux_native_abi::GINUX_CONTROL_IOCTL_SIZE as usize];
    unsafe {
        core::ptr::copy_nonoverlapping(
            request_address as *const u8,
            request.as_mut_ptr(),
            request.len(),
        );
    }
    if u32::from_ne_bytes(request[0..4].try_into().unwrap())
        != ginux_native_abi::GINUX_CONTROL_IOCTL_SIZE
        || u16::from_ne_bytes(request[4..6].try_into().unwrap())
            != ginux_native_abi::GINUX_CONTROL_IOCTL_VERSION
        || request[6..8] != [0, 0]
    {
        return Some(NATIVE_CALL_FAILED);
    }
    let operation = u64::from_ne_bytes(request[8..16].try_into().unwrap());
    let first = u64::from_ne_bytes(request[16..24].try_into().unwrap());
    let second = u64::from_ne_bytes(request[24..32].try_into().unwrap());
    match operation {
        NATIVE_CONTROL_DISCOVERY_OPERATION => Some(crate::control_abi::DISCOVERY_WORD),
        NATIVE_CONTROL_DESCRIPTOR_OPERATION => Some(write_descriptor(first, second)),
        NATIVE_CONSOLE_WRITE_OPERATION => Some(console_write(capability, first, second)),
        NATIVE_DOMAIN_CONTROL_OPERATION if first == NATIVE_DOMAIN_SPAWN_TOOL => {
            if stage_spawn(frame, capability, second) {
                None
            } else {
                Some(NATIVE_CALL_FAILED)
            }
        }
        NATIVE_HOST_INSPECT_OPERATION => Some(host_inspect(capability, first)),
        NATIVE_ROOT_OPERATION => Some(root_call(capability, first, second)),
        NATIVE_DOMAIN_CONTROL_OPERATION => Some(domain_control(capability, first)),
        NATIVE_DISPLAY_OPERATION => Some(display(capability, first, second)),
        NATIVE_INPUT_OPERATION => Some(input(capability, first, second)),
        _ => Some(NATIVE_CALL_FAILED),
    }
}

/// Host-inspect surface (`ps`/`proc`): the AArch64 host currently has exactly
/// one process, init at PID 1 with PPID 0.
fn host_inspect(capability: u64, request_address: u64) -> u64 {
    if capability == 0
        || capability != HOST_MANAGE_CAPABILITY.load(Ordering::Acquire)
        || request_address == 0
    {
        return NATIVE_CALL_FAILED;
    }
    let mut request = [0u8; ginux_native_abi::NATIVE_HOST_INSPECT_REQUEST_SIZE as usize];
    unsafe {
        core::ptr::copy_nonoverlapping(
            request_address as *const u8,
            request.as_mut_ptr(),
            request.len(),
        );
    }
    let size = u32::from_le_bytes(request[0..4].try_into().unwrap());
    let version = u16::from_le_bytes(request[4..6].try_into().unwrap());
    let command = u16::from_le_bytes(request[6..8].try_into().unwrap());
    let cursor = u64::from_le_bytes(request[8..16].try_into().unwrap());
    let output_address = u64::from_le_bytes(request[16..24].try_into().unwrap());
    let output_size = u64::from_le_bytes(request[24..32].try_into().unwrap());
    if size != ginux_native_abi::NATIVE_HOST_INSPECT_REQUEST_SIZE
        || version != ginux_native_abi::NATIVE_HOST_INSPECT_VERSION
        || output_address == 0
        || output_size < u64::from(ginux_native_abi::NATIVE_HOST_INSPECT_RECORD_SIZE)
    {
        return NATIVE_CALL_FAILED;
    }
    let mut record = ginux_native_abi::NativeHostInspectRecordV0 {
        size: ginux_native_abi::NATIVE_HOST_INSPECT_RECORD_SIZE,
        version: ginux_native_abi::NATIVE_HOST_INSPECT_VERSION,
        kind: ginux_native_abi::NATIVE_HOST_PROCESS_KIND_CONTROLLER,
        state: ginux_native_abi::NATIVE_HOST_INSPECT_STATE_READY,
        reserved: 0,
        active_threads: 1,
        pid: 1,
        parent_pid: 0,
        next_cursor: 0,
    };
    match command {
        ginux_native_abi::NATIVE_HOST_PROC_ENUMERATE => {
            if cursor != 0 {
                return 0; // end of the process list
            }
            record.next_cursor = 1;
        }
        ginux_native_abi::NATIVE_HOST_PROC_STATUS => {
            if cursor != 1 {
                return 0;
            }
        }
        _ => return NATIVE_CALL_FAILED,
    }
    let bytes = unsafe {
        core::slice::from_raw_parts(
            &record as *const ginux_native_abi::NativeHostInspectRecordV0 as *const u8,
            core::mem::size_of::<ginux_native_abi::NativeHostInspectRecordV0>(),
        )
    };
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), output_address as *mut u8, bytes.len());
    }
    u64::from(ginux_native_abi::NATIVE_HOST_INSPECT_RECORD_SIZE)
}

/// Reads one line from the PL011 into the caller's buffer, echoing input and
/// handling backspace. Returns the line length without the terminator.
fn console_read_line(capability: u64, address: u64, capacity: u64) -> u64 {
    if capability == 0
        || capability != CONSOLE_CAPABILITY.load(Ordering::Acquire)
        || address < 4096
        || capacity == 0
    {
        return NATIVE_CALL_FAILED;
    }
    let capacity = capacity as usize;
    let mut length = 0usize;
    loop {
        let Some(byte) = crate::arch::current::uart::read_byte() else {
            core::hint::spin_loop();
            continue;
        };
        match byte {
            b'\r' | b'\n' => {
                crate::serial_write_bytes(b"\r\n");
                break;
            }
            0x7f | 0x08 => {
                if length > 0 {
                    length -= 1;
                    crate::serial_write_bytes(b"\x08 \x08");
                }
            }
            _ if length < capacity => {
                unsafe {
                    core::ptr::write_volatile((address as usize + length) as *mut u8, byte);
                }
                length += 1;
                crate::serial_write_bytes(&[byte]);
            }
            _ => {}
        }
    }
    length as u64
}

fn display(capability: u64, request_address: u64, pixels_address: u64) -> u64 {
    if capability == 0
        || capability != DISPLAY_CAPABILITY.load(Ordering::Acquire)
        || request_address == 0
    {
        return NATIVE_CALL_FAILED;
    }
    let request = request_address as *mut ginux_native_abi::NativeDisplayRequestV0;
    let mut value = unsafe { core::ptr::read_unaligned(request) };
    if value.size != ginux_native_abi::NativeDisplayRequestV0::SIZE || value.version != 0 {
        return NATIVE_CALL_FAILED;
    }
    let pixels = unsafe {
        core::slice::from_raw_parts_mut(
            display_address() as *mut u32,
            (DISPLAY_WIDTH * DISPLAY_HEIGHT) as usize,
        )
    };
    match value.command {
        ginux_native_abi::NATIVE_DISPLAY_QUERY => {
            value.width = DISPLAY_WIDTH;
            value.height = DISPLAY_HEIGHT;
            value.stride = DISPLAY_WIDTH;
            value.format = DISPLAY_FORMAT;
            value.x = 0;
            value.y = 0;
            value.color = 0;
            unsafe { core::ptr::write_unaligned(request, value) };
            u64::from(ginux_native_abi::NativeDisplayRequestV0::SIZE)
        }
        ginux_native_abi::NATIVE_DISPLAY_MAP => display_address(),
        ginux_native_abi::NATIVE_DISPLAY_RESET => {
            pixels.fill(0);
            u64::from(ginux_native_abi::NativeDisplayRequestV0::SIZE)
        }
        ginux_native_abi::NATIVE_DISPLAY_WRITE_PIXEL => {
            if value.x < DISPLAY_WIDTH && value.y < DISPLAY_HEIGHT {
                pixels[(value.y * DISPLAY_WIDTH + value.x) as usize] = value.color;
                u64::from(ginux_native_abi::NativeDisplayRequestV0::SIZE)
            } else {
                NATIVE_CALL_FAILED
            }
        }
        ginux_native_abi::NATIVE_DISPLAY_FILL_RECT => {
            for row in value.y..value.y.saturating_add(value.height).min(DISPLAY_HEIGHT) {
                for column in value.x..value.x.saturating_add(value.width).min(DISPLAY_WIDTH) {
                    pixels[(row * DISPLAY_WIDTH + column) as usize] = value.color;
                }
            }
            u64::from(ginux_native_abi::NativeDisplayRequestV0::SIZE)
        }
        ginux_native_abi::NATIVE_DISPLAY_BLIT => {
            if pixels_address == 0 || value.width == 0 || value.height == 0 {
                return NATIVE_CALL_FAILED;
            }
            let scale = value.reserved.max(1);
            let src_stride = value.stride.max(value.width) as usize;
            for row in 0..value.height {
                let src_row = pixels_address as usize + row as usize * src_stride * 4;
                for column in 0..value.width {
                    let color = unsafe {
                        core::ptr::read_unaligned((src_row + column as usize * 4) as *const u32)
                    };
                    for dy in 0..scale {
                        let y = value.y + row * scale + dy;
                        if y >= DISPLAY_HEIGHT {
                            continue;
                        }
                        for dx in 0..scale {
                            let x = value.x + column * scale + dx;
                            if x >= DISPLAY_WIDTH {
                                continue;
                            }
                            pixels[(y * DISPLAY_WIDTH + x) as usize] = color;
                        }
                    }
                }
            }
            u64::from(ginux_native_abi::NativeDisplayRequestV0::SIZE)
        }
        _ => NATIVE_CALL_FAILED,
    }
}

fn input(capability: u64, event_address: u64, command: u64) -> u64 {
    if capability == 0 || capability != INPUT_CAPABILITY.load(Ordering::Acquire) {
        return NATIVE_CALL_FAILED;
    }
    match command as u16 {
        ginux_native_abi::NATIVE_INPUT_READ => {
            if event_address == 0 {
                return NATIVE_CALL_FAILED;
            }
            let count = INPUT_COUNT.load(Ordering::Acquire);
            if count == 0 {
                return 0;
            }
            let read = INPUT_READ.load(Ordering::Relaxed);
            let event = unsafe { INPUT_EVENTS[read] };
            INPUT_READ.store((read + 1) % INPUT_QUEUE, Ordering::Release);
            INPUT_COUNT.store(count - 1, Ordering::Release);
            unsafe {
                core::ptr::write_unaligned(
                    event_address as *mut ginux_native_abi::NativeInputEventV0,
                    event,
                );
            }
            u64::from(ginux_native_abi::NativeInputEventV0::SIZE)
        }
        ginux_native_abi::NATIVE_INPUT_RESET => {
            reset_input_events();
            0
        }
        _ => NATIVE_CALL_FAILED,
    }
}

fn domain_control(capability: u64, operation: u64) -> u64 {
    if capability == 0 || capability != HOST_MANAGE_CAPABILITY.load(Ordering::Acquire) {
        return NATIVE_CALL_FAILED;
    }
    match operation {
        NATIVE_DOMAIN_SPAWN_TOOL_QUERY => super::tool_spawn_result() as u64,
        NATIVE_DOMAIN_HOST_SHUTDOWN => crate::arch::current::psci::system_off(),
        NATIVE_DOMAIN_HOST_REBOOT => crate::arch::current::psci::system_reset(),
        _ => NATIVE_CALL_FAILED,
    }
}

pub(crate) fn handle_svc(frame: &mut ExceptionFrame) {
    let operation = frame.regs[8];
    let capability = frame.regs[0];
    let first = frame.regs[1];
    let second = frame.regs[2];
    let result = match operation {
        NATIVE_CONTROL_DISCOVERY_OPERATION => crate::control_abi::DISCOVERY_WORD,
        NATIVE_CONSOLE_WRITE_OPERATION => console_write(capability, first, second),
        NATIVE_CONSOLE_READ_LINE_OPERATION => console_read_line(capability, first, second),
        NATIVE_CONTROL_DESCRIPTOR_OPERATION => write_descriptor(first, second),
        NATIVE_DOMAIN_CONTROL_OPERATION if first == NATIVE_DOMAIN_SPAWN_TOOL => {
            if !stage_spawn(frame, capability, second) {
                frame.regs[0] = NATIVE_CALL_FAILED;
            }
            return;
        }
        NATIVE_HOST_INSPECT_OPERATION => host_inspect(capability, first),
        NATIVE_ROOT_OPERATION => root_call(capability, first, second),
        NATIVE_DOMAIN_CONTROL_OPERATION => domain_control(capability, first),
        NATIVE_DISPLAY_OPERATION => display(capability, first, second),
        NATIVE_INPUT_OPERATION => input(capability, first, second),
        NATIVE_SERVICE_EXIT_OPERATION => {
            EXIT_STATUS.store(first, Ordering::Release);
            if super::linux_syscall::return_to_kernel(frame, first) {
                return;
            }
            NATIVE_CALL_FAILED
        }
        _ => NATIVE_CALL_FAILED,
    };
    frame.regs[0] = result;
    // ELR_EL1 already holds the instruction after SVC.
}
