#![no_std]
#![no_main]

//! Standalone native base tool: prints its argument text (supplied in
//! the spawn boot record) followed by a newline to the console, then
//! exits. Launched on demand by host init through
//! `NATIVE_DOMAIN_SPAWN_TOOL`; see `specs/host/init-v0.md`.

use ginux_native_abi::{
    native_control_abi_is_compatible, NativeControlDescriptorV4, NativeToolBootV0,
    NATIVE_CONSOLE_WRITE_OPERATION, NATIVE_CONTROL_DESCRIPTOR_OPERATION,
    NATIVE_CONTROL_DESCRIPTOR_SIZE, NATIVE_CONTROL_DISCOVERY_OPERATION,
    NATIVE_SERVICE_EXIT_COMPLETED,
};

static SERVICE_IDENTITY: &[u8] = b"GINUX_BASE_ECHO_V0";

ginux_native_abi::native_tool_entry!(ginux_base_echo_main);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    fail()
}

#[no_mangle]
extern "C" fn ginux_base_echo_main(info: *const NativeToolBootV0) -> ! {
    let identity = unsafe { core::ptr::read_volatile(&SERVICE_IDENTITY) };
    if identity != b"GINUX_BASE_ECHO_V0"
        || !native_control_abi_is_compatible(call(NATIVE_CONTROL_DISCOVERY_OPERATION, 0, 0, 0))
        || !descriptor().is_compatible()
    {
        fail();
    }
    let Some(info) = (unsafe { info.as_ref() }) else {
        fail();
    };
    if !info.is_valid() {
        fail();
    }
    let text = &info.text[..info.text_size as usize];
    if !text.is_empty()
        && call(
            NATIVE_CONSOLE_WRITE_OPERATION,
            info.console_capability,
            text.as_ptr() as u64,
            text.len() as u64,
        ) != text.len() as u64
    {
        fail();
    }
    if call(
        NATIVE_CONSOLE_WRITE_OPERATION,
        info.console_capability,
        b"\n".as_ptr() as u64,
        1,
    ) != 1
    {
        fail();
    }
    exit(NATIVE_SERVICE_EXIT_COMPLETED)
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

use ginux_native_abi::arch::{call, exit, fail};
