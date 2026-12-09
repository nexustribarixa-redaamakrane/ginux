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

static CONSOLE_CAPABILITY: AtomicU64 = AtomicU64::new(0);
static EXIT_STATUS: AtomicU64 = AtomicU64::new(u64::MAX);

pub(crate) fn reset() {
    CONSOLE_CAPABILITY.store(0, Ordering::Release);
    EXIT_STATUS.store(u64::MAX, Ordering::Release);
}

pub(crate) fn set_console_capability(handle: u64) {
    CONSOLE_CAPABILITY.store(handle, Ordering::Release);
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

pub(crate) fn handle_svc(frame: &mut ExceptionFrame) {
    let operation = frame.regs[8];
    let capability = frame.regs[0];
    let first = frame.regs[1];
    let second = frame.regs[2];
    let result = match operation {
        NATIVE_CONTROL_DISCOVERY_OPERATION => crate::control_abi::DISCOVERY_WORD,
        NATIVE_CONSOLE_WRITE_OPERATION => console_write(capability, first, second),
        NATIVE_CONTROL_DESCRIPTOR_OPERATION => write_descriptor(first, second),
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
