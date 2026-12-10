#![no_std]
#![no_main]

//! Native interactive shell (read-eval loop over the console).
//! Delegates `echo`/`cat` to the standalone tools via nested spawn
//! (Gate 64): this program holds console READ|WRITE plus host
//! MANAGE (boot-record second handle) and calls SPAWN_TOOL/QUERY.
//! Spawned by host init through `NATIVE_DOMAIN_SPAWN_TOOL`. See
//! `specs/host/init-v0.md`.

use ginux_native_abi::{
    native_control_abi_is_compatible, NativeControlDescriptorV4, NativeSpawnToolRequestV0,
    NativeToolBootV0, NATIVE_CONSOLE_READ_LINE_OPERATION, NATIVE_CONSOLE_WRITE_OPERATION,
    NATIVE_CONTROL_DESCRIPTOR_OPERATION, NATIVE_CONTROL_DESCRIPTOR_SIZE,
    NATIVE_CONTROL_DISCOVERY_OPERATION, NATIVE_DOMAIN_CONTROL_OPERATION, NATIVE_DOMAIN_SPAWN_TOOL,
    NATIVE_DOMAIN_SPAWN_TOOL_QUERY, NATIVE_SERVICE_EXIT_COMPLETED, NATIVE_SERVICE_EXIT_OPERATION,
    NATIVE_SPAWN_TOOL_REQUEST_SIZE, NATIVE_SPAWN_TOOL_REQUEST_VERSION,
    NATIVE_SPAWN_TOOL_RESULT_COMPLETED,
};

static SERVICE_IDENTITY: &[u8] = b"GINUX_BASE_SHELL_V0";
const LINE_CAPACITY: usize = 64;

use ginux_native_abi::arch::{call, exit, fail};

ginux_native_abi::native_tool_entry!(ginux_base_shell_main);

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    fail()
}

#[no_mangle]
extern "C" fn ginux_base_shell_main(info: *const NativeToolBootV0) -> ! {
    let identity = unsafe { core::ptr::read_volatile(&SERVICE_IDENTITY) };
    if identity != b"GINUX_BASE_SHELL_V0"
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
    let mut line = [0_u8; LINE_CAPACITY];
    loop {
        write_all(console, b"ginux-sh> ");
        let length = call(
            NATIVE_CONSOLE_READ_LINE_OPERATION,
            console,
            line.as_mut_ptr() as u64,
            LINE_CAPACITY as u64,
        );
        let Ok(length) = usize::try_from(length) else {
            fail();
        };
        if length > LINE_CAPACITY {
            fail();
        }
        let input = trim(&line[..length]);
        if input == b"exit" {
            break;
        } else if input.is_empty() {
            continue;
        } else if let Some(args) = strip_word(input, b"echo") {
            spawn_child(console, host, b"native/base-echo", b"echo", args);
        } else if let Some(path) = strip_word(input, b"cat") {
            if path.is_empty() {
                write_all(console, b"cat: no such file or directory\r\n");
            } else if let Some(pid) = proc_status_pid(path) {
                let mut text = [0_u8; 128];
                text[..7].copy_from_slice(b"status:");
                if pid.len() + 7 <= text.len() {
                    text[7..7 + pid.len()].copy_from_slice(pid);
                    spawn_child(
                        console,
                        host,
                        b"native/base-proc",
                        b"cat",
                        &text[..7 + pid.len()],
                    );
                } else {
                    write_all(console, b"cat: path too long\r\n");
                }
            } else {
                let stripped = path.strip_prefix(b"/").unwrap_or(path);
                spawn_child(console, host, b"native/base-cat", b"cat", stripped);
            }
        } else if input == b"ps" {
            spawn_child(console, host, b"native/base-ps", b"ps", b"");
        } else if input == b"uname" {
            spawn_child(console, host, b"native/base-uname", b"uname", b"");
        } else if input == b"clear" {
            spawn_child(console, host, b"native/base-clear", b"clear", b"");
        } else if input == b"version" {
            spawn_child(console, host, b"native/base-cat", b"cat", b"etc/os-release");
        } else if input == b"hostname" {
            spawn_child(console, host, b"native/base-cat", b"cat", b"etc/hostname");
        } else if let Some(path) = strip_word(input, b"ls") {
            let stripped = path.strip_prefix(b"/").unwrap_or(path);
            if stripped == b"proc" {
                spawn_child(console, host, b"native/base-proc", b"ls", b"");
            } else if let Some(sub) = stripped.strip_prefix(b"proc/") {
                spawn_child(console, host, b"native/base-proc", b"ls", sub);
            } else {
                spawn_child(console, host, b"native/base-ls", b"ls", stripped);
            }
        } else {
            write_all(console, b"ginux-sh: unknown command\r\n");
        }
    }
    exit(NATIVE_SERVICE_EXIT_COMPLETED)
}

fn proc_status_pid(path: &[u8]) -> Option<&[u8]> {
    let rest = path
        .strip_prefix(b"/proc/")
        .or_else(|| path.strip_prefix(b"proc/"))?;
    rest.strip_suffix(b"/status")
}

fn trim(mut bytes: &[u8]) -> &[u8] {
    while matches!(bytes.first(), Some(b' ')) {
        bytes = &bytes[1..];
    }
    while matches!(bytes.last(), Some(b' ' | b'\r')) {
        bytes = &bytes[..bytes.len() - 1];
    }
    bytes
}

fn strip_word<'a>(input: &'a [u8], word: &[u8]) -> Option<&'a [u8]> {
    let rest = input.strip_prefix(word)?;
    if rest.is_empty() {
        return Some(rest);
    }
    if rest[0] == b' ' {
        Some(trim(&rest[1..]))
    } else {
        None
    }
}

fn spawn_child(console: u64, host: u64, tool_path: &[u8], name: &[u8], text: &[u8]) {
    let request = NativeSpawnToolRequestV0 {
        size: NATIVE_SPAWN_TOOL_REQUEST_SIZE,
        version: NATIVE_SPAWN_TOOL_REQUEST_VERSION,
        reserved: 0,
        path_address: tool_path.as_ptr() as u64,
        path_size: tool_path.len() as u64,
        text_address: text.as_ptr() as u64,
        text_size: text.len() as u64,
        exit_status_address: 0,
    };
    // Suspends this shell until the kernel has run the child from
    // its managed loop (nested spawn, Gate 64), then resumes here.
    let _ = call(
        NATIVE_DOMAIN_CONTROL_OPERATION,
        host,
        NATIVE_DOMAIN_SPAWN_TOOL,
        (&request as *const NativeSpawnToolRequestV0) as u64,
    );
    let outcome = call(
        NATIVE_DOMAIN_CONTROL_OPERATION,
        host,
        NATIVE_DOMAIN_SPAWN_TOOL_QUERY,
        0,
    );
    if outcome != NATIVE_SPAWN_TOOL_RESULT_COMPLETED {
        write_all(console, name);
        write_all(console, b": spawn failed\r\n");
    }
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

