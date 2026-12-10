#![no_std]
#![no_main]

//! Standalone native base tool: lists the host PID namespace
//! (`/proc` semantics over the host-inspect ABI). Spawn text is the
//! sub-path: empty lists `<pid>/` lines; a decimal PID prints
//! `status` when the process exists. Spawned by host init through
//! `NATIVE_DOMAIN_SPAWN_TOOL` with console WRITE + host READ grants.
//! See `specs/host/init-v0.md`.

use ginux_native_abi::{
    native_control_abi_is_compatible, NativeControlDescriptorV4, NativeHostInspectRecordV0,
    NativeHostInspectRequestV0, NativeToolBootV0, NATIVE_CONSOLE_WRITE_OPERATION,
    NATIVE_CONTROL_DESCRIPTOR_OPERATION, NATIVE_CONTROL_DESCRIPTOR_SIZE,
    NATIVE_CONTROL_DISCOVERY_OPERATION, NATIVE_HOST_INSPECT_OPERATION,
    NATIVE_HOST_INSPECT_RECORD_SIZE, NATIVE_HOST_INSPECT_REQUEST_SIZE,
    NATIVE_HOST_INSPECT_STATE_READY, NATIVE_HOST_INSPECT_STATE_STOPPING,
    NATIVE_HOST_INSPECT_VERSION, NATIVE_HOST_PROCESS_KIND_CONTROLLER,
    NATIVE_HOST_PROCESS_KIND_DOMAIN_INIT, NATIVE_HOST_PROC_ENUMERATE, NATIVE_HOST_PROC_STATUS,
    NATIVE_SERVICE_EXIT_COMPLETED, NATIVE_SERVICE_EXIT_OPERATION,
};

static SERVICE_IDENTITY: &[u8] = b"GINUX_BASE_PROC_V0";
const NOT_FOUND: &[u8] = b"ls: path not found or not a directory\r\n";

use ginux_native_abi::arch::{call, exit, fail};

ginux_native_abi::native_tool_entry!(ginux_base_proc_main);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    fail()
}

#[no_mangle]
extern "C" fn ginux_base_proc_main(info: *const NativeToolBootV0) -> ! {
    let identity = unsafe { core::ptr::read_volatile(&SERVICE_IDENTITY) };
    if identity != b"GINUX_BASE_PROC_V0"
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
    let console = info.console_capability;
    let host = info.root_capability;
    let path = &info.text[..info.text_size as usize];
    if path.is_empty() {
        let mut cursor = 0_u64;
        while let Some(record) = proc_request(host, NATIVE_HOST_PROC_ENUMERATE, cursor) {
            let mut line = [0_u8; 32];
            let length = write_decimal(&mut line, record.pid);
            line[length] = b'/';
            line[length + 1] = b'\r';
            line[length + 2] = b'\n';
            write_all(console, &line[..length + 3]);
            cursor = record.next_cursor;
        }
    } else if let Some(pid_text) = path.strip_prefix(b"status:") {
        match parse_decimal(pid_text)
            .and_then(|pid| proc_request(host, NATIVE_HOST_PROC_STATUS, pid))
        {
            Some(record) => print_status(console, &record),
            None => write_all(console, b"cat: no such file or directory\r\n"),
        }
    } else if let Some(pid) = parse_decimal(path) {
        let mut cursor = 0_u64;
        let mut found = false;
        while let Some(record) = proc_request(host, NATIVE_HOST_PROC_ENUMERATE, cursor) {
            if record.pid == pid {
                found = true;
                break;
            }
            cursor = record.next_cursor;
        }
        if found {
            write_all(console, b"status\r\n");
        } else {
            write_all(console, NOT_FOUND);
        }
    } else {
        write_all(console, NOT_FOUND);
    }
    exit(NATIVE_SERVICE_EXIT_COMPLETED)
}

fn print_status(console: u64, record: &NativeHostInspectRecordV0) {
    let name: &[u8] = match record.kind {
        NATIVE_HOST_PROCESS_KIND_CONTROLLER => b"init",
        NATIVE_HOST_PROCESS_KIND_DOMAIN_INIT => b"domain-init",
        _ => b"unknown",
    };
    let state: &[u8] = match record.state {
        NATIVE_HOST_INSPECT_STATE_READY => b"R",
        NATIVE_HOST_INSPECT_STATE_STOPPING => b"S",
        _ => b"unknown",
    };
    let mut out = [0_u8; 160];
    let mut length = 0_usize;
    let mut push = |bytes: &[u8]| {
        if length + bytes.len() > out.len() {
            fail();
        }
        out[length..length + bytes.len()].copy_from_slice(bytes);
        length += bytes.len();
    };
    push(b"Name: ");
    push(name);
    push(b"\r\nPid: ");
    let mut digits = [0_u8; 20];
    let n = write_decimal(&mut digits, record.pid);
    push(&digits[..n]);
    push(b"\r\nPPid: ");
    let n = write_decimal(&mut digits, record.parent_pid);
    push(&digits[..n]);
    push(b"\r\nState: ");
    push(state);
    push(b"\r\nThreads: ");
    let n = write_decimal(&mut digits, u64::from(record.active_threads));
    push(&digits[..n]);
    push(b"\r\n");
    write_all(console, &out[..length]);
}

fn parse_decimal(bytes: &[u8]) -> Option<u64> {
    if bytes.is_empty() {
        return None;
    }
    bytes.iter().try_fold(0_u64, |value, byte| {
        value.checked_mul(10)?.checked_add(u64::from(
            byte.checked_sub(b'0').filter(|digit| *digit <= 9)?,
        ))
    })
}

fn write_decimal(output: &mut [u8], mut value: u64) -> usize {
    let mut reversed = [0_u8; 20];
    let mut count = 0;
    loop {
        reversed[count] = b'0' + (value % 10) as u8;
        count += 1;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    for (index, byte) in reversed[..count].iter().rev().enumerate() {
        output[index] = *byte;
    }
    count
}

fn proc_request(host: u64, command: u16, selector: u64) -> Option<NativeHostInspectRecordV0> {
    let mut record = NativeHostInspectRecordV0::zeroed();
    let request = NativeHostInspectRequestV0 {
        size: NATIVE_HOST_INSPECT_REQUEST_SIZE,
        version: NATIVE_HOST_INSPECT_VERSION,
        command,
        cursor: selector,
        output_address: (&mut record as *mut NativeHostInspectRecordV0) as u64,
        output_size: u64::from(NATIVE_HOST_INSPECT_RECORD_SIZE),
    };
    let result = call(
        NATIVE_HOST_INSPECT_OPERATION,
        host,
        (&request as *const NativeHostInspectRequestV0) as u64,
        0,
    );
    (result == u64::from(NATIVE_HOST_INSPECT_RECORD_SIZE)
        && record.size == NATIVE_HOST_INSPECT_RECORD_SIZE
        && record.version == NATIVE_HOST_INSPECT_VERSION
        && record.reserved == 0)
        .then_some(record)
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

