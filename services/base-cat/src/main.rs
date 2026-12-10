#![no_std]
#![no_main]

//! Standalone native base tool: streams a measured-root file (path in
//! the spawn boot text) to the console via ROOT_READ + console write.
//! Spawned by host init through `NATIVE_DOMAIN_SPAWN_TOOL` with the
//! optional root READ grant (boot record v1). See
//! `specs/host/init-v0.md`.

use ginux_native_abi::{
    native_control_abi_is_compatible, NativeControlDescriptorV4, NativeRootReadRequestV4,
    NativeToolBootV0, NATIVE_CALL_FAILED, NATIVE_CONSOLE_WRITE_OPERATION,
    NATIVE_CONTROL_DESCRIPTOR_OPERATION, NATIVE_CONTROL_DESCRIPTOR_SIZE,
    NATIVE_CONTROL_DISCOVERY_OPERATION, NATIVE_ROOT_MAX_READ_SIZE, NATIVE_ROOT_OPERATION,
    NATIVE_ROOT_READ, NATIVE_ROOT_READ_REQUEST_SIZE, NATIVE_SERVICE_EXIT_COMPLETED,
    NATIVE_SERVICE_EXIT_OPERATION,
};

static SERVICE_IDENTITY: &[u8] = b"GINUX_BASE_CAT_V0";
const NOT_FOUND: &[u8] = b"cat: no such file or directory\r\n";

use ginux_native_abi::arch::{call, exit, fail};

ginux_native_abi::native_tool_entry!(ginux_base_cat_main);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    fail()
}

#[no_mangle]
extern "C" fn ginux_base_cat_main(info: *const NativeToolBootV0) -> ! {
    let identity = unsafe { core::ptr::read_volatile(&SERVICE_IDENTITY) };
    if identity != b"GINUX_BASE_CAT_V0"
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
    let path = &info.text[..info.text_size as usize];
    if path.is_empty() {
        fail();
    }
    let mut output = [0_u8; NATIVE_ROOT_MAX_READ_SIZE];
    let mut offset = 0_u64;
    loop {
        let request = NativeRootReadRequestV4 {
            size: NATIVE_ROOT_READ_REQUEST_SIZE,
            version: 4,
            reserved: 0,
            path_address: path.as_ptr() as u64,
            path_size: path.len() as u64,
            offset,
            output_address: output.as_mut_ptr() as u64,
            output_size: output.len() as u64,
        };
        let result = call(
            NATIVE_ROOT_OPERATION,
            info.root_capability,
            NATIVE_ROOT_READ,
            (&request as *const NativeRootReadRequestV4) as u64,
        );
        if result == 0 {
            break;
        }
        if result == NATIVE_CALL_FAILED {
            // Missing/invalid file: report and complete (v0 semantics).
            if call(
                NATIVE_CONSOLE_WRITE_OPERATION,
                info.console_capability,
                NOT_FOUND.as_ptr() as u64,
                NOT_FOUND.len() as u64,
            ) != NOT_FOUND.len() as u64
            {
                fail();
            }
            break;
        }
        let Ok(size) = usize::try_from(result) else {
            fail();
        };
        if size > output.len() {
            fail();
        }
        // Translate LF to CRLF in a scratch buffer, then write in
        // bulk: one console call per chunk (per-byte writes would
        // exhaust the auxiliary call budget, SERVICE_CALL_BUDGET).
        let mut translated = [0_u8; NATIVE_ROOT_MAX_READ_SIZE * 2];
        let mut length = 0_usize;
        for &byte in &output[..size] {
            if byte == b'\n' {
                translated[length] = b'\r';
                length += 1;
                translated[length] = b'\n';
                length += 1;
            } else {
                translated[length] = byte;
                length += 1;
            }
        }
        if length > 0
            && call(
                NATIVE_CONSOLE_WRITE_OPERATION,
                info.console_capability,
                translated.as_ptr() as u64,
                length as u64,
            ) != length as u64
        {
            fail();
        }
        let Some(next) = offset.checked_add(size as u64) else {
            fail();
        };
        offset = next;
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

