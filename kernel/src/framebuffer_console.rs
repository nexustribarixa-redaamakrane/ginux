//! Minimal Unix-style text console on the UEFI GOP framebuffer.
//!
//! This console mirrors kernel diagnostics to the visible framebuffer during
//! boot. It is intentionally inert until [`install`] succeeds and is disabled
//! before the ring-3 controller takes over the display.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use crate::arch::current::pci::{read_mmio_u32, write_mmio_u32};
use crate::console_font;
use crate::ucsx;
use crate::ucsx_tables;

const BYTES_PER_PIXEL: u32 = 4;
const CELL_WIDTH: u32 = console_font::GLYPH_WIDTH as u32 + 2;
const CELL_HEIGHT: u32 = console_font::GLYPH_HEIGHT as u32 + 2;
const MIN_COLUMNS: u32 = 40;
const MIN_ROWS: u32 = 20;
const TEXT_COLOR: u32 = 0xd7_de_e7;
const BACKGROUND: u32 = 0x00_00_00_00;
const GREEN: u32 = 0x00_ff_00;
const RED: u32 = 0xff_00_00;
const GREY: u32 = 0x80_80_80;

#[derive(Clone, Copy)]
struct ConsoleInfo {
    base: u64,
    size: u32,
    width: u32,
    height: u32,
    stride: u32,
    format: u32,
}

static ENABLED: AtomicBool = AtomicBool::new(false);
static PANIC_MODE: AtomicBool = AtomicBool::new(false);
static FROZEN: AtomicBool = AtomicBool::new(false);
static UTF8_BUF: [AtomicU32; 16] = [const { AtomicU32::new(0) }; 16];
static UTF8_LEN: AtomicU32 = AtomicU32::new(0);
static UTF8_EXPECTED: AtomicU32 = AtomicU32::new(0);
static ACTIVE_COLOR: AtomicU32 = AtomicU32::new(TEXT_COLOR);
static SPIN: AtomicU32 = AtomicU32::new(0);
static BASE: AtomicU64 = AtomicU64::new(0);
static SIZE: AtomicU32 = AtomicU32::new(0);
static WIDTH: AtomicU32 = AtomicU32::new(0);
static HEIGHT: AtomicU32 = AtomicU32::new(0);
static STRIDE: AtomicU32 = AtomicU32::new(0);
static FORMAT: AtomicU32 = AtomicU32::new(0);
static COLUMN: AtomicU32 = AtomicU32::new(0);
static ROW: AtomicU32 = AtomicU32::new(0);

fn native_color(format: u32, color: u32) -> u32 {
    if format == 1 {
        color
    } else {
        let red = (color >> 16) & 0xff;
        let green = color & 0x00ff00;
        let blue = color & 0xff;
        (blue << 16) | green | red
    }
}

fn dimensions() -> Option<ConsoleInfo> {
    if !ENABLED.load(Ordering::Acquire) && !PANIC_MODE.load(Ordering::Acquire) {
        return None;
    }
    Some(ConsoleInfo {
        base: BASE.load(Ordering::Relaxed),
        size: SIZE.load(Ordering::Relaxed),
        width: WIDTH.load(Ordering::Relaxed),
        height: HEIGHT.load(Ordering::Relaxed),
        stride: STRIDE.load(Ordering::Relaxed),
        format: FORMAT.load(Ordering::Relaxed),
    })
}

fn put_pixel(info: &ConsoleInfo, x: u32, y: u32, color: u32) -> bool {
    if x >= info.width || y >= info.height {
        return false;
    }
    let Some(row) = (y as u64).checked_mul(info.stride as u64) else {
        return false;
    };
    let Some(offset) = row
        .checked_add(x as u64)
        .and_then(|value| value.checked_mul(BYTES_PER_PIXEL as u64))
    else {
        return false;
    };
    if offset
        .checked_add(BYTES_PER_PIXEL as u64)
        .is_none_or(|end| end > info.size as u64)
    {
        return false;
    }
    let Some(address) = info.base.checked_add(offset) else {
        return false;
    };
    write_mmio_u32(address as usize, native_color(info.format, color));
    true
}

fn fill_row(info: &ConsoleInfo, y: u32, color: u32) {
    for x in 0..info.width {
        let _ = put_pixel(info, x, y, color);
    }
}

pub(crate) fn install(
    base: u64,
    size: usize,
    width: u32,
    height: u32,
    stride: u32,
    format: u32,
) -> bool {
    if ENABLED.load(Ordering::Acquire)
        || base == 0
        || format > 1
        || width < CELL_WIDTH * MIN_COLUMNS
        || height < CELL_HEIGHT * MIN_ROWS
        || stride < width
    {
        return false;
    }
    let Ok(size_u32) = u32::try_from(size) else {
        return false;
    };
    let Some(needed) = (stride as u64)
        .checked_mul(height as u64)
        .and_then(|value| value.checked_mul(BYTES_PER_PIXEL as u64))
    else {
        return false;
    };
    if needed > size_u32 as u64
        || base
            .checked_add(size as u64)
            .is_none_or(|end| end > crate::arch::current::paging::INITIAL_IDENTITY_LIMIT as u64)
    {
        return false;
    }
    BASE.store(base, Ordering::Relaxed);
    SIZE.store(size_u32, Ordering::Relaxed);
    WIDTH.store(width, Ordering::Relaxed);
    HEIGHT.store(height, Ordering::Relaxed);
    STRIDE.store(stride, Ordering::Relaxed);
    FORMAT.store(format, Ordering::Relaxed);
    COLUMN.store(0, Ordering::Relaxed);
    ROW.store(0, Ordering::Relaxed);
    ENABLED.store(true, Ordering::Release);
    // SAFETY: geometry and identity mapping were validated above.
    unsafe {
        core::ptr::write_bytes(base as *mut u8, 0, size);
    }
    true
}

pub(crate) fn disable() {
    ENABLED.store(false, Ordering::Release);
}

pub(crate) fn enter_panic() {
    FROZEN.store(false, Ordering::Release);
    PANIC_MODE.store(true, Ordering::Release);
}

pub(crate) fn shutdown() {
    if let Some(info) = dimensions() {
        // SAFETY: `install` validated the framebuffer base, size, and identity
        // mapping before the console was enabled. A single bulk write clears
        // the whole surface atomically from the guest's point of view, instead
        // of leaving a visible top-to-bottom wipe.
        unsafe {
            core::ptr::write_bytes(info.base as *mut u8, 0, info.size as usize);
        }
    }
    FROZEN.store(true, Ordering::Release);
    disable();
}

fn scroll(info: &ConsoleInfo) {
    for y in CELL_HEIGHT..info.height {
        for x in 0..info.width {
            let Some(src_offset) =
                ((y as u64) * info.stride as u64 + x as u64).checked_mul(BYTES_PER_PIXEL as u64)
            else {
                return;
            };
            let Some(dst_offset) = ((y - CELL_HEIGHT) as u64 * info.stride as u64 + x as u64)
                .checked_mul(BYTES_PER_PIXEL as u64)
            else {
                return;
            };
            if src_offset
                .checked_add(4)
                .is_none_or(|end| end > info.size as u64)
                || dst_offset
                    .checked_add(4)
                    .is_none_or(|end| end > info.size as u64)
            {
                return;
            }
            let value = read_mmio_u32((info.base + src_offset) as usize);
            write_mmio_u32(
                (info.base + dst_offset) as usize,
                native_color(info.format, value),
            );
        }
    }
    for y in info.height - CELL_HEIGHT..info.height {
        fill_row(info, y, BACKGROUND);
    }
}

fn newline(info: &ConsoleInfo) {
    COLUMN.store(0, Ordering::Relaxed);
    let next = ROW.load(Ordering::Relaxed) + 1;
    let rows = info.height / CELL_HEIGHT;
    if next >= rows {
        scroll(info);
        ROW.store(rows - 1, Ordering::Relaxed);
    } else {
        ROW.store(next, Ordering::Relaxed);
    }
}

fn draw_codepoint(codepoint: u32, x: u32, y: u32, info: &ConsoleInfo) {
    let bits = console_font::glyph(ucsx::UcsxChar::from(codepoint)).unwrap_or_else(|| {
        console_font::glyph(ucsx::UcsxChar::from(b'?')).unwrap_or(&[0; console_font::GLYPH_HEIGHT])
    });
    for (row, row_bits) in bits.iter().copied().enumerate() {
        for column in 0..console_font::GLYPH_WIDTH {
            if row_bits & (1_u8 << (console_font::GLYPH_WIDTH - 1 - column)) != 0 {
                let _ = put_pixel(
                    info,
                    x + column as u32,
                    y + row as u32,
                    ACTIVE_COLOR.load(Ordering::Relaxed),
                );
            }
        }
    }
}

fn emit(info: &ConsoleInfo, codepoint: u32) {
    let columns = info.width / CELL_WIDTH;
    let column = COLUMN.load(Ordering::Relaxed);
    if column >= columns.saturating_sub(1) {
        newline(info);
    }
    let column = COLUMN.load(Ordering::Relaxed);
    let row = ROW.load(Ordering::Relaxed);
    draw_codepoint(codepoint, column * CELL_WIDTH, row * CELL_HEIGHT, info);
    COLUMN.store(column + 1, Ordering::Relaxed);
}

fn normalized(codepoint: u32) -> u32 {
    match ucsx_tables::nfkc_single(codepoint) {
        Some(mapped) if mapped.len() == 1 => mapped[0],
        _ => codepoint,
    }
}

fn is_confusable(codepoint: u32) -> bool {
    match ucsx_tables::nfkc_single(codepoint) {
        Some(mapped) => mapped.len() == 1 && mapped[0] < 0x80 && mapped[0] != codepoint,
        None => false,
    }
}

fn put_codepoint(info: &ConsoleInfo, codepoint: u32) {
    let mapped = normalized(codepoint);
    if ucsx_tables::is_combining(mapped) {
        let column = COLUMN.load(Ordering::Relaxed);
        if column != 0 {
            let row = ROW.load(Ordering::Relaxed);
            draw_codepoint(mapped, (column - 1) * CELL_WIDTH, row * CELL_HEIGHT, info);
        }
        return;
    }
    if is_confusable(codepoint) {
        emit(info, u32::from(b'!'));
    }
    emit(info, mapped);
}

fn put_ascii(info: &ConsoleInfo, byte: u8) {
    put_codepoint(info, u32::from(byte));
}

const LINE_BREAK: u32 = u32::MAX;
const LINE_RETURN: u32 = u32::MAX - 1;

fn render_codepoints(info: &ConsoleInfo, codepoints: &[u32]) {
    let mut index = 0;
    while index < codepoints.len() {
        let codepoint = codepoints[index];
        if codepoint == LINE_BREAK {
            newline(info);
            index += 1;
            continue;
        }
        if codepoint == LINE_RETURN {
            COLUMN.store(0, Ordering::Relaxed);
            index += 1;
            continue;
        }
        if ucsx_tables::is_rtl(normalized(codepoint)) {
            let start = index;
            while index < codepoints.len()
                && codepoints[index] != LINE_BREAK
                && codepoints[index] != LINE_RETURN
                && ucsx_tables::is_rtl(normalized(codepoints[index]))
            {
                index += 1;
            }
            for codepoint in codepoints[start..index].iter().rev() {
                put_codepoint(info, *codepoint);
            }
        } else {
            put_codepoint(info, codepoint);
            index += 1;
        }
    }
}

fn ucsx_buf_clear() {
    UTF8_LEN.store(0, Ordering::Relaxed);
    UTF8_EXPECTED.store(0, Ordering::Relaxed);
}

fn ucsx_buf_push(byte: u8) {
    let len = UTF8_LEN.load(Ordering::Relaxed) as usize;
    if len < UTF8_BUF.len() {
        UTF8_BUF[len].store(u32::from(byte), Ordering::Relaxed);
        UTF8_LEN.store((len + 1) as u32, Ordering::Relaxed);
    }
}

fn ucsx_buf_snapshot(buf: &mut [u8; 16]) -> usize {
    let len = (UTF8_LEN.load(Ordering::Relaxed) as usize).min(buf.len());
    for i in 0..len {
        buf[i] = UTF8_BUF[i].load(Ordering::Relaxed) as u8;
    }
    len
}

fn expected_utf8_8_len(first: u8) -> usize {
    if first < 0x80 {
        1
    } else if first & 0xE0 == 0xC0 {
        2
    } else if first & 0xF0 == 0xE0 {
        3
    } else if first & 0xF8 == 0xF0 {
        4
    } else if first & 0xFC == 0xF8 {
        5
    } else if first & 0xFE == 0xFC {
        6
    } else if first == 0xFE {
        7
    } else if first == 0xFF {
        13 // upper bound for fixed form; length-storage handled by decoder
    } else {
        0
    }
}

fn draw_text(info: &ConsoleInfo, bytes: &[u8]) {
    const REPLACEMENT_CP: u32 = 0xfffd;
    let mut line = [0_u32; 160];
    let mut length = 0;
    let mut scratch = [0u8; 16];
    for byte in bytes.iter().copied() {
        if byte == b'\n' || byte == b'\r' {
            ucsx_buf_clear();
            if length < line.len() {
                line[length] = if byte == b'\n' { LINE_BREAK } else { LINE_RETURN };
                length += 1;
            }
            continue;
        }

        let pending = UTF8_LEN.load(Ordering::Relaxed) as usize;
        if pending == 0 {
            if byte < 0x80 {
                if length < line.len() {
                    line[length] = u32::from(byte);
                    length += 1;
                }
                continue;
            }
            // Start of a UTF-∞-8 sequence.
            let expected = expected_utf8_8_len(byte);
            if expected == 0 || (byte & 0xC0) == 0x80 {
                if length < line.len() {
                    line[length] = REPLACEMENT_CP;
                    length += 1;
                }
                continue;
            }
            ucsx_buf_clear();
            ucsx_buf_push(byte);
            UTF8_EXPECTED.store(expected as u32, Ordering::Relaxed);
            if expected == 1 {
                ucsx_buf_clear();
            }
            continue;
        }

        // Continuation / payload byte.
        let first = UTF8_BUF[0].load(Ordering::Relaxed) as u8;
        let is_length_storage = first == 0xFF
            && (UTF8_BUF.get(1).map(|b| b.load(Ordering::Relaxed) as u8) == Some(0xB4)
                || (byte & 0xF0) == 0xA0
                || (pending >= 1 && (UTF8_BUF[1].load(Ordering::Relaxed) as u8 & 0xF0) == 0xA0));
        // For fixed forms, a non-trail in a trailing position is invalid.
        if !is_length_storage && (byte & 0xC0) != 0x80 {
            ucsx_buf_clear();
            if length < line.len() {
                line[length] = REPLACEMENT_CP;
                length += 1;
            }
            // reprocess this byte as a new start
            if byte < 0x80 {
                if length < line.len() {
                    line[length] = u32::from(byte);
                    length += 1;
                }
            } else {
                let expected = expected_utf8_8_len(byte);
                if expected > 1 {
                    ucsx_buf_push(byte);
                    UTF8_EXPECTED.store(expected as u32, Ordering::Relaxed);
                } else {
                    if length < line.len() {
                        line[length] = REPLACEMENT_CP;
                        length += 1;
                    }
                }
            }
            continue;
        }

        ucsx_buf_push(byte);
        let len = ucsx_buf_snapshot(&mut scratch);
        match ucsx::decode(&scratch[..len]) {
            Ok((value, consumed)) => {
                let _ = consumed;
                // UCS-X native: carry the code value through. Glyph lookup will
                // render a fallback for values without a font mapping (including
                // extended UCS-X values beyond the Unicode range).
                let cp = u32::try_from(value).unwrap_or(REPLACEMENT_CP);
                if length < line.len() {
                    line[length] = cp;
                    length += 1;
                }
                ucsx_buf_clear();
            }
            Err(ucsx::DecodeError::Incomplete) => {
                // keep buffering; guard against runaway
                if len >= scratch.len() {
                    ucsx_buf_clear();
                    if length < line.len() {
                        line[length] = REPLACEMENT_CP;
                        length += 1;
                    }
                }
            }
            Err(_) => {
                ucsx_buf_clear();
                if length < line.len() {
                    line[length] = REPLACEMENT_CP;
                    length += 1;
                }
            }
        }
    }
    render_codepoints(info, &line[..length]);
}

fn line_len_index(v: usize) -> usize { v }

fn put_decimal(info: &ConsoleInfo, mut value: u64) {
    let mut digits = [0_u8; 20];
    let mut length = 0;
    loop {
        digits[length] = b'0' + (value % 10) as u8;
        length += 1;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    while length != 0 {
        length -= 1;
        put_ascii(info, digits[length]);
    }
}

fn write_boot_time(info: &ConsoleInfo) {
    let elapsed = crate::arch::current::timer::timestamp_counter()
        .saturating_sub(crate::BOOT_TSC.load(Ordering::Relaxed));
    let frequency = crate::arch::current::timer::monotonic_frequency().unwrap_or(1_000_000_000);
    let frequency = frequency.max(1);
    let seconds = elapsed / frequency;
    let fraction = (elapsed % frequency).saturating_mul(10_000_000) / frequency;
    put_ascii(info, b'[');
    put_decimal(info, seconds);
    put_ascii(info, b'.');
    let mut divisor = 1_000_000_u64;
    for _ in 0..7 {
        put_ascii(
            info,
            b'0' + u8::try_from((fraction / divisor) % 10).unwrap_or(0),
        );
        divisor /= 10;
    }
    draw_text(info, b"] ");
}

fn line_prefix(info: &ConsoleInfo, tag: &[u8], severity: usize) {
    let color = if tag == b"[FAILED]" {
        RED
    } else if tag == b"[STARTED]" || tag == b"[FINISHED]" {
        GREEN
    } else if tag == b"[STARTUP]" {
        GREY
    } else {
        TEXT_COLOR
    };
    ACTIVE_COLOR.store(color, Ordering::Relaxed);
    write_boot_time(info);
    draw_text(info, tag);
    if severity != 0 {
        ACTIVE_COLOR.store(RED, Ordering::Relaxed);
        for _ in 0..severity {
            put_ascii(info, b'!');
        }
        ACTIVE_COLOR.store(color, Ordering::Relaxed);
    }
    draw_text(info, b" ");
}

fn classify(bytes: &[u8]) -> (&'static [u8], usize) {
    let mut lowered = [0_u8; 64];
    let limit = lowered.len().min(bytes.len());
    for (index, byte) in bytes[..limit].iter().copied().enumerate() {
        lowered[index] = byte.to_ascii_lowercase();
    }
    let text = &lowered[..limit];
    let contains = |needle: &[u8]| text.windows(needle.len()).any(|window| window == needle);
    if contains(b"panic") || contains(b"kernel_fail") {
        (b"[FAILED]", 6)
    } else if contains(b"fail") || contains(b"invalid") || contains(b"corrupt") {
        (b"[FAILED]", 3)
    } else if contains(b"reject") || contains(b"denied") || contains(b"unsupported") {
        (b"[FAILED]", 2)
    } else if contains(b"launch") || contains(b"start") || contains(b"begin") {
        (b"[STARTED]", 0)
    } else if contains(b"ready")
        || contains(b"validat")
        || contains(b"initial")
        || contains(b"complete")
        || contains(b"active")
        || contains(b"flush")
    {
        (b"[FINISHED]", 0)
    } else {
        (b"[INFO]", 0)
    }
}

pub(crate) fn write(bytes: &[u8]) {
    if FROZEN.load(Ordering::Acquire) && !PANIC_MODE.load(Ordering::Acquire) {
        return;
    }
    let Some(info) = dimensions() else {
        return;
    };
    let mut payload = bytes;
    while let Some(&byte) = payload.first() {
        if byte == b'\r' {
            COLUMN.store(0, Ordering::Relaxed);
            payload = &payload[1..];
        } else if byte == b'\n' {
            newline(&info);
            payload = &payload[1..];
        } else {
            break;
        }
    }
    if payload.is_empty() {
        return;
    }
    if COLUMN.load(Ordering::Relaxed) == 0 {
        let (tag, severity) = classify(payload);
        line_prefix(&info, tag, severity);
        ACTIVE_COLOR.store(TEXT_COLOR, Ordering::Relaxed);
    }
    draw_text(&info, payload);
}

pub(crate) fn boot_job(name: &[u8], step: u32, total: u32, status: &[u8]) {
    let Some(info) = dimensions() else {
        return;
    };
    line_prefix(&info, b"[startup]", 0);
    ACTIVE_COLOR.store(TEXT_COLOR, Ordering::Relaxed);
    let spinner = b"|/-\\"[(SPIN.load(Ordering::Relaxed) % 4) as usize];
    SPIN.store(
        SPIN.load(Ordering::Relaxed).wrapping_add(1),
        Ordering::Relaxed,
    );
    draw_text(&info, b"[");
    put_ascii(&info, spinner);
    draw_text(&info, b"] [job] ");
    draw_text(&info, name);
    draw_text(&info, b" [step ");
    put_decimal(&info, u64::from(step));
    draw_text(&info, b"/");
    put_decimal(&info, u64::from(total));
    draw_text(&info, b"] [");
    draw_text(&info, status);
    draw_text(&info, b"]\n");
}

pub(crate) fn verify_contract() -> bool {
    let Some(info) = dimensions() else {
        return true;
    };
    info.base != 0
        && info.size != 0
        && info.width >= CELL_WIDTH * MIN_COLUMNS
        && info.height >= CELL_HEIGHT * MIN_ROWS
        && info.stride >= info.width
}
