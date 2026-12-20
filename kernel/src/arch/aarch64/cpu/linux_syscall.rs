//! AArch64 Linux syscall (SVC) dispatch - bring-up subset.
//!
//! Implements the syscalls required by the checked-in static user test
//! binary: `write`, `exit`/`exit_group`, `getpid`/`gettid`, `brk` and
//! anonymous `mmap`.

use super::architecture::ExceptionFrame;
use super::user_elf::{USER_HEAP_BASE, USER_HEAP_LIMIT, USER_MMAP_BASE, USER_MMAP_LIMIT};
use core::sync::atomic::{AtomicU64, Ordering};

static TEST_RETURN_ELR: AtomicU64 = AtomicU64::new(0);
static TEST_RETURN_SP: AtomicU64 = AtomicU64::new(0);

static BRK_CURRENT: AtomicU64 = AtomicU64::new(0);
static MMAP_CURRENT: AtomicU64 = AtomicU64::new(0);
static RANDOM_STATE: AtomicU64 = AtomicU64::new(0);

const SYS_OPENAT: u64 = 56;
const SYS_CLOSE: u64 = 57;
const SYS_LSEEK: u64 = 62;
const SYS_READ: u64 = 63;
const SYS_PREAD64: u64 = 67;
const SYS_PWRITE64: u64 = 68;
const SYS_READV: u64 = 65;
const SYS_WRITEV: u64 = 66;
const SYS_IOCTL: u64 = 29;
const SYS_WRITE: u64 = 64;
const SYS_EXIT: u64 = 93;
const SYS_EXIT_GROUP: u64 = 94;
const SYS_CLOCK_GETTIME: u64 = 113;
const SYS_NANOSLEEP: u64 = 101;
const SYS_CLOCK_NANOSLEEP: u64 = 115;
const SYS_UNAME: u64 = 160;
const SYS_GETPID: u64 = 172;
const SYS_GETTID: u64 = 178;
const SYS_BRK: u64 = 214;
const SYS_MMAP: u64 = 222;
const SYS_GETRANDOM: u64 = 278;
const SYS_DUP: u64 = 23;
const SYS_DUP3: u64 = 24;
const SYS_FCNTL: u64 = 25;
const SYS_PIPE2: u64 = 59;
const SYS_PSELECT6: u64 = 72;
const SYS_CLOCK_GETRES: u64 = 114;
const SYS_SCHED_YIELD: u64 = 124;
const SYS_TIMES: u64 = 153;
const SYS_GETPGRP: u64 = 155;
const SYS_GETPGID: u64 = 156;
const SYS_GETSID: u64 = 157;
const ESRCH: u64 = (-3i64) as u64;
const SYS_GETGROUPS: u64 = 158;
const SYS_GETRLIMIT: u64 = 163;
const SYS_GETTIMEOFDAY: u64 = 169;
const SYS_SYSINFO: u64 = 179;
const SYS_GETPPID: u64 = 173;
const SYS_GETUID: u64 = 174;
const SYS_GETEUID: u64 = 175;
const SYS_GETGID: u64 = 176;
const SYS_GETEGID: u64 = 177;

const ENOENT: u64 = (-2i64) as u64;
const EBADF: u64 = (-9i64) as u64;
const EFAULT: u64 = (-14i64) as u64;
const ESPIPE: u64 = (-29i64) as u64;
const EINVAL: u64 = (-22i64) as u64;
const ENOMEM: u64 = (-12i64) as u64;
const EMFILE: u64 = (-24i64) as u64;

const FD_LIMIT: usize = 1024;
const FILE_SLOT_LIMIT: usize = 4;
const FILE_SLOT_CAPACITY: usize = 8192;

const FD_FREE: u8 = 0;
const FD_CONSOLE: u8 = 1;
const FD_FILE: u8 = 2;
const FD_PIPE_READ: u8 = 3;
const FD_PIPE_WRITE: u8 = 4;

const SEEK_SET: u64 = 0;
const SEEK_CUR: u64 = 1;
const SEEK_END: u64 = 2;
const IOV_MAX: u64 = 16;

const CLOCK_REALTIME: u64 = 0;
const CLOCK_MONOTONIC: u64 = 1;
const TIMER_ABSTIME: u64 = 1;

const O_WRONLY: u32 = 1;
const O_NONBLOCK: u32 = 0x800;
const O_CLOEXEC: u32 = 0x80000;
const FD_CLOEXEC: u32 = 1;
const F_GETFD: u64 = 1;
const F_SETFD: u64 = 2;
const F_GETFL: u64 = 3;
const F_SETFL: u64 = 4;
const FIONREAD: u64 = 0x541b;
const EAGAIN: u64 = (-11i64) as u64;
const EPIPE: u64 = (-32i64) as u64;

const PIPE_LIMIT: usize = 4;
const PIPE_CAPACITY: usize = 256;

#[derive(Clone, Copy)]
struct Pipe {
    buffer: [u8; PIPE_CAPACITY],
    read: usize,
    write: usize,
    count: usize,
    read_flags: u32,
    write_flags: u32,
    used: bool,
}

const PIPE_EMPTY: Pipe = Pipe {
    buffer: [0; PIPE_CAPACITY],
    read: 0,
    write: 0,
    count: 0,
    read_flags: 0,
    write_flags: 0,
    used: false,
};

static mut PIPES: [Pipe; PIPE_LIMIT] = [PIPE_EMPTY; PIPE_LIMIT];

#[derive(Clone, Copy)]
struct FdEntry {
    kind: u8,
    slot: usize,
    offset: usize,
}

const FD_ENTRY_FREE: FdEntry = FdEntry {
    kind: FD_FREE,
    slot: 0,
    offset: 0,
};

static mut FD_TABLE: [FdEntry; FD_LIMIT] = [FD_ENTRY_FREE; FD_LIMIT];
static mut FILE_DATA: [[u8; FILE_SLOT_CAPACITY]; FILE_SLOT_LIMIT] =
    [[0; FILE_SLOT_CAPACITY]; FILE_SLOT_LIMIT];
static mut FILE_LENGTH: [usize; FILE_SLOT_LIMIT] = [0; FILE_SLOT_LIMIT];

const MAP_ANONYMOUS: u64 = 0x20;
const PAGE_SIZE: u64 = 4096;

pub(crate) fn set_test_return(elr: u64, sp: u64) {
    TEST_RETURN_SP.store(sp, Ordering::Release);
    TEST_RETURN_ELR.store(elr, Ordering::Release);
}
pub(crate) fn clear_test_return() {
    TEST_RETURN_ELR.store(0, Ordering::Release);
}
pub(crate) fn test_return_sp_addr() -> *mut u64 {
    core::ptr::addr_of!(TEST_RETURN_SP) as *mut u64
}

/// Resets the per-process heap/mmap/fd state for a fresh user image.
pub(crate) fn reset_user_memory() {
    BRK_CURRENT.store(0, Ordering::Release);
    MMAP_CURRENT.store(0, Ordering::Release);
    unsafe {
        let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
        for entry in table.iter_mut() {
            *entry = FD_ENTRY_FREE;
        }
        // Descriptors 0-7 are the host process's fixed console/control set,
        // so pipes and files are allocated above them (as on x86_64).
        for index in 0..8 {
            table[index] = FdEntry {
                kind: FD_CONSOLE,
                slot: index,
                offset: 0,
            };
        }
        *core::ptr::addr_of_mut!(PIPES) = [PIPE_EMPTY; PIPE_LIMIT];
    }
}

fn user_c_string(pointer: u64, output: &mut [u8]) -> Option<usize> {
    if pointer == 0 {
        return None;
    }
    let mut length = 0usize;
    while length < output.len() {
        let byte = unsafe { core::ptr::read_volatile((pointer as usize + length) as *const u8) };
        if byte == 0 {
            return Some(length);
        }
        output[length] = byte;
        length += 1;
    }
    None
}

/// Converts a path basename to a FAT 8.3 short name.
fn short_name(path: &[u8]) -> Option<[u8; 11]> {
    let start = path
        .iter()
        .rposition(|byte| *byte == b'/')
        .map_or(0, |index| index + 1);
    let name = &path[start..];
    if name.is_empty() {
        return None;
    }
    let mut short = [b' '; 11];
    let mut source = 0usize;
    let mut target = 0usize;
    while source < name.len() && name[source] != b'.' {
        if target >= 8 {
            return None;
        }
        short[target] = name[source].to_ascii_uppercase();
        target += 1;
        source += 1;
    }
    if source < name.len() && name[source] == b'.' {
        source += 1;
        target = 8;
        while source < name.len() {
            if target >= 11 {
                return None;
            }
            short[target] = name[source].to_ascii_uppercase();
            target += 1;
            source += 1;
        }
    }
    Some(short)
}

fn syscall_openat(path_pointer: u64) -> u64 {
    let mut path = [0u8; 64];
    let Some(path_length) = user_c_string(path_pointer, &mut path) else {
        return EFAULT;
    };
    let Some(name) = short_name(&path[..path_length]) else {
        return ENOENT;
    };
    unsafe {
        let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
        let Some(fd) = table.iter().position(|entry| entry.kind == FD_FREE) else {
            return EMFILE;
        };
        let Some(slot) = (0..FILE_SLOT_LIMIT).find(|slot| {
            !table
                .iter()
                .any(|entry| entry.kind == FD_FILE && entry.slot == *slot)
        }) else {
            return EMFILE;
        };
        let buffer = core::slice::from_raw_parts_mut(
            core::ptr::addr_of_mut!(FILE_DATA[slot]) as *mut u8,
            FILE_SLOT_CAPACITY,
        );
        let Some(length) = crate::arch::current::pci::load_file_from_fat_disk(&name, buffer) else {
            return ENOENT;
        };
        let lengths = &mut *core::ptr::addr_of_mut!(FILE_LENGTH);
        lengths[slot] = length;
        table[fd] = FdEntry {
            kind: FD_FILE,
            slot,
            offset: 0,
        };
        fd as u64
    }
}

fn syscall_read(fd: u64, buffer: u64, count: u64) -> u64 {
    unsafe {
        let Some(entry) = (*core::ptr::addr_of!(FD_TABLE))
            .get(fd as usize)
            .copied()
        else {
            return EBADF;
        };
        match entry.kind {
            FD_CONSOLE => {
                if fd != 0 || count == 0 {
                    0
                } else {
                    if buffer < 4096 {
                        return EFAULT;
                    }
                    // Blocking single-byte console read from the PL011.
                    loop {
                        if let Some(byte) = crate::arch::current::uart::read_byte() {
                            core::ptr::write_volatile(buffer as *mut u8, byte);
                            break 1u64;
                        }
                        core::hint::spin_loop();
                    }
                }
            }
            FD_PIPE_READ => syscall_pipe_read(entry.slot, buffer, count),
            FD_PIPE_WRITE => EBADF,
            FD_FILE => {
                if buffer < 4096 && count != 0 {
                    return EFAULT;
                }
                let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
                let entry = &mut table[fd as usize];
                let lengths = &*core::ptr::addr_of!(FILE_LENGTH);
                let available = lengths[entry.slot].saturating_sub(entry.offset);
                let copied = core::cmp::min(available, count as usize);
                if copied != 0 {
                    let source =
                        (core::ptr::addr_of!(FILE_DATA[entry.slot]) as *const u8).add(entry.offset);
                    core::ptr::copy_nonoverlapping(source, buffer as *mut u8, copied);
                    entry.offset += copied;
                }
                copied as u64
            }
            _ => EBADF,
        }
    }
}

/// `pread64(2)`: read at an absolute offset without moving the descriptor's
/// own offset. Pipes are not seekable.
fn syscall_pread64(fd: u64, buffer: u64, count: u64, offset: u64) -> u64 {
    if (offset as i64) < 0 {
        return EINVAL;
    }
    unsafe {
        let entry = (*core::ptr::addr_of!(FD_TABLE)).get(fd as usize).copied();
        let Some(entry) = entry else {
            return EBADF;
        };
        match entry.kind {
            FD_FILE => {
                if buffer < 4096 && count != 0 {
                    return EFAULT;
                }
                let lengths = &*core::ptr::addr_of!(FILE_LENGTH);
                let available = lengths[entry.slot].saturating_sub(offset as usize);
                let copied = core::cmp::min(available, count as usize);
                if copied != 0 {
                    let source =
                        (core::ptr::addr_of!(FILE_DATA[entry.slot]) as *const u8).add(offset as usize);
                    core::ptr::copy_nonoverlapping(source, buffer as *mut u8, copied);
                }
                copied as u64
            }
            FD_PIPE_READ | FD_PIPE_WRITE => ESPIPE,
            _ => EBADF,
        }
    }
}

/// `pwrite64(2)`: write at an absolute offset without moving the descriptor's
/// own offset. Console descriptors ignore the offset; for a file slot the
/// write is bounded by the in-memory buffer capacity.
fn syscall_pwrite64(fd: u64, buffer: u64, count: u64, offset: u64) -> u64 {
    if fd == 1 || fd == 2 {
        return syscall_write(fd, buffer, count);
    }
    if (offset as i64) < 0 {
        return EINVAL;
    }
    if buffer < 4096 && count != 0 {
        return EFAULT;
    }
    unsafe {
        let entry = (*core::ptr::addr_of!(FD_TABLE)).get(fd as usize).copied();
        let Some(entry) = entry else {
            return EBADF;
        };
        match entry.kind {
            FD_FILE => {
                let start = offset as usize;
                let end = match start.checked_add(count as usize) {
                    Some(end) if end <= FILE_SLOT_CAPACITY => end,
                    _ => return EINVAL,
                };
                if count != 0 {
                    let target =
                        (core::ptr::addr_of_mut!(FILE_DATA[entry.slot]) as *mut u8).add(start);
                    core::ptr::copy_nonoverlapping(buffer as *const u8, target, count as usize);
                }
                let lengths = &mut *core::ptr::addr_of_mut!(FILE_LENGTH);
                if end > lengths[entry.slot] {
                    lengths[entry.slot] = end;
                }
                count as u64
            }
            FD_PIPE_WRITE => syscall_pipe_write(entry.slot, buffer, count),
            FD_PIPE_READ => ESPIPE,
            _ => EBADF,
        }
    }
}

fn syscall_write(fd: u64, buffer: u64, count: u64) -> u64 {
    if fd == 1 || fd == 2 {
        let ptr = buffer as *const u8;
        let len = count as usize;
        if !ptr.is_null() && len > 0 && len <= 4096 {
            let slice = unsafe { core::slice::from_raw_parts(ptr, len) };
            crate::serial_write_bytes(slice);
            len as u64
        } else {
            EBADF
        }
    } else {
        match unsafe { (*core::ptr::addr_of!(FD_TABLE)).get(fd as usize).copied() } {
            Some(entry) if entry.kind == FD_PIPE_WRITE => {
                syscall_pipe_write(entry.slot, buffer, count)
            }
            _ => EBADF,
        }
    }
}

/// `lseek(2)`: reposition the offset of a file descriptor opened on the FAT
/// measured root. Pipes keep their offset semantics independent.
fn syscall_lseek(fd: u64, offset: u64, whence: u64) -> u64 {
    unsafe {
        let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
        let Some(entry) = table.get_mut(fd as usize) else {
            return EBADF;
        };
        if entry.kind != FD_FILE {
            return EBADF;
        }
        let base = match whence {
            SEEK_SET => 0i64,
            SEEK_CUR => entry.offset as i64,
            SEEK_END => (*core::ptr::addr_of!(FILE_LENGTH))[entry.slot] as i64,
            _ => return EINVAL,
        };
        let Some(target) = base.checked_add(offset as i64) else {
            return EINVAL;
        };
        if target < 0 {
            return EINVAL;
        }
        entry.offset = target as usize;
        entry.offset as u64
    }
}

/// Reads the `(base, len)` pair of one user-space `struct iovec` (two u64s).
fn read_iovec(iov: u64, index: u64) -> Option<(u64, u64)> {
    if iov < 4096 {
        return None;
    }
    let address = iov as usize + index as usize * 16;
    unsafe {
        Some((
            core::ptr::read_volatile(address as *const u64),
            core::ptr::read_volatile((address + 8) as *const u64),
        ))
    }
}

fn syscall_readv(fd: u64, iov: u64, iovcnt: u64) -> u64 {
    if iovcnt == 0 {
        return 0;
    }
    if iovcnt > IOV_MAX {
        return EINVAL;
    }
    let mut total = 0u64;
    for index in 0..iovcnt {
        let Some((base, length)) = read_iovec(iov, index) else {
            return EFAULT;
        };
        if length == 0 {
            continue;
        }
        if base < 4096 {
            return EFAULT;
        }
        let count = syscall_read(fd, base, length);
        if count == EBADF || count == EFAULT || count > length {
            return if count > length { EFAULT } else { count };
        }
        total += count;
    }
    total
}

fn syscall_writev(fd: u64, iov: u64, iovcnt: u64) -> u64 {
    if iovcnt == 0 {
        return 0;
    }
    if iovcnt > IOV_MAX {
        return EINVAL;
    }
    let mut total = 0u64;
    for index in 0..iovcnt {
        let Some((base, length)) = read_iovec(iov, index) else {
            return EFAULT;
        };
        if length == 0 {
            continue;
        }
        if base < 4096 || length > 4096 {
            return EFAULT;
        }
        let count = syscall_write(fd, base, length);
        if count == EBADF || count == EFAULT || count > length {
            return if count > length { EFAULT } else { count };
        }
        total += count;
    }
    total
}

fn syscall_close(fd: u64) -> u64 {
    unsafe {
        let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
        let Some(entry) = table.get_mut(fd as usize) else {
            return EBADF;
        };
        if entry.kind == FD_FREE {
            return EBADF;
        }
        let (slot, kind) = (entry.slot, entry.kind);
        if fd > 7 {
            *entry = FD_ENTRY_FREE;
        }
        if kind == FD_PIPE_READ || kind == FD_PIPE_WRITE {
            release_pipe_if_unused(slot);
        }
        0
    }
}

fn syscall_uname(pointer: u64) -> u64 {
    if pointer < 4096 {
        return EFAULT;
    }
    let fields: [&[u8]; 6] = [
        b"Ginux",
        b"ginux",
        b"0.1.0-aarch64",
        b"bring-up",
        b"aarch64",
        b"(none)",
    ];
    unsafe {
        let output = pointer as *mut u8;
        for (index, field) in fields.iter().enumerate() {
            let base = output.add(index * 65);
            core::ptr::write_bytes(base, 0, 65);
            core::ptr::copy_nonoverlapping(field.as_ptr(), base, field.len().min(64));
        }
    }
    0
}

fn syscall_clock_gettime(clock_id: u64, pointer: u64) -> u64 {
    let id = clock_id & 0xffff_ffff;
    if id == 10 || id > 11 {
        return EINVAL;
    }
    if pointer < 4096 {
        return EFAULT;
    }
    // 0 = REALTIME, 5 = REALTIME_COARSE, 8 = REALTIME_ALARM.
    let (seconds, nanoseconds) = if matches!(id, 0 | 5 | 8) {
        realtime_now()
    } else {
        monotonic_now()
    };
    unsafe {
        core::ptr::write_volatile(pointer as *mut u64, seconds);
        core::ptr::write_volatile((pointer as *mut u64).add(1), nanoseconds);
    }
    0
}

/// Converts a user-space `struct timespec` into architected-counter ticks.
fn timespec_ticks(pointer: u64) -> Option<Option<u64>> {
    if pointer < 4096 {
        return Some(None); // EFAULT
    }
    let seconds = unsafe { core::ptr::read_volatile(pointer as *const u64) };
    let nanos = unsafe { core::ptr::read_volatile((pointer as usize + 8) as *const u64) };
    if nanos >= 1_000_000_000 {
        return None; // EINVAL
    }
    let frequency = crate::arch::current::timer::monotonic_frequency().unwrap_or(62_500_000);
    let fractional = ((nanos as u128 * frequency as u128) / 1_000_000_000) as u64;
    Some(Some(
        seconds.saturating_mul(frequency).saturating_add(fractional),
    ))
}

fn clear_remainder(remain: u64) {
    if remain >= 4096 {
        unsafe {
            core::ptr::write_volatile(remain as *mut u64, 0);
            core::ptr::write_volatile((remain as usize + 8) as *mut u64, 0);
        }
    }
}

fn wait_until(target: u64) {
    while crate::arch::current::timer::timestamp_counter() < target {
        core::hint::spin_loop();
    }
}

/// `nanosleep(2)`: relative sleep measured on the architected counter, so the
/// elapsed time is observable through `clock_gettime(CLOCK_MONOTONIC)`.
fn syscall_nanosleep(request: u64, remain: u64) -> u64 {
    match timespec_ticks(request) {
        None => EINVAL,
        Some(None) => EFAULT,
        Some(Some(ticks)) => {
            clear_remainder(remain);
            wait_until(crate::arch::current::timer::timestamp_counter().saturating_add(ticks));
            0
        }
    }
}

/// `clock_nanosleep(2)`: monotonic relative or absolute sleep. Other clocks
/// are rejected rather than silently treated as monotonic.
fn syscall_clock_nanosleep(clock_id: u64, flags: u64, request: u64, remain: u64) -> u64 {
    let id = clock_id & 0xffff_ffff;
    if !matches!(id, CLOCK_REALTIME | CLOCK_MONOTONIC) || flags & !TIMER_ABSTIME != 0 {
        return EINVAL;
    }
    match timespec_ticks(request) {
        None => EINVAL,
        Some(None) => EFAULT,
        Some(Some(ticks)) => {
            clear_remainder(remain);
            let target = if flags & TIMER_ABSTIME != 0 {
                ticks
            } else {
                crate::arch::current::timer::timestamp_counter().saturating_add(ticks)
            };
            wait_until(target);
            0
        }
    }
}

fn next_random() -> u64 {
    let mut state = RANDOM_STATE.load(Ordering::Relaxed);
    if state == 0 {
        state = crate::arch::current::timer::timestamp_counter() | 1;
    }
    state ^= state >> 12;
    state ^= state << 25;
    state ^= state >> 27;
    RANDOM_STATE.store(state, Ordering::Relaxed);
    state.wrapping_mul(0x2545_f491_4f6c_dd1d)
}

fn syscall_getrandom(buffer: u64, length: u64, flags: u64) -> u64 {
    const GRND_SUPPORTED: u64 = 1 | 2 | 4;
    if flags & !GRND_SUPPORTED != 0 || flags & (2 | 4) == (2 | 4) {
        return EINVAL;
    }
    if buffer < 4096 && length != 0 {
        return EFAULT;
    }
    if length == 0 {
        return 0;
    }
    let mut written = 0usize;
    while written < length as usize {
        let value = next_random().to_le_bytes();
        let chunk = core::cmp::min(8, length as usize - written);
        unsafe {
            core::ptr::copy_nonoverlapping(
                value.as_ptr(),
                (buffer as usize + written) as *mut u8,
                chunk,
            );
        }
        written += chunk;
    }
    length
}

fn syscall_brk(request: u64) -> u64 {
    let mut current = BRK_CURRENT.load(Ordering::Acquire);
    if current == 0 {
        current = USER_HEAP_BASE;
        BRK_CURRENT.store(current, Ordering::Release);
    }
    if request == 0 {
        return current;
    }
    if !(USER_HEAP_BASE..=USER_HEAP_LIMIT).contains(&request) {
        return current;
    }
    BRK_CURRENT.store(request, Ordering::Release);
    request
}

fn syscall_mmap(address: u64, length: u64, _prot: u64, flags: u64, fd: u64, _offset: u64) -> u64 {
    if address != 0 || length == 0 || (flags & MAP_ANONYMOUS) == 0 {
        return EINVAL;
    }
    if fd != u64::MAX && fd != 0 {
        return EINVAL;
    }
    let Some(length) = length
        .checked_add(PAGE_SIZE - 1)
        .map(|value| value & !(PAGE_SIZE - 1))
    else {
        return ENOMEM;
    };
    loop {
        let current = MMAP_CURRENT.load(Ordering::Acquire);
        let base = if current == 0 {
            USER_MMAP_BASE
        } else {
            current
        };
        let Some(end) = base.checked_add(length) else {
            return ENOMEM;
        };
        if end > USER_MMAP_LIMIT {
            return ENOMEM;
        }
        if MMAP_CURRENT
            .compare_exchange(current, end, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            unsafe {
                core::ptr::write_bytes(base as *mut u8, 0, length as usize);
            }
            return base;
        }
    }
}

/// Snapshots the pending EL0-to-kernel return target (used when the kernel
/// runs a nested tool and must preserve the outer caller's continuation).
pub(crate) fn test_return_state() -> (u64, u64) {
    (
        TEST_RETURN_ELR.load(Ordering::Acquire),
        TEST_RETURN_SP.load(Ordering::Acquire),
    )
}

pub(crate) fn restore_test_return(elr: u64, sp: u64) {
    TEST_RETURN_SP.store(sp, Ordering::Release);
    TEST_RETURN_ELR.store(elr, Ordering::Release);
}

/// Returns from EL0 to the kernel test/runner continuation, if one is set.
pub(crate) fn return_to_kernel(frame: &mut ExceptionFrame, status: u64) -> bool {
    let ret_elr = TEST_RETURN_ELR.load(Ordering::Acquire);
    if ret_elr == 0 {
        return false;
    }
    frame.elr = ret_elr;
    frame.sp = TEST_RETURN_SP.load(Ordering::Acquire);
    frame.spsr = 0x5; // EL1h
    frame.regs[0] = status;
    TEST_RETURN_ELR.store(0, Ordering::Release);
    true
}

static REALTIME_EPOCH: AtomicU64 = AtomicU64::new(0);

/// Wall-clock epoch (UEFI unix time at boot) added to the monotonic timer.
pub(crate) fn set_realtime_epoch(seconds: u64) {
    REALTIME_EPOCH.store(seconds, Ordering::Release);
}

fn monotonic_now() -> (u64, u64) {
    let frequency = crate::arch::current::timer::monotonic_frequency().unwrap_or(62_500_000);
    let counter = crate::arch::current::timer::timestamp_counter();
    (counter / frequency, (counter % frequency) * 1_000_000_000 / frequency)
}

fn realtime_now() -> (u64, u64) {
    let (seconds, nanoseconds) = monotonic_now();
    (
        REALTIME_EPOCH.load(Ordering::Acquire).saturating_add(seconds),
        nanoseconds,
    )
}

fn syscall_gettimeofday(pointer: u64) -> u64 {
    if pointer < 4096 {
        return EFAULT;
    }
    let (seconds, nanoseconds) = realtime_now();
    unsafe {
        core::ptr::write_volatile(pointer as *mut u64, seconds);
        core::ptr::write_volatile((pointer as *mut u64).add(1), nanoseconds / 1_000);
    }
    0
}

/// x86-numbered `time(2)` compatibility entry (AArch64 has no `time` call).
fn syscall_time(pointer: u64) -> u64 {
    let (seconds, _) = realtime_now();
    if pointer != 0 {
        if pointer < 4096 {
            return EFAULT;
        }
        unsafe {
            core::ptr::write_volatile(pointer as *mut u64, seconds);
        }
    }
    seconds
}

fn syscall_sysinfo(pointer: u64) -> u64 {
    if pointer < 4096 {
        return EFAULT;
    }
    let mut information = [0u8; 112];
    let frequency = crate::arch::current::timer::monotonic_frequency().unwrap_or(62_500_000);
    let uptime = crate::arch::current::timer::timestamp_counter() / frequency;
    information[0..8].copy_from_slice(&uptime.to_le_bytes());
    if let Some((total, available)) = crate::memory::frame_counts() {
        information[32..40].copy_from_slice(&total.saturating_mul(4096).to_le_bytes());
        information[40..48].copy_from_slice(&available.saturating_mul(4096).to_le_bytes());
    }
    information[80..82].copy_from_slice(&1u16.to_le_bytes()); // one host process
    information[104..108].copy_from_slice(&1u32.to_le_bytes()); // mem_unit
    unsafe {
        core::ptr::copy_nonoverlapping(information.as_ptr(), pointer as *mut u8, information.len());
    }
    0
}

fn syscall_getrlimit(resource: u64, pointer: u64) -> u64 {
    if pointer < 4096 {
        return EFAULT;
    }
    // Linux takes the resource as an int; high register bits are ignored.
    let resource = resource & 0xffff_ffff;
    if resource >= 16 {
        return EINVAL;
    }
    let (soft, hard) = match resource {
        7 => (1024u64, 4096u64), // RLIMIT_NOFILE
        13 | 14 => (0, 0),       // RLIMIT_NICE / RLIMIT_RTPRIO
        _ => (1u64 << 20, 1u64 << 20),
    };
    unsafe {
        core::ptr::write_volatile(pointer as *mut u64, soft);
        core::ptr::write_volatile((pointer as *mut u64).add(1), hard);
    }
    0
}

fn syscall_times(pointer: u64) -> u64 {
    if pointer != 0 {
        unsafe {
            core::ptr::write_bytes(pointer as *mut u64, 0, 4);
        }
    }
    let frequency = crate::arch::current::timer::monotonic_frequency().unwrap_or(62_500_000);
    crate::arch::current::timer::timestamp_counter().saturating_mul(100) / frequency
}

fn syscall_clock_getres(pointer: u64) -> u64 {
    if pointer == 0 {
        return EFAULT;
    }
    let frequency = crate::arch::current::timer::monotonic_frequency().unwrap_or(62_500_000);
    let nanoseconds = 1_000_000_000 / frequency.max(1);
    unsafe {
        core::ptr::write_volatile(pointer as *mut u64, 0);
        core::ptr::write_volatile((pointer as *mut u64).add(1), nanoseconds);
    }
    0
}

fn syscall_getpgid(pid: u64) -> u64 {
    match (pid & 0xffff_ffff) as u32 {
        0 | 1 => 1,
        _ => ESRCH,
    }
}

fn syscall_getgroups(size: u64, list: u64) -> u64 {
    let size = (size & 0xffff_ffff) as u32;
    if size > 65536 {
        return EINVAL;
    }
    if size == 0 {
        return 1; // one supplementary group
    }
    if list < 4096 {
        return EFAULT;
    }
    unsafe {
        core::ptr::write_volatile(list as *mut u32, 0);
    }
    1
}

fn syscall_dup(fd: u64) -> u64 {
    unsafe {
        let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
        let Some(entry) = table.get(fd as usize).copied() else {
            return EBADF;
        };
        if entry.kind == FD_FREE {
            return EBADF;
        }
        let Some(duplicate) = table.iter().position(|slot| slot.kind == FD_FREE) else {
            return EMFILE;
        };
        table[duplicate] = entry;
        duplicate as u64
    }
}

fn syscall_dup3(fd: u64, new_fd: u64, flags: u64) -> u64 {
    if flags & !(O_CLOEXEC as u64) != 0 || fd == new_fd {
        return EINVAL;
    }
    if new_fd as usize >= FD_LIMIT {
        return EBADF;
    }
    unsafe {
        let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
        let Some(entry) = table.get(fd as usize).copied() else {
            return EBADF;
        };
        if entry.kind == FD_FREE {
            return EBADF;
        }
        let replaced = table[new_fd as usize];
        table[new_fd as usize] = FdEntry {
            kind: entry.kind,
            slot: entry.slot,
            offset: usize::from(flags & O_CLOEXEC as u64 != 0),
        };
        if replaced.kind == FD_PIPE_READ || replaced.kind == FD_PIPE_WRITE {
            release_pipe_if_unused(replaced.slot);
        }
        new_fd
    }
}

/// x86-numbered `dup2(2)` compatibility entry (AArch64 has no `dup2`).
fn syscall_dup2(fd: u64, new_fd: u64) -> u64 {
    if new_fd as usize >= FD_LIMIT {
        return EBADF;
    }
    if fd == new_fd {
        return match unsafe { (*core::ptr::addr_of!(FD_TABLE)).get(fd as usize) } {
            Some(entry) if entry.kind != FD_FREE => fd,
            _ => EBADF,
        };
    }
    syscall_dup3(fd, new_fd, 0)
}

fn pipe_end_open(slot: usize, kind: u8) -> bool {
    let table = unsafe { &*core::ptr::addr_of!(FD_TABLE) };
    table
        .iter()
        .any(|entry| entry.kind == kind && entry.slot == slot)
}

fn release_pipe_if_unused(slot: usize) {
    if slot < PIPE_LIMIT && !pipe_end_open(slot, FD_PIPE_READ) && !pipe_end_open(slot, FD_PIPE_WRITE)
    {
        unsafe {
            (*core::ptr::addr_of_mut!(PIPES))[slot] = PIPE_EMPTY;
        }
    }
}

fn syscall_pipe2(descriptors: u64, flags: u64) -> u64 {
    let flags = flags as u32;
    if flags & !(O_NONBLOCK | O_CLOEXEC) != 0 {
        return EINVAL;
    }
    if descriptors < 4096 {
        return EFAULT;
    }
    unsafe {
        let pipes = &mut *core::ptr::addr_of_mut!(PIPES);
        let Some(slot) = pipes.iter().position(|pipe| !pipe.used) else {
            return EMFILE;
        };
        let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
        let Some(reader) = table.iter().position(|entry| entry.kind == FD_FREE) else {
            return EMFILE;
        };
        let Some(writer) = table
            .iter()
            .enumerate()
            .position(|(index, entry)| entry.kind == FD_FREE && index != reader)
        else {
            return EMFILE;
        };
        pipes[slot] = Pipe {
            used: true,
            read_flags: flags & O_NONBLOCK,
            write_flags: flags & O_NONBLOCK,
            ..PIPE_EMPTY
        };
        let cloexec = (flags & O_CLOEXEC) as usize;
        table[reader] = FdEntry { kind: FD_PIPE_READ, slot, offset: cloexec };
        table[writer] = FdEntry { kind: FD_PIPE_WRITE, slot, offset: cloexec };
        core::ptr::write_volatile(descriptors as *mut i32, reader as i32);
        core::ptr::write_volatile((descriptors as *mut i32).add(1), writer as i32);
    }
    0
}

fn syscall_pipe_read(slot: usize, address: u64, length: u64) -> u64 {
    if length == 0 {
        return 0;
    }
    if address < 4096 {
        return EFAULT;
    }
    unsafe {
        let pipe = &mut (*core::ptr::addr_of_mut!(PIPES))[slot];
        if pipe.count == 0 {
            if !pipe_end_open(slot, FD_PIPE_WRITE) {
                return 0; // EOF
            }
            if pipe.read_flags & O_NONBLOCK != 0 {
                return EAGAIN;
            }
            return 0;
        }
        let copied = core::cmp::min(length as usize, pipe.count);
        for index in 0..copied {
            let byte = pipe.buffer[pipe.read];
            pipe.read = (pipe.read + 1) % PIPE_CAPACITY;
            pipe.count -= 1;
            core::ptr::write_volatile((address as usize + index) as *mut u8, byte);
        }
        copied as u64
    }
}

fn syscall_pipe_write(slot: usize, address: u64, length: u64) -> u64 {
    if length == 0 {
        return 0;
    }
    if address < 4096 {
        return EFAULT;
    }
    if !pipe_end_open(slot, FD_PIPE_READ) {
        return EPIPE;
    }
    unsafe {
        let pipe = &mut (*core::ptr::addr_of_mut!(PIPES))[slot];
        let mut written = 0usize;
        while written < length as usize && pipe.count < PIPE_CAPACITY {
            let byte = core::ptr::read_volatile((address as usize + written) as *const u8);
            pipe.buffer[pipe.write] = byte;
            pipe.write = (pipe.write + 1) % PIPE_CAPACITY;
            pipe.count += 1;
            written += 1;
        }
        if written == 0 && pipe.write_flags & O_NONBLOCK != 0 {
            return EAGAIN;
        }
        written as u64
    }
}

fn syscall_fcntl(fd: u64, command: u64, argument: u64) -> u64 {
    unsafe {
        let table = &mut *core::ptr::addr_of_mut!(FD_TABLE);
        let Some(entry) = table.get_mut(fd as usize) else {
            return EBADF;
        };
        if entry.kind == FD_FREE {
            return EBADF;
        }
        match command {
            F_GETFD => u64::from(entry.offset as u32 & FD_CLOEXEC),
            F_SETFD => {
                entry.offset = (argument as u32 & FD_CLOEXEC) as usize;
                0
            }
            F_GETFL => {
                let access = match entry.kind {
                    FD_PIPE_WRITE => u64::from(O_WRONLY),
                    _ => 0,
                };
                let pipe = &(*core::ptr::addr_of!(PIPES))[entry.slot];
                let nonblock = match entry.kind {
                    FD_PIPE_READ => pipe.read_flags,
                    FD_PIPE_WRITE => pipe.write_flags,
                    _ => 0,
                };
                access | u64::from(nonblock & O_NONBLOCK)
            }
            F_SETFL => {
                let flags = argument as u32 & O_NONBLOCK;
                if entry.slot < PIPE_LIMIT {
                    let pipe = &mut (*core::ptr::addr_of_mut!(PIPES))[entry.slot];
                    match entry.kind {
                        FD_PIPE_READ => pipe.read_flags = flags,
                        FD_PIPE_WRITE => pipe.write_flags = flags,
                        _ => {}
                    }
                }
                0
            }
            _ => EINVAL,
        }
    }
}

const POLLIN: i16 = 0x1;
const POLLOUT: i16 = 0x4;
const POLLERR: i16 = 0x8;
const POLLHUP: i16 = 0x10;
const POLLNVAL: i16 = 0x20;

#[repr(C)]
#[derive(Clone, Copy)]
struct PollFd {
    descriptor: i32,
    events: i16,
    returned: i16,
}

/// x86-numbered `poll(2)` compatibility entry.
fn syscall_poll(fds: u64, count: u64, _timeout: u64) -> u64 {
    if count > 64 {
        return EINVAL;
    }
    if count == 0 {
        return 0;
    }
    if fds < 4096 {
        return EFAULT;
    }
    let entries =
        unsafe { core::slice::from_raw_parts_mut(fds as *mut PollFd, count as usize) };
    let mut ready = 0u64;
    for entry in entries.iter_mut() {
        entry.returned = 0;
        if entry.descriptor < 0 {
            continue;
        }
        let descriptor = entry.descriptor as u64;
        let Some(fd) = (unsafe { (*core::ptr::addr_of!(FD_TABLE)).get(descriptor as usize).copied() })
        else {
            entry.returned = POLLNVAL;
            ready += 1;
            continue;
        };
        match fd.kind {
            FD_FREE => entry.returned = POLLNVAL,
            FD_CONSOLE => entry.returned = POLLOUT,
            FD_FILE => entry.returned = POLLIN,
            FD_PIPE_READ => unsafe {
                let pipe = &(*core::ptr::addr_of!(PIPES))[fd.slot];
                if pipe.count > 0 {
                    entry.returned |= POLLIN;
                }
                if !pipe_end_open(fd.slot, FD_PIPE_WRITE) {
                    entry.returned |= POLLHUP;
                }
            },
            FD_PIPE_WRITE => {
                if pipe_end_open(fd.slot, FD_PIPE_READ) {
                    entry.returned |= POLLOUT;
                } else {
                    entry.returned |= POLLERR | POLLHUP;
                }
            }
            _ => entry.returned = POLLNVAL,
        }
        entry.returned &= entry.events | POLLERR | POLLHUP | POLLNVAL;
        if entry.returned != 0 {
            ready += 1;
        }
    }
    ready
}

fn fd_ready(fd: usize, for_read: bool, for_write: bool) -> Option<bool> {
    let entry = unsafe { (*core::ptr::addr_of!(FD_TABLE)).get(fd).copied() }?;
    if entry.kind == FD_FREE {
        return None;
    }
    Some(match entry.kind {
        FD_PIPE_READ => unsafe {
            let pipe = (*core::ptr::addr_of!(PIPES))[entry.slot];
            for_read && (pipe.count > 0 || !pipe_end_open(entry.slot, FD_PIPE_WRITE))
        },
        FD_PIPE_WRITE => for_write && pipe_end_open(entry.slot, FD_PIPE_READ),
        FD_CONSOLE => for_write,
        FD_FILE => for_read,
        _ => false,
    })
}

fn select_sets(nfds: u64, readfds: u64, writefds: u64, exceptfds: u64) -> u64 {
    let words = ((nfds as usize) + 63) / 64;
    let mut ready = 0u64;
    for word in 0..words {
        let base = word * 64;
        for (address, for_read, for_write) in
            [(readfds, true, false), (writefds, false, true), (exceptfds, false, false)]
        {
            if address == 0 {
                continue;
            }
            let slot = (address as usize + word * 8) as *mut u64;
            let bits = unsafe { core::ptr::read_volatile(slot) };
            let mut kept = 0u64;
            for bit in 0..64 {
                if bits & (1 << bit) == 0 {
                    continue;
                }
                let fd = base + bit;
                if fd >= nfds as usize {
                    continue;
                }
                let Some(ready) = fd_ready(fd, for_read, for_write) else {
                    return EBADF;
                };
                if ready {
                    kept |= 1 << bit;
                }
            }
            unsafe { core::ptr::write_volatile(slot, kept) };
            ready += u64::from(kept.count_ones());
        }
    }
    ready
}

/// x86-numbered `select(2)` compatibility entry.
fn syscall_pselect6(
    nfds: u64,
    readfds: u64,
    writefds: u64,
    exceptfds: u64,
    timespec: u64,
    sigmask: u64,
) -> u64 {
    if nfds > 1024 {
        return EINVAL;
    }
    for address in [readfds, writefds, exceptfds] {
        if address != 0 && address < 4096 {
            return EFAULT;
        }
    }
    if timespec != 0 {
        if timespec < 4096 {
            return EFAULT;
        }
        let seconds = unsafe { core::ptr::read_unaligned(timespec as *const i64) };
        let nanoseconds = unsafe { core::ptr::read_unaligned((timespec as *const i64).add(1)) };
        if seconds < 0 || !(0..1_000_000_000).contains(&nanoseconds) {
            return EINVAL;
        }
    }
    if sigmask != 0 {
        if sigmask < 4096 {
            return EFAULT;
        }
        // The kernel sigmask argument is { const sigset_t *ss; size_t ss_len; }.
        let address = unsafe { core::ptr::read_unaligned(sigmask as *const u64) };
        let size = unsafe { core::ptr::read_unaligned((sigmask as *const u64).add(1)) };
        if size != 8 {
            return EINVAL;
        }
        if address != 0 && address < 4096 {
            return EFAULT;
        }
    }
    select_sets(nfds, readfds, writefds, exceptfds)
}

fn syscall_fionread(fd: u64, address: u64) -> u64 {
    if address < 4096 {
        return EFAULT;
    }
    unsafe {
        let table = &*core::ptr::addr_of!(FD_TABLE);
        let Some(entry) = table.get(fd as usize) else {
            return EBADF;
        };
        let available = match entry.kind {
            FD_PIPE_READ => (*core::ptr::addr_of!(PIPES))[entry.slot].count as i32,
            FD_PIPE_WRITE => 0,
            FD_CONSOLE => 0,
            FD_FILE => 0,
            _ => return EBADF,
        };
        core::ptr::write_volatile(address as *mut i32, available);
    }
    0
}

pub(crate) fn handle_svc(frame: &mut ExceptionFrame) {
    let nr = frame.regs[8];
    let a0 = frame.regs[0];
    let a1 = frame.regs[1];
    let a2 = frame.regs[2];
    let a3 = frame.regs[3];
    let a4 = frame.regs[4];
    let a5 = frame.regs[5];
    crate::arch::current::cpu::native::trace_syscall(nr, a0, a1, a4);
    let ret = match nr {
        SYS_WRITE => syscall_write(a0, a1, a2),
        SYS_EXIT | SYS_EXIT_GROUP => {
            if crate::scheduler::aarch64_user_exit(frame, a0) {
                return;
            }
            if return_to_kernel(frame, a0) {
                return;
            }
            crate::serial_write("ginux: aarch64 userspace exited\r\n");
            loop {
                core::hint::spin_loop();
            }
        }
        crate::scheduler::A64S_THREAD_EXIT => {
            crate::scheduler::aarch64_thread_exit(frame);
            return;
        }
        crate::scheduler::A64S_THREAD_BLOCK => {
            crate::scheduler::aarch64_block_current(frame, a1);
            return;
        }
        crate::scheduler::A64S_THREAD_WAKE => {
            frame.regs[0] = if crate::scheduler::aarch64_wake_thread(a1) { 1 } else { 0 };
            return;
        }
        crate::scheduler::A64S_THREAD_YIELD => {
            crate::scheduler::aarch64_yield_current(frame);
            return;
        }
        SYS_IOCTL if a1 == FIONREAD => syscall_fionread(a0, a2),
        SYS_IOCTL if a1 == ginux_native_abi::GINUX_CONTROL_IOCTL => {
            match crate::arch::current::cpu::native::dispatch_ioctl(frame, a0, a2) {
                Some(value) => value,
                None => return,
            }
        }
        SYS_OPENAT => syscall_openat(a1),
        SYS_LSEEK => syscall_lseek(a0, a1, a2),
        SYS_READ => syscall_read(a0, a1, a2),
        SYS_PREAD64 => syscall_pread64(a0, a1, a2, a3),
        SYS_PWRITE64 => syscall_pwrite64(a0, a1, a2, a3),
        SYS_READV => syscall_readv(a0, a1, a2),
        SYS_WRITEV => syscall_writev(a0, a1, a2),
        SYS_CLOSE => syscall_close(a0),
        SYS_GETPID | SYS_GETTID => 1,
        SYS_BRK => syscall_brk(a0),
        SYS_MMAP => syscall_mmap(a0, a1, a2, a3, a4, a5),
        SYS_UNAME => syscall_uname(a0),
        SYS_CLOCK_GETTIME => syscall_clock_gettime(a0, a1),
        SYS_NANOSLEEP => syscall_nanosleep(a0, a1),
        SYS_CLOCK_NANOSLEEP => syscall_clock_nanosleep(a0, a1, a2, a3),
        201 => syscall_time(a0), // x86-numbered time(2) compatibility
        7 => syscall_poll(a0, a1, a2), // x86-numbered poll(2) compatibility
        SYS_PSELECT6 => syscall_pselect6(a0, a1, a2, a3, a4, a5),
        SYS_GETRANDOM => syscall_getrandom(a0, a1, a2),
        SYS_DUP => syscall_dup(a0),
        SYS_DUP3 => syscall_dup3(a0, a1, a2),
        SYS_PIPE2 => syscall_pipe2(a0, a1),
        SYS_FCNTL => syscall_fcntl(a0, a1, a2),
        33 => syscall_dup2(a0, a1), // x86-numbered dup2 compatibility
        SYS_GETTIMEOFDAY => syscall_gettimeofday(a0),
        SYS_GETRLIMIT => syscall_getrlimit(a0, a1),
        SYS_SYSINFO => syscall_sysinfo(a0),
        SYS_TIMES => syscall_times(a0),
        SYS_CLOCK_GETRES => syscall_clock_getres(a1),
        SYS_GETUID | SYS_GETGID | SYS_GETEUID | SYS_GETEGID => 0,
        SYS_GETPPID => 0,
        SYS_GETPGRP => 1,
        SYS_GETPGID | SYS_GETSID => syscall_getpgid(a0),
        SYS_GETGROUPS => syscall_getgroups(a0, a1),
        SYS_SCHED_YIELD => 0,
        SYS_PSELECT6 => 0,
        _ => (-38i64) as u64,
    };
    frame.regs[0] = ret;
    // ELR_EL1 already holds the preferred return address (the instruction
    // after SVC), so it must not be advanced again here.
}
