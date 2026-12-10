#![no_std]
#![no_main]

//! Standalone native base tool: lists a measured-root directory
//! (path in the spawn boot text; empty = root) via
//! ROOT_READ_DIRECTORY and writes one entry per line to the console.
//! Spawned by host init through `NATIVE_DOMAIN_SPAWN_TOOL` with the
//! optional root READ grant (boot record v1). See
//! `specs/host/init-v0.md`.

use ginux_native_abi::{
    native_control_abi_is_compatible, NativeControlDescriptorV4, NativeRootDirectoryRequestV4,
    NativeToolBootV0, NATIVE_CALL_FAILED, NATIVE_CONSOLE_WRITE_OPERATION,
    NATIVE_CONTROL_DESCRIPTOR_OPERATION, NATIVE_CONTROL_DESCRIPTOR_SIZE,
    NATIVE_CONTROL_DISCOVERY_OPERATION, NATIVE_ROOT_DIRECTORY_RECORD_HEADER_SIZE,
    NATIVE_ROOT_DIRECTORY_REQUEST_SIZE, NATIVE_ROOT_MAX_DIRECTORY_RECORD_SIZE,
    NATIVE_ROOT_OPERATION, NATIVE_ROOT_READ_DIRECTORY, NATIVE_SERVICE_EXIT_COMPLETED,
    NATIVE_SERVICE_EXIT_OPERATION,
};

static SERVICE_IDENTITY: &[u8] = b"GINUX_BASE_LS_V0";
const NOT_FOUND: &[u8] = b"ls: path not found or not a directory\r\n";

use ginux_native_abi::arch::{call, exit, fail};

ginux_native_abi::native_tool_entry!(ginux_base_ls_main);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    fail()
}

#[no_mangle]
extern "C" fn ginux_base_ls_main(info: *const NativeToolBootV0) -> ! {
    let identity = unsafe { core::ptr::read_volatile(&SERVICE_IDENTITY) };
    if identity != b"GINUX_BASE_LS_V0"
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
    let (path_address, path_size) = if path.is_empty() {
        (0, 0)
    } else {
        (path.as_ptr() as u64, path.len() as u64)
    };
    let mut output = [0_u8; NATIVE_ROOT_MAX_DIRECTORY_RECORD_SIZE];
    let mut cursor = 0_u64;
    loop {
        let request = NativeRootDirectoryRequestV4 {
            size: NATIVE_ROOT_DIRECTORY_REQUEST_SIZE,
            version: 4,
            reserved: 0,
            path_address,
            path_size,
            cursor,
            output_address: output.as_mut_ptr() as u64,
            output_capacity: output.len() as u64,
        };
        let result = call(
            NATIVE_ROOT_OPERATION,
            info.root_capability,
            NATIVE_ROOT_READ_DIRECTORY,
            (&request as *const NativeRootDirectoryRequestV4) as u64,
        );
        if result == 0 {
            break;
        }
        if result == NATIVE_CALL_FAILED {
            write_all(info.console_capability, NOT_FOUND);
            break;
        }
        let Ok(record_size) = usize::try_from(result) else {
            fail();
        };
        if record_size > output.len()
            || record_size < NATIVE_ROOT_DIRECTORY_RECORD_HEADER_SIZE
            || read_u32(&output, 0) as usize != record_size
            || read_u16(&output, 4) != 4
        {
            write_all(info.console_capability, NOT_FOUND);
            break;
        }
        let next_cursor = read_u64(&output, 8);
        let mode = read_u32(&output, 16);
        let name_size = read_u32(&output, 20) as usize;
        let Some(name_end) = NATIVE_ROOT_DIRECTORY_RECORD_HEADER_SIZE.checked_add(name_size) else {
            fail();
        };
        let Some(name) = output.get(NATIVE_ROOT_DIRECTORY_RECORD_HEADER_SIZE..name_end) else {
            fail();
        };
        write_all(info.console_capability, name);
        if mode & 0o170000 == 0o040000 {
            write_all(info.console_capability, b"/");
        }
        write_all(info.console_capability, b"\r\n");
        if next_cursor <= cursor {
            fail();
        }
        cursor = next_cursor;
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

fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn read_u64(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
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

