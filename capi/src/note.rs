//! Note codes of the optional uncertainty C ABI (header `ricemath_astro_obs_uncertain.h`).
//!
//! A note is 0 (no report) or `kind + 256 * (input position + 1)` with kind 1 (`near_limit`) or
//! kind 2 (`unavailable`). This file is not read by `tools/gen_capi.py`: the plain header stays
//! unchanged and the optional header declares this export by hand.

use core::ffi::c_char;

/// Note kind: the value of an input is close to the edge of its range.
pub const RM_ASTRO_OBS_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: no standard deviation is available for the output.
pub const RM_ASTRO_OBS_NOTE_UNAVAILABLE: i32 = 2;

/// Static text of the kind of a note: no report, `near_limit`, `unavailable` or `unknown`.
///
/// The text never changes and must not be freed. The position of the affected input is
/// `(note >> 8) - 1` when `note >> 8` is not zero.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astro_obs_note_text(note: i32) -> *const c_char {
    if note < 0 {
        return c"unknown".as_ptr();
    }
    match note & 255 {
        0 if note == 0 => c"no report",
        RM_ASTRO_OBS_NOTE_NEAR_LIMIT => c"near_limit",
        RM_ASTRO_OBS_NOTE_UNAVAILABLE => c"unavailable",
        _ => c"unknown",
    }
    .as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    fn text(note: i32) -> &'static str {
        // SAFETY: the function returns a static NUL-terminated string.
        unsafe { CStr::from_ptr(rm_astro_obs_note_text(note)) }
            .to_str()
            .unwrap()
    }

    #[test]
    fn kinds_and_positions() {
        assert_eq!(text(0), "no report");
        assert_eq!(text(1 + 256), "near_limit");
        assert_eq!(text(2 + 256 * 3), "unavailable");
        assert_eq!(text(256), "unknown");
        assert_eq!(text(-1), "unknown");
        assert_eq!(text(7), "unknown");
    }
}
