//! Native spawn probe: requests `native/base-echo` through the deferred
//! SPAWN_TOOL trap, suspends, and validates the QUERY outcome after the
//! kernel managed loop has run the child.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const BOOT_MAGIC: u64 = 0x4754_4f4f_4c5f_5630;
const DISCOVERY_OPERATION: u64 = 0;
const EXIT_OPERATION: u64 = 2;
const CONSOLE_WRITE_OPERATION: u64 = 9;
const DESCRIPTOR_OPERATION: u64 = 10;
const DOMAIN_CONTROL_OPERATION: u64 = 33;
const SPAWN_TOOL: u64 = 17;
const SPAWN_TOOL_QUERY: u64 = 18;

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

#[repr(C)]
struct SpawnRequest {
    size: u32,
    version: u16,
    reserved: u16,
    path_address: u64,
    path_size: u64,
    text_address: u64,
    text_size: u64,
    exit_status_address: u64,
}

static PATH: &[u8] = b"native/base-echo";
static TEXT: &[u8] = b"child spawned";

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

fn write_decimal(mut value: u64, console: u64) {
    let mut digits = [0u8; 20];
    let mut count = 0;
    if value == 0 {
        digits[0] = b'0';
        count = 1;
    }
    while value != 0 {
        digits[count] = b'0' + (value % 10) as u8;
        value /= 10;
        count += 1;
    }
    let mut out = [0u8; 20];
    for index in 0..count {
        out[index] = digits[count - 1 - index];
    }
    write(&out[..count], console);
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
    bl ginux_spawn_main
    brk #0
"#
);

#[no_mangle]
extern "C" fn ginux_spawn_main(record: *const BootRecord) -> ! {
    let Some(record) = (unsafe { record.as_ref() }) else {
        exit(1);
    };
    if record.magic != BOOT_MAGIC
        || record.version != 1
        || record.size as usize != core::mem::size_of::<BootRecord>()
        || record.console_capability == 0
        || record.root_capability == 0
    {
        exit(1);
    }
    let discovery = unsafe { call(DISCOVERY_OPERATION, 0, 0, 0) };
    if ((discovery >> 16) & 0xffff) != 4 {
        exit(1);
    }
    let mut descriptor = [0u8; 16];
    if unsafe {
        call(
            DESCRIPTOR_OPERATION,
            0,
            descriptor.as_mut_ptr() as u64,
            descriptor.len() as u64,
        )
    } != 16
    {
        exit(1);
    }
    let request = SpawnRequest {
        size: core::mem::size_of::<SpawnRequest>() as u32,
        version: 0,
        reserved: 0,
        path_address: PATH.as_ptr() as u64,
        path_size: PATH.len() as u64,
        text_address: TEXT.as_ptr() as u64,
        text_size: TEXT.len() as u64,
        exit_status_address: 0,
    };
    // Blocks inside the kernel until the managed loop completes the child.
    let staged = unsafe {
        call(
            DOMAIN_CONTROL_OPERATION,
            record.root_capability,
            SPAWN_TOOL,
            &request as *const SpawnRequest as u64,
        )
    };
    if staged != 0 {
        write(b"a64-spawn: stage failed\r\n", record.console_capability);
        exit(1);
    }
    let outcome = unsafe {
        call(
            DOMAIN_CONTROL_OPERATION,
            record.root_capability,
            SPAWN_TOOL_QUERY,
            0,
        )
    };
    write(b"a64-spawn: outcome=", record.console_capability);
    write_decimal(outcome, record.console_capability);
    write(b"\r\n", record.console_capability);
    exit(if outcome == 1 { 0 } else { 1 })
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    exit(1)
}
