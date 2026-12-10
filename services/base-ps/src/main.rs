#![no_std]
#![no_main]

//! Standalone native base tool: lists live host processes via the
//! host-inspect ABI (op 32). Spawned by host init through
//! `NATIVE_DOMAIN_SPAWN_TOOL` with console WRITE + host READ grants
//! (boot record `root_capability` carries the second handle; see
//! `specs/host/init-v0.md`). Domain-init rows print `domain-init`
//! without the domain name in v0 (name resolution needs domain
//! QUERY authority, deferred).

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

static SERVICE_IDENTITY: &[u8] = b"GINUX_BASE_PS_V0";

use ginux_native_abi::arch::{call, exit, fail};

ginux_native_abi::native_tool_entry!(ginux_base_ps_main);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    fail()
}

#[no_mangle]
extern "C" fn ginux_base_ps_main(info: *const NativeToolBootV0) -> ! {
    let identity = unsafe { core::ptr::read_volatile(&SERVICE_IDENTITY) };
    if identity != b"GINUX_BASE_PS_V0"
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
    write_all(console, b"PID    PPID   STATE  NAME\r\n");
    let mut cursor = 0_u64;
    while let Some(directory) = proc_request(host, NATIVE_HOST_PROC_ENUMERATE, cursor) {
        if directory.next_cursor <= cursor {
            fail();
        }
        let Some(record) = proc_request(host, NATIVE_HOST_PROC_STATUS, directory.pid) else {
            fail();
        };
        let mut row = Row::new();
        row.decimal_padded(record.pid, 3);
        row.decimal_padded(record.parent_pid, 3);
        row.padded(
            match record.state {
                NATIVE_HOST_INSPECT_STATE_READY => b"R",
                NATIVE_HOST_INSPECT_STATE_STOPPING => b"S",
                _ => b"unknown",
            },
            4,
        );
        row.push(match record.kind {
            NATIVE_HOST_PROCESS_KIND_CONTROLLER => b"init",
            NATIVE_HOST_PROCESS_KIND_DOMAIN_INIT => b"domain-init",
            _ => b"unknown",
        });
        if record.kind == NATIVE_HOST_PROCESS_KIND_DOMAIN_INIT {
            row.push(b":init");
        }
        row.push(b"\r\n");
        write_all(console, row.as_slice());
        cursor = directory.next_cursor;
    }
    exit(NATIVE_SERVICE_EXIT_COMPLETED)
}

struct Row {
    bytes: [u8; 64],
    length: usize,
}

impl Row {
    fn new() -> Self {
        Self {
            bytes: [0; 64],
            length: 0,
        }
    }

    fn as_slice(&self) -> &[u8] {
        &self.bytes[..self.length]
    }

    fn push(&mut self, value: &[u8]) {
        let end = self.length + value.len();
        if end > self.bytes.len() {
            fail();
        }
        self.bytes[self.length..end].copy_from_slice(value);
        self.length = end;
    }

    fn spaces(&mut self, count: usize) {
        for _ in 0..count {
            self.push(b" ");
        }
    }

    fn padded(&mut self, value: &[u8], extra: usize) {
        self.push(value);
        self.spaces(extra);
    }

    fn decimal_padded(&mut self, mut value: u64, extra: usize) {
        let mut digits = [0_u8; 20];
        let mut start = digits.len();
        loop {
            start -= 1;
            digits[start] = b'0' + (value % 10) as u8;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        self.push(&digits[start..]);
        self.spaces(extra);
    }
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

