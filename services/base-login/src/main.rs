#![no_std]
#![no_main]

//! First interactive native base tool: prompts for a name, reads one
//! console line, and compares it with the measured-root hostname.
//! This is a console-interaction proof for the spawn ABI (console
//! READ grant), NOT an authentication mechanism. Spawned by host
//! init through `NATIVE_DOMAIN_SPAWN_TOOL`. See
//! `specs/host/init-v0.md`.

use ginux_native_abi::{
    native_control_abi_is_compatible, NativeControlDescriptorV4, NativeRootReadRequestV4,
    NativeToolBootV0, NATIVE_CALL_FAILED, NATIVE_CONSOLE_READ_LINE_OPERATION,
    NATIVE_CONSOLE_WRITE_OPERATION, NATIVE_CONTROL_DESCRIPTOR_OPERATION,
    NATIVE_CONTROL_DESCRIPTOR_SIZE, NATIVE_CONTROL_DISCOVERY_OPERATION, NATIVE_ROOT_MAX_READ_SIZE,
    NATIVE_ROOT_OPERATION, NATIVE_ROOT_READ, NATIVE_ROOT_READ_REQUEST_SIZE,
    NATIVE_SERVICE_EXIT_COMPLETED, NATIVE_SERVICE_EXIT_OPERATION,
};

static SERVICE_IDENTITY: &[u8] = b"GINUX_BASE_LOGIN_V0";
const HOSTNAME_PATH: &[u8] = b"etc/hostname";
const LINE_CAPACITY: usize = 64;

use ginux_native_abi::arch::{call, exit, fail};

ginux_native_abi::native_tool_entry!(ginux_base_login_main);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    fail()
}

#[no_mangle]
extern "C" fn ginux_base_login_main(info: *const NativeToolBootV0) -> ! {
    let identity = unsafe { core::ptr::read_volatile(&SERVICE_IDENTITY) };
    if identity != b"GINUX_BASE_LOGIN_V0"
        || !native_control_abi_is_compatible(call(NATIVE_CONTROL_DISCOVERY_OPERATION, 0, 0, 0))
        || !descriptor().is_compatible()
    {
        fail();
    }
    let Some(info) = (unsafe { info.as_ref() }) else {
        fail();
    };
    if !info.is_valid() || info.root_capability == 0 {
        fail();
    }
    write_all(info.console_capability, b"login: ");
    let mut line = [0_u8; LINE_CAPACITY];
    let length = call(
        NATIVE_CONSOLE_READ_LINE_OPERATION,
        info.console_capability,
        line.as_mut_ptr() as u64,
        LINE_CAPACITY as u64,
    );
    let Ok(length) = usize::try_from(length) else {
        fail();
    };
    if length == u64::MAX as usize || length > LINE_CAPACITY {
        fail();
    }
    let entered = &line[..length];
    // Read the expected name (measured-root hostname, LF-terminated).
    let mut expected = [0_u8; NATIVE_ROOT_MAX_READ_SIZE];
    let request = NativeRootReadRequestV4 {
        size: NATIVE_ROOT_READ_REQUEST_SIZE,
        version: 4,
        reserved: 0,
        path_address: HOSTNAME_PATH.as_ptr() as u64,
        path_size: HOSTNAME_PATH.len() as u64,
        offset: 0,
        output_address: expected.as_mut_ptr() as u64,
        output_size: expected.len() as u64,
    };
    let read = call(
        NATIVE_ROOT_OPERATION,
        info.root_capability,
        NATIVE_ROOT_READ,
        (&request as *const NativeRootReadRequestV4) as u64,
    );
    if read == NATIVE_CALL_FAILED {
        fail();
    }
    let Ok(read) = usize::try_from(read) else {
        fail();
    };
    let mut expected = &expected[..read.min(expected.len())];
    if expected.last() == Some(&b'\n') {
        expected = &expected[..expected.len() - 1];
    }
    if entered == expected {
        write_all(info.console_capability, b"login: accepted\r\n");
    } else {
        write_all(info.console_capability, b"login: rejected\r\n");
    }
    exit(NATIVE_SERVICE_EXIT_COMPLETED)
}

fn write_all(console: u64, bytes: &[u8]) {
    if !bytes.is_empty()
        && call(
            NATIVE_CONSOLE_WRITE_OPERATION,
            console,
            bytes.as_ptr() as u64,
            bytes.len() as u64,
        ) != bytes.len() as u64
    {
        fail();
    }
}

fn descriptor() -> NativeControlDescriptorV4 {
    let mut descriptor = NativeControlDescriptorV4::zeroed();
    if call(
        NATIVE_CONTROL_DESCRIPTOR_OPERATION,
        0,
        (&mut descriptor as *mut NativeControlDescriptorV4) as u64,
        u64::from(NATIVE_CONTROL_DESCRIPTOR_SIZE),
    ) == u64::from(NATIVE_CONTROL_DESCRIPTOR_SIZE)
    {
        descriptor
    } else {
        NativeControlDescriptorV4::zeroed()
    }
}

