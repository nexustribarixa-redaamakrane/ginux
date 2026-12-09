//! Native ABI probe for AArch64: entered at EL0 with the `NativeToolBootV0`
//! boot record in x19, uses `svc #0x80` for discovery, descriptor,
//! capability-checked console writes and exit.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const BOOT_MAGIC: u64 = 0x4754_4f4f_4c5f_5630;
const CONTROL_VERSION: u64 = 4;
const REQUIRED_FEATURES: u64 = (1 << 0) | (1 << 4) | (1 << 10);

const DISCOVERY_OPERATION: u64 = 0;
const EXIT_OPERATION: u64 = 2;
const CONSOLE_WRITE_OPERATION: u64 = 9;
const DESCRIPTOR_OPERATION: u64 = 10;

#[repr(C)]
struct BootRecord {
    magic: u64,
    version: u16,
    size: u16,
    root_capability: u64,
    console_capability: u64,
    text_size: u64,
    text: [u8; 128],
}

unsafe fn call(operation: u64, capability: u64, first: u64, second: u64) -> u64 {
    let mut result = capability;
    core::arch::asm!(
        "svc #0x80",
        in("x8") operation,
        inlateout("x0") capability => result,
        in("x1") first,
        in("x2") second,
        options(nostack),
    );
    result
}

fn write(bytes: &[u8], console: u64) {
    unsafe {
        call(
            CONSOLE_WRITE_OPERATION,
            console,
            bytes.as_ptr() as u64,
            bytes.len() as u64,
        );
    }
}

fn exit(status: u64) -> ! {
    unsafe {
        call(EXIT_OPERATION, 0, status, 0);
    }
    loop {
        core::hint::spin_loop();
    }
}

global_asm!(
    r#"
.section .text._start
.global _start
_start:
    mov x0, x19
    bl ginux_native_main
1:  b 1b
"#
);

#[no_mangle]
extern "C" fn ginux_native_main(record: *const BootRecord) -> ! {
    let Some(record) = (unsafe { record.as_ref() }) else {
        exit(1);
    };
    if record.magic != BOOT_MAGIC
        || record.version != 1
        || record.size as usize != core::mem::size_of::<BootRecord>()
        || record.console_capability == 0
        || record.text_size as usize > record.text.len()
    {
        exit(1);
    }
    let discovery = unsafe { call(DISCOVERY_OPERATION, 0, 0, 0) };
    if ((discovery >> 16) & 0xffff) != CONTROL_VERSION
        || (discovery & REQUIRED_FEATURES) != REQUIRED_FEATURES
    {
        exit(1);
    }
    let mut descriptor = [0u8; 16];
    let written = unsafe {
        call(
            DESCRIPTOR_OPERATION,
            0,
            descriptor.as_mut_ptr() as u64,
            descriptor.len() as u64,
        )
    };
    if written != 16 || u16::from_le_bytes([descriptor[4], descriptor[5]]) != CONTROL_VERSION as u16
    {
        exit(1);
    }
    write(b"native-echo: ", record.console_capability);
    write(
        &record.text[..record.text_size as usize],
        record.console_capability,
    );
    write(b"\n", record.console_capability);
    exit(0)
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    exit(1)
}
