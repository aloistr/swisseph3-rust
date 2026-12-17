// Helpers shared by the wrappers: C buffers, error conversion.
use crate::{Error, Result};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

/// Size of the C error/name buffers: AS_MAXCH (sweodef.h) = 256.
pub(crate) const AS_MAXCH: usize = 256;
/// Size of a star name buffer: twice SE_MAX_STNAME (comment in swephexp.h).
pub(crate) const STAR_LEN: usize = 2 * 256 + 1;
/// Every output array handed to C has this many doubles, more than the
/// largest size the manual asks for (50), as a guard against overruns.
pub(crate) const PAD: usize = 100;

pub(crate) type Serr = [c_char; AS_MAXCH];
pub(crate) type Buf = [f64; PAD];

pub(crate) fn serr() -> Serr {
    [0 as c_char; AS_MAXCH]
}

pub(crate) fn buf() -> Buf {
    [0.0; PAD]
}

// text of a C char buffer; None if empty
pub(crate) fn buf_text(b: &[c_char]) -> Option<String> {
    let s = unsafe { CStr::from_ptr(b.as_ptr()) }.to_string_lossy().into_owned();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

// text of a C string pointer; None if NULL or empty
pub(crate) fn ptr_text(p: *const c_char) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

pub(crate) fn error(code: i32, message: &str) -> Error {
    Error {
        code,
        message: message.to_string(),
    }
}

// C return code < 0 -> Err with the text of serr; else Ok(warning text)
pub(crate) fn check(ret: i32, serr: &Serr) -> Result<Option<String>> {
    if ret < 0 {
        return Err(Error {
            code: ret,
            message: buf_text(serr).unwrap_or_default(),
        });
    }
    Ok(buf_text(serr))
}

// Rust string to C string; a NUL inside is an error
pub(crate) fn c_string(s: &str, what: &str) -> Result<CString> {
    CString::new(s).map_err(|_| error(-1, &format!("{what} contains a NUL byte")))
}

// writable C buffer with a star or object name (the library may write
// the full star name back into it)
pub(crate) fn star_buf(name: &str) -> Result<[c_char; STAR_LEN]> {
    if name.len() >= STAR_LEN / 2 {
        return Err(error(-1, "star or object name too long"));
    }
    let mut b = [0 as c_char; STAR_LEN];
    for (i, c) in name.bytes().enumerate() {
        if c == 0 {
            return Err(error(-1, "star or object name contains a NUL byte"));
        }
        b[i] = c as c_char;
    }
    Ok(b)
}

// optional star name: None -> NULL pointer (a body number is used)
pub(crate) fn opt_star_buf(name: Option<&str>) -> Result<Option<[c_char; STAR_LEN]>> {
    match name {
        Some(n) => Ok(Some(star_buf(n)?)),
        None => Ok(None),
    }
}

pub(crate) fn opt_ptr(b: &mut Option<[c_char; STAR_LEN]>) -> *mut c_char {
    match b {
        Some(a) => a.as_mut_ptr(),
        None => std::ptr::null_mut(),
    }
}

// input array copied into a padded buffer (C never reads past it)
pub(crate) fn pad<const N: usize>(a: &[f64; N]) -> Buf {
    let mut b = buf();
    b[..N].copy_from_slice(a);
    b
}

// first N values of a padded buffer
pub(crate) fn head<const N: usize>(b: &Buf) -> [f64; N] {
    let mut a = [0.0; N];
    a.copy_from_slice(&b[..N]);
    a
}
