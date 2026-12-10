//! Linux-ABI ioctl bridge probe: `/dev/ginuxctl` (fd 3) discovery and control
//! descriptor through `ioctl(GINUX_CONTROL_IOCTL)`.

#![no_std]
#![no_main]

use core::arch::global_asm;
use core::panic::PanicInfo;

const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_IOCTL: u64 = 29;
const GINUX_CONTROL_IOCTL: u64 = 0xc020_4701;

#[repr(C)]
struct ControlRequest {
    size: u32,
    version: u16,
    reserved: u16,
    operation: u64,
    first: u64,
    second: u64,
}

#[repr(C)]
struct HostInspectRequest {
    size: u32,
    version: u16,
    command: u16,
    cursor: u64,
    output_address: u64,
    output_size: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct HostInspectRecord {
    size: u32,
    version: u16,
    kind: u16,
    state: u16,
    reserved: u16,
    active_threads: u32,
    pid: u64,
    parent_pid: u64,
    next_cursor: u64,
}

const DISCOVERY_OPERATION: u64 = 0;
const DESCRIPTOR_OPERATION: u64 = 10;
const HOST_INSPECT_OPERATION: u64 = 32;
const HOST_PROC_ENUMERATE: u16 = 1;

unsafe fn syscall3(nr: u64, a0: u64, a1: u64, a2: u64) -> u64 {
    let ret: u64;
    core::arch::asm!(
        "svc #0",
        in("x8") nr,
        inlateout("x0") a0 => ret,
        in("x1") a1,
        in("x2") a2,
        options(nostack),
    );
    ret
}

fn write_str(s: &[u8]) {
    unsafe {
        syscall3(SYS_WRITE, 1, s.as_ptr() as u64, s.len() as u64);
    }
}

fn write_decimal(mut value: u64) {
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
    write_str(&out[..count]);
}

fn exit(code: u64) -> ! {
    unsafe {
        syscall3(SYS_EXIT, code, 0, 0);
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
    mov x0, sp
    bl ginux_user_main
1:  b 1b
"#
);

#[no_mangle]
extern "C" fn ginux_user_main(_sp: u64) -> ! {
    write_str(b"a64-ioctl: start\r\n");

    let discovery_request = ControlRequest {
        size: 32,
        version: 0,
        reserved: 0,
        operation: DISCOVERY_OPERATION,
        first: 0,
        second: 0,
    };
    let discovery = unsafe {
        syscall3(
            SYS_IOCTL,
            3,
            GINUX_CONTROL_IOCTL,
            &discovery_request as *const ControlRequest as u64,
        )
    };
    write_str(b"a64-ioctl: discovery=");
    write_decimal((discovery >> 16) & 0xffff);
    write_str(b"\r\n");

    let mut descriptor = [0u8; 16];
    let descriptor_request = ControlRequest {
        size: 32,
        version: 0,
        reserved: 0,
        operation: DESCRIPTOR_OPERATION,
        first: descriptor.as_mut_ptr() as u64,
        second: descriptor.len() as u64,
    };
    let written = unsafe {
        syscall3(
            SYS_IOCTL,
            3,
            GINUX_CONTROL_IOCTL,
            &descriptor_request as *const ControlRequest as u64,
        )
    };
    let version = u16::from_le_bytes([descriptor[4], descriptor[5]]);
    write_str(b"a64-ioctl: descriptor=");
    write_decimal(written);
    write_str(b" version=");
    write_decimal(version as u64);
    write_str(b"\r\n");

    let mut record = HostInspectRecord {
        size: 0,
        version: 0,
        kind: 0,
        state: 0,
        reserved: 0,
        active_threads: 0,
        pid: 0,
        parent_pid: 0,
        next_cursor: 0,
    };
    let inspect_request = HostInspectRequest {
        size: 32,
        version: 0,
        command: HOST_PROC_ENUMERATE,
        cursor: 0,
        output_address: &mut record as *mut HostInspectRecord as u64,
        output_size: 40,
    };
    let inspect_control = ControlRequest {
        size: 32,
        version: 0,
        reserved: 0,
        operation: HOST_INSPECT_OPERATION,
        first: &inspect_request as *const HostInspectRequest as u64,
        second: 0,
    };
    let inspected = unsafe {
        syscall3(
            SYS_IOCTL,
            3,
            GINUX_CONTROL_IOCTL,
            &inspect_control as *const ControlRequest as u64,
        )
    };
    write_str(b"a64-ioctl: proc result=");
    write_decimal(inspected);
    write_str(b" pid=");
    write_decimal(record.pid);
    write_str(b" ppid=");
    write_decimal(record.parent_pid);
    write_str(b" next=");
    write_decimal(record.next_cursor);
    write_str(b"\r\n");

    if ((discovery >> 16) & 0xffff) == 4
        && written == 16
        && version == 4
        && inspected == 40
        && record.size == 40
        && record.pid == 1
        && record.parent_pid == 0
    {
        write_str(b"a64-ioctl: exit 0\r\n");
        exit(0)
    } else {
        exit(1)
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    exit(1)
}
