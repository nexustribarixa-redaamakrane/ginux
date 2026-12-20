//! UCS-X (Extended Unicode) native text encoding for Ginux.
//!
//! This module implements the UTF-8-8 (UTF-∞-8) byte encoding as the kernel's
//! native text codec. UTF-8-8 is byte-compatible with UTF-8 for all Unicode
//! scalar values (U+0000..U+10FFFF, excluding surrogates) and extends the same
//! grammar to the UCS-8 space.
//!
//! The kernel represents code values as `UcsxChar` (u64). Values that fit in
//! UCS-E are decoded/encoded fully; the length-storage form is accepted when
//! the encoded value fits in 64 bits (values above that are reported as
//! `LimitExceeded`).

/// A UCS-X code value (native Ginux text scalar).
pub type UcsxChar = u64;

/// Maximum Unicode scalar value.
pub const UNICODE_MAX: UcsxChar = 0x10FFFF;
/// Unicode replacement character.
pub const REPLACEMENT: UcsxChar = 0xFFFD;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    Invalid,
    Incomplete,
    LimitExceeded,
}

/// Returns the number of UTF-8-8 bytes needed for `value`, or 0 if the value
/// cannot be encoded in the supported u64 range.
pub fn encoded_len(value: UcsxChar) -> usize {
    let bits = if value == 0 {
        1usize
    } else {
        64 - value.leading_zeros() as usize
    };
    // 1-6 byte UTF-8 / original UCS-X grammar.
    if value <= 0x7F {
        return 1;
    }
    if value <= 0x7FF {
        return 2;
    }
    if value <= 0xFFFF {
        return 3;
    }
    if value <= 0x1F_FFFF {
        return 4;
    }
    if value <= 0x3FF_FFFF {
        return 5;
    }
    if value <= 0x7FFF_FFFF {
        return 6;
    }
    // 7-byte fixed form (FE) covers up to 36 bits.
    if bits <= 36 {
        return 7;
    }
    // 13-byte fixed form (FF) covers up to 71 bits (u64 fits).
    if bits <= 71 {
        return 13;
    }
    // Larger than u64 is not representable in this kernel type.
    0
}

/// Encodes `value` as UTF-8-8 into `out`, returning the number of bytes
/// written. Returns 0 if `out` is too small or the value is unsupported.
pub fn encode(value: UcsxChar, out: &mut [u8]) -> usize {
    let need = encoded_len(value);
    if need == 0 || out.len() < need {
        return 0;
    }
    match need {
        1 => {
            out[0] = value as u8;
        }
        2 => {
            out[0] = 0xC0 | ((value >> 6) as u8 & 0x1F);
            out[1] = 0x80 | (value as u8 & 0x3F);
        }
        3 => {
            out[0] = 0xE0 | ((value >> 12) as u8 & 0x0F);
            out[1] = 0x80 | ((value >> 6) as u8 & 0x3F);
            out[2] = 0x80 | (value as u8 & 0x3F);
        }
        4 => {
            out[0] = 0xF0 | ((value >> 18) as u8 & 0x07);
            out[1] = 0x80 | ((value >> 12) as u8 & 0x3F);
            out[2] = 0x80 | ((value >> 6) as u8 & 0x3F);
            out[3] = 0x80 | (value as u8 & 0x3F);
        }
        5 => {
            out[0] = 0xF8 | ((value >> 24) as u8 & 0x03);
            out[1] = 0x80 | ((value >> 18) as u8 & 0x3F);
            out[2] = 0x80 | ((value >> 12) as u8 & 0x3F);
            out[3] = 0x80 | ((value >> 6) as u8 & 0x3F);
            out[4] = 0x80 | (value as u8 & 0x3F);
        }
        6 => {
            out[0] = 0xFC | ((value >> 30) as u8 & 0x01);
            out[1] = 0x80 | ((value >> 24) as u8 & 0x3F);
            out[2] = 0x80 | ((value >> 18) as u8 & 0x3F);
            out[3] = 0x80 | ((value >> 12) as u8 & 0x3F);
            out[4] = 0x80 | ((value >> 6) as u8 & 0x3F);
            out[5] = 0x80 | (value as u8 & 0x3F);
        }
        7 => {
            out[0] = 0xFE;
            for i in 0..6 {
                let shift = 6 * (5 - i);
                out[1 + i] = 0x80 | (((value >> shift) as u8) & 0x3F);
            }
        }
        13 => {
            out[0] = 0xFF;
            // Top 5 bits (bits 70..66) are always 0 for u64 values.
            out[1] = 0x80;
            for j in 0..11 {
                let shift = 6 * (10 - j);
                let bits = if shift >= 64 { 0 } else { ((value >> shift) as u8) & 0x3F };
                out[2 + j] = 0x80 | bits;
            }
        }
        _ => return 0,
    }
    need
}

fn is_trail(b: u8) -> bool {
    (b & 0xC0) == 0x80
}

fn is_unicode_surrogate(value: UcsxChar) -> bool {
    (0xD800..=0xDFFF).contains(&value)
}

/// Decodes one UTF-8-8 code value from `bytes`.
///
/// Returns `(value, consumed_bytes)` on success. Accepts UTF-8-8 1-6 byte,
/// 7-byte (FE), 13-byte (FF fixed) and length-storage forms (when the value
/// fits in u64). Non-canonical encodings are rejected.
pub fn decode(bytes: &[u8]) -> Result<(UcsxChar, usize), DecodeError> {
    let Some(&b0) = bytes.first() else {
        return Err(DecodeError::Incomplete);
    };

    // 1-byte ASCII / UTF-8 compatible.
    if b0 <= 0x7F {
        return Ok((b0 as UcsxChar, 1));
    }

    // 2-6 byte original forms.
    let (n, first_mask) = if b0 & 0xE0 == 0xC0 {
        (2usize, 0x1Fu64)
    } else if b0 & 0xF0 == 0xE0 {
        (3, 0x0F)
    } else if b0 & 0xF8 == 0xF0 {
        (4, 0x07)
    } else if b0 & 0xFC == 0xF8 {
        (5, 0x03)
    } else if b0 & 0xFE == 0xFC {
        (6, 0x01)
    } else if b0 == 0xFE {
        return decode_fixed_fe(bytes);
    } else if b0 == 0xFF {
        return decode_ff(bytes);
    } else {
        return Err(DecodeError::Invalid);
    };

    if bytes.len() < n {
        return Err(DecodeError::Incomplete);
    }
    for &b in &bytes[1..n] {
        if !is_trail(b) {
            return Err(DecodeError::Invalid);
        }
    }
    let mut value = (b0 as UcsxChar) & first_mask;
    for &b in &bytes[1..n] {
        value = (value << 6) | ((b & 0x3F) as UcsxChar);
    }

    // Canonicality: must use the shortest form for this value.
    if encoded_len(value) != n {
        return Err(DecodeError::Invalid);
    }
    // Unicode compatibility: reject surrogates.
    if is_unicode_surrogate(value) {
        return Err(DecodeError::Invalid);
    }
    Ok((value, n))
}

fn decode_fixed_fe(bytes: &[u8]) -> Result<(UcsxChar, usize), DecodeError> {
    if bytes.len() < 7 {
        return Err(DecodeError::Incomplete);
    }
    for &b in &bytes[1..7] {
        if !is_trail(b) {
            return Err(DecodeError::Invalid);
        }
    }
    let mut value: UcsxChar = 0;
    for &b in &bytes[1..7] {
        value = (value << 6) | ((b & 0x3F) as UcsxChar);
    }
    if encoded_len(value) != 7 {
        return Err(DecodeError::Invalid);
    }
    Ok((value, 7))
}

fn decode_ff(bytes: &[u8]) -> Result<(UcsxChar, usize), DecodeError> {
    if bytes.len() < 2 {
        return Err(DecodeError::Incomplete);
    }
    // Length-storage form: FF (B4)* (A0-AF)+ ...
    if bytes[1] == 0xB4 || (bytes[1] & 0xF0) == 0xA0 {
        return decode_length_storage(bytes);
    }
    // Fixed 13-byte form.
    if bytes.len() < 13 {
        return Err(DecodeError::Incomplete);
    }
    if !is_trail(bytes[1]) {
        return Err(DecodeError::Invalid);
    }
    // u64 can only hold 64 bits; top 7 bits of the 71-bit payload must be zero.
    if (bytes[1] & 0x1F) != 0 || (bytes[2] & 0x30) != 0 {
        // Could be a valid >u64 UCS-8 value; we don't support it.
        // Still need to validate trailing bytes for a clean error.
        for &b in &bytes[2..13] {
            if !is_trail(b) {
                return Err(DecodeError::Invalid);
            }
        }
        return Err(DecodeError::LimitExceeded);
    }
    let mut value: UcsxChar = ((bytes[2] & 0x0F) as UcsxChar);
    for &b in &bytes[3..13] {
        if !is_trail(b) {
            return Err(DecodeError::Invalid);
        }
        value = (value << 6) | ((b & 0x3F) as UcsxChar);
    }
    if encoded_len(value) != 13 {
        return Err(DecodeError::Invalid);
    }
    Ok((value, 13))
}

fn decode_length_storage(bytes: &[u8]) -> Result<(UcsxChar, usize), DecodeError> {
    let mut i = 1usize;
    let mut before: usize = 0;
    while i < bytes.len() && bytes[i] == 0xB4 {
        before += 1;
        i += 1;
    }
    if i >= bytes.len() {
        return Err(DecodeError::Incomplete);
    }
    let ax_count = before + 1;
    if bytes.len() - i < ax_count {
        return Err(DecodeError::Incomplete);
    }
    let mut nme: usize = 0;
    for k in 0..ax_count {
        let b = bytes[i + k];
        if (b & 0xF0) != 0xA0 {
            return Err(DecodeError::Invalid);
        }
        let d = (b & 0x0F) as usize;
        if k == 0 && before > 0 && d == 0 {
            return Err(DecodeError::Invalid);
        }
        nme = nme.checked_shl(4).and_then(|v| v.checked_add(d)).ok_or(DecodeError::LimitExceeded)?;
    }
    i += ax_count;
    let nud = nme.checked_add(18).ok_or(DecodeError::LimitExceeded)?;
    // NUD hex digits -> value bytes in this representation: (nud+2)/3 groups * 2 bytes
    let groups = (nud + 2) / 3;
    let usv_bytes = groups * 2;
    if bytes.len() - i < usv_bytes {
        return Err(DecodeError::Incomplete);
    }
    // Decode into u64 if it fits.
    let bit_len = nud.saturating_sub(1) * 4 + 4; // upper bound
    if bit_len > 64 || nud > 16 {
        // May still fit if top nibble is small; check precisely by decoding.
        // u64 can hold 16 hex digits.
        if nud > 16 {
            return Err(DecodeError::LimitExceeded);
        }
    }
    let mut value: UcsxChar = 0;
    for g in 0..groups {
        let b1 = bytes[i + g * 2];
        let b2 = bytes[i + g * 2 + 1];
        if !is_trail(b1) || !is_trail(b2) {
            return Err(DecodeError::Invalid);
        }
        let group = (((b1 & 0x3F) as u64) << 6) | ((b2 & 0x3F) as u64);
        // each group is 12 bits
        let shift = 12 * (groups - 1 - g);
        if shift >= 64 {
            if group != 0 {
                return Err(DecodeError::LimitExceeded);
            }
        } else {
            value |= group << shift;
        }
    }
    i += usv_bytes;
    // Canonicality for supported range.
    if encoded_len(value) != 0 && encoded_len(value) != i {
        // length-storage is canonical only when value doesn't fit 7/13 fixed forms
        // i.e. encoded_len would be 0 for >u64, but for u64 values fixed forms win.
        if encoded_len(value) < i {
            return Err(DecodeError::Invalid);
        }
    }
    Ok((value, i))
}

/// Returns true when `bytes` is a well-formed UTF-8-8 (UCS-X native) stream.
pub fn is_valid(bytes: &[u8]) -> bool {
    let mut i = 0usize;
    while i < bytes.len() {
        match decode(&bytes[i..]) {
            Ok((_, n)) if n > 0 => i += n,
            _ => return false,
        }
    }
    true
}
