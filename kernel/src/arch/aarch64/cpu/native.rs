//! Native host ABI gate over `svc #0x80` - AArch64 bring-up subset.
//!
//! Tools enter with the `NativeToolBootV0` boot record in `x19`, use `x8` for
//! the operation and `x0..x3` for (capability, first, second), and receive the
//! result in `x0`. The Linux compatibility gate keeps `svc #0`.

use super::architecture::ExceptionFrame;
use core::sync::atomic::{AtomicU64, Ordering};

pub(crate) const NATIVE_SVC_IMMEDIATE: u64 = 0x80;

const NATIVE_CALL_FAILED: u64 = u64::MAX - 2;
const NATIVE_SERVICE_EXIT_OPERATION: u64 = 2;
const NATIVE_CONSOLE_WRITE_OPERATION: u64 = 9;
const NATIVE_CONTROL_DESCRIPTOR_OPERATION: u64 = 10;
const NATIVE_CONTROL_DISCOVERY_OPERATION: u64 = 0;
const NATIVE_HOST_INSPECT_OPERATION: u64 = 32;
const NATIVE_DOMAIN_CONTROL_OPERATION: u64 = 33;
const NATIVE_DOMAIN_SPAWN_TOOL: u64 = 17;
const NATIVE_DOMAIN_SPAWN_TOOL_QUERY: u64 = 18;
const NATIVE_DOMAIN_HOST_SHUTDOWN: u64 = 4;
const NATIVE_DOMAIN_HOST_REBOOT: u64 = 16;
const SPAWN_BLOCK_TOKEN: u64 = 0x5350_4157; // "SPAW"

static CONSOLE_CAPABILITY: AtomicU64 = AtomicU64::new(0);
static HOST_MANAGE_CAPABILITY: AtomicU64 = AtomicU64::new(0);
static EXIT_STATUS: AtomicU64 = AtomicU64::new(u64::MAX);
static SYSCALL_TRACE: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);
static SYSCALL_TRACE_COUNT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn set_syscall_trace(enabled: bool) {
    SYSCALL_TRACE_COUNT.store(0, Ordering::Release);
    SYSCALL_TRACE.store(enabled, Ordering::Release);
}

/// Bounded diagnostic trace for the opt-in controller probe.
pub(crate) fn trace_syscall(number: u64, first: u64, second: u64) {
    if !SYSCALL_TRACE.load(Ordering::Acquire) {
        return;
    }
    let count = SYSCALL_TRACE_COUNT.fetch_add(1, Ordering::Relaxed);
    if count < 64 {
        crate::serial_write("trace sys=");
        crate::serial_write_u64(number);
        crate::serial_write(" a0=");
        crate::serial_write_u64(first);
        crate::serial_write(" a1=");
        crate::serial_write_u64(second);
        crate::serial_write("\r\n");
    }
}

pub(crate) fn reset() {
    CONSOLE_CAPABILITY.store(0, Ordering::Release);
    HOST_MANAGE_CAPABILITY.store(0, Ordering::Release);
    EXIT_STATUS.store(u64::MAX, Ordering::Release);
}

pub(crate) fn set_console_capability(handle: u64) {
    CONSOLE_CAPABILITY.store(handle, Ordering::Release);
}

pub(crate) fn set_host_manage_capability(handle: u64) {
    HOST_MANAGE_CAPABILITY.store(handle, Ordering::Release);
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
    // The suspended caller resumes from the block with x0 = 0.
    frame.regs[0] = 0;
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
        3 => {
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
        NATIVE_DOMAIN_CONTROL_OPERATION => Some(domain_control(capability, first)),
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
        NATIVE_CONTROL_DESCRIPTOR_OPERATION => write_descriptor(first, second),
        NATIVE_DOMAIN_CONTROL_OPERATION if first == NATIVE_DOMAIN_SPAWN_TOOL => {
            if !stage_spawn(frame, capability, second) {
                frame.regs[0] = NATIVE_CALL_FAILED;
            }
            return;
        }
        NATIVE_HOST_INSPECT_OPERATION => host_inspect(capability, first),
        NATIVE_DOMAIN_CONTROL_OPERATION => domain_control(capability, first),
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
