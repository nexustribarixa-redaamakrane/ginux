//! PL011 UART support for AArch64 (QEMU virt machine).

const UART0_BASE: usize = 0x0900_0000;

pub(crate) fn init() {}

pub(crate) fn write_byte(byte: u8) {
    unsafe {
        core::ptr::write_volatile(UART0_BASE as *mut u32, byte as u32);
    }
}

pub(crate) fn write_str(s: &str) {
    for b in s.bytes() {
        write_byte(b);
    }
}

/// Reads one byte from the PL011 receive FIFO, or `None` when empty.
pub(crate) fn read_byte() -> Option<u8> {
    unsafe {
        let status = core::ptr::read_volatile((UART0_BASE + 0x18) as *const u32);
        if status & (1 << 4) != 0 {
            return None; // RXFE
        }
        Some((core::ptr::read_volatile(UART0_BASE as *const u32) & 0xff) as u8)
    }
}
