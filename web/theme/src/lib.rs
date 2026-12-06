//! `@tweak/theme`'s engine: the theme crate's `css` for a page. A bare ABI, so no binding tool has to match a crate's
//! version: the page writes a theme file's UTF-8 into `tw_alloc`'s buffer, `tw_css` answers `[[name, value], …]` as
//! JSON behind its u32 length, and `tw_free` takes the answer back. Prefixed: a bare `free` replaces libc's natively.

use std::ptr::slice_from_raw_parts_mut;

/// A buffer of `len` bytes for the page to write into.
#[unsafe(no_mangle)]
pub extern "C" fn tw_alloc(len: usize) -> *mut u8 {
    give(vec![0; len])
}

/// Takes back `len` bytes `tw_css` gave out.
///
/// # Safety
/// `ptr` and `len` are an answer of `tw_css`, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller's contract.
    drop(unsafe { take(ptr, len) });
}

/// The CSS properties of the theme file in `tw_alloc`'s `len` bytes at `ptr`, which it frees. A file that does not read
/// is the base theme, as anywhere else.
///
/// # Safety
/// `ptr` is `tw_alloc(len)`'s, used once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tw_css(ptr: *mut u8, len: usize) -> *mut u8 {
    // SAFETY: the caller's contract.
    let file = unsafe { take(ptr, len) };
    let patch = tweak_theme::stored(&String::from_utf8_lossy(&file)).unwrap_or_else(tweak_theme::base);
    let (knobs, overrides) = tweak_theme::read(&[&patch]);
    let json = serde_json::to_vec(&tweak_theme::css(&tweak_theme::resolve(&knobs, &overrides, None))).unwrap_or_default();
    give([(json.len() as u32).to_le_bytes().as_slice(), &json].concat())
}

fn give(bytes: Vec<u8>) -> *mut u8 {
    Box::into_raw(bytes.into_boxed_slice()).cast()
}

/// # Safety
/// `ptr` and `len` are one `give`'s.
unsafe fn take(ptr: *mut u8, len: usize) -> Box<[u8]> {
    // SAFETY: `give` leaked a boxed slice of exactly `len` bytes there.
    unsafe { Box::from_raw(slice_from_raw_parts_mut(ptr, len)) }
}
