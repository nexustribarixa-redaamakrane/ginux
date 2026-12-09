//! AArch64 CPU/runtime stub module.
//! Provides the architecture interface expected by core kernel code.
//! Many Linux ABI/runtime functions are placeholders pending full AArch64 port.
#![allow(dead_code, unused_variables)]
use super::paging::MmioMapping;
use crate::memory::FrameLease;
use crate::{control_abi, memory};

pub(crate) mod architecture;
pub(crate) mod execution;
pub(crate) mod linux_abi;
pub(crate) mod linux_futex;
pub(crate) mod linux_poll;
pub(crate) mod linux_random;
pub(crate) mod linux_signal;
pub(crate) mod linux_syscall;
pub(crate) mod linux_time;
pub(crate) mod native;
pub(crate) mod user_elf;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LinuxActiveImageMapping {
    pub(crate) address: usize,
    pub(crate) frame: crate::memory::FrameLease,
    pub(crate) writable: bool,
    pub(crate) executable: bool,
    pub(crate) shared: bool,
    pub(crate) dontfork: bool,
}

impl LinuxActiveImageMapping {
    pub(crate) const EMPTY: Self = Self {
        address: 0,
        frame: crate::memory::FrameLease::EMPTY,
        writable: false,
        executable: false,
        shared: false,
        dontfork: false,
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LinuxExecMapping {
    pub(crate) address: usize,
    pub(crate) frame: u64,
    pub(crate) writable: bool,
    pub(crate) executable: bool,
}

impl LinuxExecMapping {
    pub(crate) const EMPTY: Self = Self {
        address: 0,
        frame: 0,
        writable: false,
        executable: false,
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LinuxFileMapping {
    pub(crate) address: usize,
    pub(crate) offset: u64,
    pub(crate) file_size: usize,
    pub(crate) writable: bool,
    pub(crate) executable: bool,
}

impl LinuxFileMapping {
    pub(crate) const EMPTY: Self = Self {
        address: 0,
        offset: 0,
        file_size: 0,
        writable: false,
        executable: false,
    };
}

pub(crate) struct LinuxProcessAddressSpaceSnapshot {
    hierarchy: [crate::memory::FrameLease; LINUX_PROCESS_HIERARCHY_LIMIT],
    hierarchy_count: usize,
    mappings: [LinuxActiveImageMapping; LINUX_PROCESS_MAPPING_LIMIT],
    mapping_count: usize,
}

impl LinuxProcessAddressSpaceSnapshot {
    pub(crate) fn hierarchy(&self) -> &[crate::memory::FrameLease] {
        &self.hierarchy[..self.hierarchy_count]
    }

    pub(crate) fn mappings(&self) -> &[LinuxActiveImageMapping] {
        &self.mappings[..self.mapping_count]
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LinuxRelativeFileMapping {
    pub(crate) relative_address: usize,
    pub(crate) offset: u64,
    pub(crate) file_size: usize,
    pub(crate) writable: bool,
    pub(crate) executable: bool,
}

impl LinuxRelativeFileMapping {
    pub(crate) const EMPTY: Self = Self {
        relative_address: 0,
        offset: 0,
        file_size: 0,
        writable: false,
        executable: false,
    };
}

pub(crate) const PERSISTENT_DOMAIN_CONFIG_SIZE: usize =
    16 + control_abi::DOMAIN_LIMIT * control_abi::DOMAIN_REQUEST_SIZE;

pub(crate) fn activate_user_context(root: u64, fs_base: u64) -> bool {
    false
}

pub(crate) fn activate_user_root(root: u64) -> bool {
    super::paging::activate_user_root(root)
}

pub(crate) fn begin_configured_container() {}

pub(crate) fn buffer_configured_container_console(bytes: &[u8]) -> bool {
    false
}

pub(crate) fn complete_container_pull(success: bool) {}

pub(crate) fn complete_network_dhcp(success: bool) {}

// Deferred native-tool spawn slots. The trap stages a request and suspends
// its caller; the managed loop takes it, runs the tool, and completes it.
static SPAWN_TOOL_REQUESTED: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);
static SPAWN_TOOL_PATH: [core::sync::atomic::AtomicU8; 255] =
    [const { core::sync::atomic::AtomicU8::new(0) }; 255];
static SPAWN_TOOL_PATH_SIZE: core::sync::atomic::AtomicU64 =
    core::sync::atomic::AtomicU64::new(0);
static SPAWN_TOOL_TEXT: [core::sync::atomic::AtomicU8;
    ginux_native_abi::NATIVE_TOOL_MAX_TEXT_SIZE] =
    [const { core::sync::atomic::AtomicU8::new(0) };
        ginux_native_abi::NATIVE_TOOL_MAX_TEXT_SIZE];
static SPAWN_TOOL_TEXT_SIZE: core::sync::atomic::AtomicU64 =
    core::sync::atomic::AtomicU64::new(0);
static SPAWN_TOOL_RESULT: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);

/// Stages a spawn request (trap side). Fails if one is already pending or the
/// path/text exceed the slot bounds.
pub(crate) fn stage_tool_spawn_request(path: &[u8], text: &[u8]) -> bool {
    use core::sync::atomic::Ordering;
    if path.is_empty() || path.len() > SPAWN_TOOL_PATH.len() || text.len() > SPAWN_TOOL_TEXT.len() {
        return false;
    }
    if SPAWN_TOOL_REQUESTED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return false;
    }
    for (cell, byte) in SPAWN_TOOL_PATH.iter().zip(path.iter()) {
        cell.store(*byte, Ordering::Release);
    }
    for (cell, byte) in SPAWN_TOOL_TEXT.iter().zip(text.iter()) {
        cell.store(*byte, Ordering::Release);
    }
    SPAWN_TOOL_PATH_SIZE.store(path.len() as u64, Ordering::Release);
    SPAWN_TOOL_TEXT_SIZE.store(text.len() as u64, Ordering::Release);
    SPAWN_TOOL_RESULT.store(0, Ordering::Release);
    true
}

pub(crate) fn take_tool_spawn_request() -> Option<(
    [u8; 255],
    usize,
    [u8; ginux_native_abi::NATIVE_TOOL_MAX_TEXT_SIZE],
    usize,
)> {
    use core::sync::atomic::Ordering;
    if !SPAWN_TOOL_REQUESTED.swap(false, Ordering::AcqRel) {
        return None;
    }
    let path_size = SPAWN_TOOL_PATH_SIZE.load(Ordering::Acquire) as usize;
    let text_size = SPAWN_TOOL_TEXT_SIZE.load(Ordering::Acquire) as usize;
    let mut path = [0u8; 255];
    let mut text = [0u8; ginux_native_abi::NATIVE_TOOL_MAX_TEXT_SIZE];
    for (slot, cell) in path.iter_mut().zip(SPAWN_TOOL_PATH.iter()) {
        *slot = cell.load(Ordering::Acquire);
    }
    for (slot, cell) in text.iter_mut().zip(SPAWN_TOOL_TEXT.iter()) {
        *slot = cell.load(Ordering::Acquire);
    }
    (path_size <= path.len() && text_size <= text.len()).then_some((path, path_size, text, text_size))
}

pub(crate) fn complete_tool_spawn(success: bool) {
    SPAWN_TOOL_RESULT.store(
        if success {
            ginux_native_abi::NATIVE_SPAWN_TOOL_RESULT_COMPLETED as u8
        } else {
            ginux_native_abi::NATIVE_SPAWN_TOOL_RESULT_FAILED as u8
        },
        core::sync::atomic::Ordering::Release,
    );
}

pub(crate) fn tool_spawn_result() -> u8 {
    SPAWN_TOOL_RESULT.load(core::sync::atomic::Ordering::Acquire)
}

/// Exercises the deferred spawn protocol state machine (stage, take once,
/// complete, query).
pub(crate) fn spawn_slots_self_check() -> bool {
    if !stage_tool_spawn_request(b"native/base-echo", b"hello") {
        return false;
    }
    if take_tool_spawn_request().is_none() || take_tool_spawn_request().is_some() {
        return false;
    }
    complete_tool_spawn(true);
    if tool_spawn_result() != ginux_native_abi::NATIVE_SPAWN_TOOL_RESULT_COMPLETED as u8 {
        return false;
    }
    if !stage_tool_spawn_request(b"native/base-cat", b"etc/os-release") {
        return false;
    }
    if take_tool_spawn_request().is_none() {
        return false;
    }
    complete_tool_spawn(false);
    if tool_spawn_result() != ginux_native_abi::NATIVE_SPAWN_TOOL_RESULT_FAILED as u8 {
        return false;
    }
    // Oversized path is rejected, and no request is left pending.
    if stage_tool_spawn_request(&[b'x'; 256], b"") || take_tool_spawn_request().is_some() {
        return false;
    }
    true
}

pub(crate) fn complete_network_ping(success: bool) {}

pub(crate) fn configured_container_console_attached() -> bool {
    false
}

pub(crate) fn configured_container_image(output: &mut [u8]) -> Option<usize> {
    None
}

pub(crate) fn configured_container_init(output: &mut [u8]) -> Option<usize> {
    None
}

pub(crate) fn configured_container_slot() -> Option<usize> {
    None
}

pub(crate) fn configured_domain_uses_published_rootfs() -> bool {
    false
}

pub(crate) fn container_domain_id(slot: usize) -> Option<u64> {
    None
}

pub(crate) fn container_image_matches(slot: usize, image: &[u8]) -> bool {
    false
}

pub(crate) fn current_container_slot() -> Option<usize> {
    None
}

pub(crate) fn current_linux_execution_instance() -> usize {
    0
}

pub(crate) fn detached_container_lifecycle_pending() -> bool {
    false
}

pub(crate) fn enable_container_management() -> bool {
    false
}

pub(crate) fn enable_execute_disable() -> bool {
    false
}

pub(crate) fn enable_supervisor_access_prevention() -> bool {
    false
}

pub(crate) fn enable_supervisor_execution_prevention() -> bool {
    false
}

pub(crate) fn enable_user_mode_instruction_prevention() -> bool {
    false
}

pub(crate) fn execute_disable_enabled() -> bool {
    false
}

pub(crate) fn execute_native_auxiliary(
    entry: usize,
    stack: usize,
    boot_info: u64,
    capability: u64,
    domain_id: u64,
    service_identity: u64,
) {
}

pub(crate) fn execute_native_controller(
    entry: usize,
    stack: usize,
    console_handle: u64,
    host_handle: u64,
    root_handle: u64,
    network_handle: u64,
    display_handle: u64,
    input_handle: u64,
    domain_id: u64,
    service_identity: u64,
) {
}

pub(crate) fn export_persistent_domain_configuration(
    output: &mut [u8; PERSISTENT_DOMAIN_CONFIG_SIZE],
) -> bool {
    false
}

pub(crate) fn fail_configured_container() {}

pub(crate) fn import_persistent_domain_configuration(
    input: &[u8; PERSISTENT_DOMAIN_CONFIG_SIZE],
) -> bool {
    false
}

pub(crate) fn initialize_user_call_gate() -> bool {
    false
}

pub(crate) fn linux_boot_profile_record_lifecycle_phase(index: usize, started: u64) {}

pub(crate) fn linux_exec_mapping_plan(
    plan: &crate::linux_elf::LoadPlan<'_>,
) -> Option<([LinuxExecMapping; LINUX_EXEC_MAPPING_LIMIT], usize)> {
    None
}

pub(crate) fn linux_file_timestamp() -> (i64, i64) {
    todo!("aarch64 cpu::linux_file_timestamp")
}

pub(crate) fn linux_runtime_diagnostics() -> (Option<u8>, Option<u64>) {
    todo!("aarch64 cpu::linux_runtime_diagnostics")
}

pub(crate) fn live_linux_process_address_space_snapshot(
) -> Option<&'static LinuxProcessAddressSpaceSnapshot> {
    None
}

pub(crate) fn mark_configured_container_booting() {}

pub(crate) fn publish_linux_abi_test_results() -> bool {
    false
}

pub(crate) fn request_container_install() {}

pub(crate) fn resume_live_linux_process(
    entry: usize,
    stack: usize,
    fs_base: u64,
    general: [u64; 15],
    rflags: u64,
) -> bool {
    false
}

pub(crate) fn service_address_space_frames_were_transferred() -> bool {
    false
}

pub(crate) fn service_restart_stack_was_scrubbed() -> bool {
    false
}

pub(crate) fn stop_configured_container() {}

pub(crate) fn supervisor_access_prevention_enabled() -> bool {
    false
}

pub(crate) fn supervisor_execution_prevention_enabled() -> bool {
    false
}

pub(crate) fn suspend_configured_container() {}

pub(crate) fn take_container_host_reboot_request() -> bool {
    false
}

pub(crate) fn take_container_host_shutdown_request() -> bool {
    false
}

pub(crate) fn take_container_install_request() -> bool {
    false
}

pub(crate) fn take_container_pull_request() -> bool {
    false
}

pub(crate) fn take_container_restart_request() -> bool {
    false
}

pub(crate) fn take_network_dhcp_request() -> bool {
    false
}

pub(crate) fn take_network_ping_request() -> Option<u32> {
    None
}

pub(crate) fn user_mode_instruction_prevention_enabled() -> bool {
    false
}

pub(crate) fn verify_breakpoint() -> bool {
    false
}

pub(crate) fn verify_cross_cpu_linux_runtime_mechanisms() -> bool {
    false
}

pub(crate) fn verify_linux_elf_entry(execution: &LinuxElfExecution<'_>) -> LinuxElfResult {
    todo!("aarch64 cpu::verify_linux_elf_entry")
}

pub(crate) fn verify_linux_mmap_frame_quota() -> bool {
    false
}

pub(crate) fn verify_linux_mmap_process_restore() -> bool {
    false
}

pub(crate) fn verify_linux_tls_context_contract() -> bool {
    false
}

pub(crate) fn verify_synchronous_poll_budget() -> bool {
    false
}

pub(crate) fn verify_user_fs_base_installation() -> bool {
    false
}

pub(crate) fn write_linux_runtime_syscall_trace() {}

// --- aarch64 port compatibility additions ---
pub(crate) const LINUX_MMAP_SLOT_COUNT: usize = 4;
pub(crate) const LINUX_RUNTIME_HEAP_PAGES: usize = 16;
pub(crate) const LINUX_RUNTIME_STACK_PAGES: usize = 1;
pub(crate) const LINUX_PROCESS_MAPPING_LIMIT: usize = u16::MAX as usize;
pub(crate) const LINUX_PROCESS_HIERARCHY_LIMIT: usize = 1024;
pub(crate) const LINUX_ACTIVE_IMAGE_MAPPING_LIMIT: usize = 640;
pub(crate) const LINUX_EXEC_MAPPING_LIMIT: usize = 8;
pub(crate) const LINUX_DEPENDENCY_COUNT: usize = 2;
pub(crate) const LINUX_MAIN_MAPPING_COUNT: usize = 8;
pub(crate) const LINUX_DEPENDENCY_MAPPING_COUNT: usize = 8;

#[derive(Clone, Copy)]
pub(crate) struct LinuxElfResult {
    pub(crate) valid: bool,
    pub(crate) suspended: bool,
    pub(crate) exec_replaced: bool,
    pub(crate) exec_node: u8,
    pub(crate) active_image_mapping_count: usize,
    pub(crate) dependency_bases: [u64; LINUX_DEPENDENCY_COUNT],
    pub(crate) main_frames: [Option<crate::memory::FrameLease>; LINUX_MAIN_MAPPING_COUNT],
    pub(crate) dependency_frames: [[Option<crate::memory::FrameLease>;
        LINUX_DEPENDENCY_MAPPING_COUNT]; LINUX_DEPENDENCY_COUNT],
    pub(crate) exec_mapping_count: usize,
    pub(crate) exec_frames: [Option<crate::memory::FrameLease>; LINUX_EXEC_MAPPING_LIMIT],
    pub(crate) retired_image_count: usize,
    pub(crate) retired_image_frames:
        [Option<crate::memory::FrameLease>; LINUX_ACTIVE_IMAGE_MAPPING_LIMIT],
}

impl LinuxElfResult {
    pub(crate) const FAILED: Self = Self {
        valid: false,
        suspended: false,
        exec_replaced: false,
        exec_node: 0,
        active_image_mapping_count: 0,
        dependency_bases: [0; LINUX_DEPENDENCY_COUNT],
        main_frames: [None; LINUX_MAIN_MAPPING_COUNT],
        dependency_frames: [[None; LINUX_DEPENDENCY_MAPPING_COUNT]; LINUX_DEPENDENCY_COUNT],
        exec_mapping_count: 0,
        exec_frames: [None; LINUX_EXEC_MAPPING_LIMIT],
        retired_image_count: 0,
        retired_image_frames: [None; LINUX_ACTIVE_IMAGE_MAPPING_LIMIT],
    };
}

pub(crate) struct LinuxElfExecution<'a> {
    pub(crate) runtime: bool,
    pub(crate) entry: usize,
    pub(crate) page_table_frames: [crate::memory::FrameLease; 6],
    pub(crate) page_table_frame_count: usize,
    pub(crate) stack: usize,
    pub(crate) stack_frame: crate::memory::FrameLease,
    pub(crate) heap_frame: crate::memory::FrameLease,
    pub(crate) tls_frames: [crate::memory::FrameLease; 2],
    pub(crate) initial_fs_base: usize,
    pub(crate) tls: usize,
    pub(crate) tls_size: usize,
    pub(crate) sibling_fs_base: usize,
    pub(crate) sibling_tls: usize,
    pub(crate) sibling_stack: usize,
    pub(crate) sibling_stack_frame: crate::memory::FrameLease,
    pub(crate) code: usize,
    pub(crate) code_size: usize,
    pub(crate) loader_code: usize,
    pub(crate) loader_code_size: usize,
    pub(crate) data: usize,
    pub(crate) data_size: usize,
    pub(crate) relro: usize,
    pub(crate) relro_size: usize,
    pub(crate) heap: usize,
    pub(crate) heap_size: usize,
    pub(crate) mmap: usize,
    pub(crate) main_mappings: [LinuxFileMapping; LINUX_MAIN_MAPPING_COUNT],
    pub(crate) dependency_base_min: [usize; LINUX_DEPENDENCY_COUNT],
    pub(crate) dependency_base_end: [usize; LINUX_DEPENDENCY_COUNT],
    pub(crate) dependency_mappings:
        [[LinuxRelativeFileMapping; LINUX_DEPENDENCY_MAPPING_COUNT]; LINUX_DEPENDENCY_COUNT],
    pub(crate) exec_expected: bool,
    pub(crate) system_init: bool,
    pub(crate) initial_image_mappings: &'a [LinuxActiveImageMapping],
}

pub(crate) unsafe fn with_supervisor_user_access<T>(operation: impl FnOnce() -> T) -> T {
    operation()
}

pub(crate) fn linux_startup_random() -> Option<[u8; 16]> {
    None
}
pub(crate) fn finalize_linux_exec_page_table_frames(
    _initial: [crate::memory::FrameLease; 6],
    _count: usize,
    _replaced: bool,
) -> bool {
    false
}
pub(crate) fn take_linux_exec_page_table_frames() -> [Option<crate::memory::FrameLease>; 6] {
    [None, None, None, None, None, None]
}
pub(crate) fn take_linux_exec_heap_frame() -> Option<crate::memory::FrameLease> {
    None
}
pub(crate) fn take_linux_exec_tls_frames() -> [Option<crate::memory::FrameLease>; 2] {
    [None, None]
}
pub(crate) fn take_linux_exec_sibling_stack_frame() -> Option<crate::memory::FrameLease> {
    None
}
pub(crate) unsafe fn raw_copy_from_user(
    _output: *mut u8,
    _input: *const u8,
    _length: usize,
) -> usize {
    0
}
pub(crate) unsafe fn raw_copy_to_user(
    _output: *mut u8,
    _input: *const u8,
    _length: usize,
) -> usize {
    0
}
pub(crate) fn reset_process_child_execution_diagnostic() {}
pub(crate) fn resume_suspended_linux_runtime(_mmap: u64) -> LinuxElfResult {
    LinuxElfResult::FAILED
}
pub(crate) fn verify_linux_copy_bounds(_base: u64, _size: usize) -> bool {
    false
}
pub(crate) fn execute_linux_process_child(
    _entry: usize,
    _stack: usize,
    _fs_base: u64,
    _general: [u64; 15],
) -> Option<u8> {
    None
}
pub(crate) fn resume_native_controller(_domain_id: u64) -> bool {
    false
}
pub(crate) fn verify_user_copy_fault_fixups(_mapped_end: u64, _unmapped: u64) -> bool {
    false
}
pub(crate) fn verify_user_syscall(
    _entry: usize,
    _stack: usize,
    _host_handle: u64,
    _console_handle: u64,
    _ipc_handle: u64,
    _root_handle: u64,
    _service_domain: u64,
) -> bool {
    false
}
pub(crate) fn force_next_control_discovery(_domain_id: u64, _discovery_word: u64) -> bool {
    false
}
pub(crate) fn force_next_control_descriptor_reserved(_domain_id: u64) -> bool {
    false
}
pub(crate) fn domain_uses_published_rootfs(_slot: usize) -> bool {
    false
}

pub(crate) fn execute_auxiliary(
    _entry: usize,
    _stack: usize,
    _console_handle: u64,
    _domain_id: u64,
    _service_identity: u64,
) {
}
pub(crate) fn execute_packet_consumer(
    _entry: usize,
    _stack: usize,
    _packet_handle: u64,
    _expected_sequence: u64,
    _more_pending: bool,
    _domain_id: u64,
    _service_identity: u64,
) {
}

pub(crate) fn current_cpu_index() -> usize {
    let mpidr: u64;
    unsafe {
        core::arch::asm!("mrs {}, mpidr_el1", out(reg) mpidr, options(nomem, nostack, preserves_flags));
    }
    (mpidr & 0xff) as usize
}
pub(crate) fn stack_guard_pages() -> [usize; 0] {
    []
}

pub(crate) fn install() -> bool {
    architecture::install()
}
pub(crate) fn user_interrupt_surface_is_minimal() -> bool {
    true
}
pub(crate) fn task_register_denies_user_io() -> bool {
    true
}
