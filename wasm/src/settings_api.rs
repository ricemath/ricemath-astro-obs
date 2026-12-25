//! Settings exports of the module: handles to `Settings` records, config text and the `_with` calls.
//!
//! The host writes text into the text buffer (`rm_astroobs_wasm_text`), then calls an export with
//! the byte lengths. Nothing is read from a file. A status is 0, 100 (bad handle or bad text) or
//! 200 + the config error kind number; `rm_astroobs_wasm_settings_error(i)` gives kind, line,
//! start and end of the last config error.
use core::cell::RefCell;
use core::fmt::Write;

use ricemath_astro_obs::Error;
use ricemath_astro_obs::config::{ConfigError, ConfigErrorKind};
use ricemath_astro_obs::settings::Settings;
use ricemath_astro_obs::{dust, extinction, fluxdensity, seeing, spectrum};
use ricemath_astro_obs_capi::fault_of;

use crate::{Fault, address};

/// The status of a bad handle or bad text.
const BAD: i32 = 100;

struct Store {
    slots: Vec<Option<Settings>>,
    text: Vec<u8>,
    out: String,
    value: f64,
    last: [u32; 4],
}

std::thread_local! {
    static STORE: RefCell<Store> = const {
        RefCell::new(Store { slots: Vec::new(), text: Vec::new(), out: String::new(), value: 0.0, last: [0; 4] })
    };
}

const KINDS: [ConfigErrorKind; 10] = [
    ConfigErrorKind::UnknownKey,
    ConfigErrorKind::UnknownSet,
    ConfigErrorKind::BadNumber,
    ConfigErrorKind::OutOfRange,
    ConfigErrorKind::NegativeStdDev,
    ConfigErrorKind::BadSyntax,
    ConfigErrorKind::TooDeep,
    ConfigErrorKind::DuplicateKey,
    ConfigErrorKind::DuplicateSection,
    ConfigErrorKind::NotSupported,
];

fn kind_number(k: ConfigErrorKind) -> u32 {
    KINDS
        .iter()
        .position(|&x| x == k)
        .and_then(|i| u32::try_from(i).ok())
        .unwrap_or(0)
}

fn fail(st: &mut Store, e: ConfigError) -> i32 {
    let k = kind_number(e.kind);
    st.last = [k, e.line, e.start, e.end];
    200 + i32::try_from(k).unwrap_or(0)
}

fn slot(st: &mut Store, h: u32) -> Option<&mut Settings> {
    let i = usize::try_from(h).ok()?.checked_sub(1)?;
    st.slots.get_mut(i)?.as_mut()
}

fn split(st: &Store, first: u32) -> Option<(&str, &str)> {
    let n = usize::try_from(first).ok()?;
    let (a, b) = st.text.split_at_checked(n)?;
    Some((core::str::from_utf8(a).ok()?, core::str::from_utf8(b).ok()?))
}

fn with_store<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    STORE.with(|c| f(&mut c.borrow_mut()))
}

/// Makes a new record with the defaults and returns its handle (1 and up); 0 if it cannot.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_new() -> u32 {
    with_store(|st| {
        st.slots.push(Some(Settings::DEFAULT));
        u32::try_from(st.slots.len()).unwrap_or(0)
    })
}

/// Frees a record. A freed handle is never reused.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_free(h: u32) {
    with_store(|st| {
        if let Some(i) = usize::try_from(h).ok().and_then(|n| n.checked_sub(1)) {
            if let Some(s) = st.slots.get_mut(i) {
                *s = None;
            }
        }
    });
}

/// Sets the length of the text buffer and returns its address; the host writes the bytes there.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_text(len: u32) -> u32 {
    with_store(|st| {
        st.text.clear();
        st.text.resize(usize::try_from(len).unwrap_or(0), 0);
        address(st.text.as_ptr())
    })
}

/// The number that the last `get` or `apply` call produced.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_value() -> f64 {
    with_store(|st| st.value)
}

/// Part `i` of the last config error: 0 kind number, 1 line, 2 start byte, 3 end byte.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_error(i: u32) -> u32 {
    with_store(|st| {
        usize::try_from(i)
            .ok()
            .and_then(|n| st.last.get(n).copied())
            .unwrap_or(0)
    })
}

/// Writes the text of the error kind `k` into the output text; returns 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_kind_text(k: u32) -> u32 {
    with_store(|st| {
        st.out.clear();
        let kind = usize::try_from(k).ok().and_then(|n| KINDS.get(n)).copied();
        st.out
            .push_str(kind.map_or("unknown", ConfigErrorKind::text));
        0
    })
}

/// Address of the output text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_out_ptr() -> u32 {
    with_store(|st| address(st.out.as_ptr()))
}

/// Length in bytes of the output text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_out_len() -> u32 {
    with_store(|st| u32::try_from(st.out.len()).unwrap_or(0))
}

/// `get`: the key is the text buffer; the number is `rm_astroobs_wasm_settings_value`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_get(h: u32) -> i32 {
    with_store(|st| {
        let Ok(key) = core::str::from_utf8(&st.text).map(str::to_owned) else {
            return BAD;
        };
        let Some(s) = slot(st, h) else { return BAD };
        match s.get(&key) {
            Ok(v) => {
                st.value = v;
                0
            }
            Err(e) => fail(st, e),
        }
    })
}

/// `set`: the key is the text buffer.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_set(h: u32, value: f64) -> i32 {
    with_store(|st| {
        let Ok(key) = core::str::from_utf8(&st.text).map(str::to_owned) else {
            return BAD;
        };
        let Some(s) = slot(st, h) else { return BAD };
        match s.set(&key, value) {
            Ok(()) => 0,
            Err(e) => fail(st, e),
        }
    })
}

/// `set_named`: the text buffer is the key (`key_len` bytes) then the name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_set_named(h: u32, key_len: u32) -> i32 {
    with_store(|st| {
        let Some((k, n)) = split(st, key_len).map(|(k, n)| (k.to_owned(), n.to_owned())) else {
            return BAD;
        };
        let Some(s) = slot(st, h) else { return BAD };
        match s.set_named(&k, &n) {
            Ok(()) => 0,
            Err(e) => fail(st, e),
        }
    })
}

/// `get_named`: the key is the text buffer; the name is the output text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_get_named(h: u32) -> i32 {
    with_store(|st| {
        let Ok(key) = core::str::from_utf8(&st.text).map(str::to_owned) else {
            return BAD;
        };
        let Some(s) = slot(st, h) else { return BAD };
        match s.get_named(&key) {
            Ok(n) => {
                st.out.clear();
                st.out.push_str(n);
                0
            }
            Err(e) => fail(st, e),
        }
    })
}

/// Applies the `.yml` text (`mode` 0) or the `.env` text (`mode` 1) in the text buffer. The
/// count of the keys that were set is `rm_astroobs_wasm_settings_value`. An error changes nothing.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_apply(h: u32, mode: u32) -> i32 {
    with_store(|st| {
        let Ok(text) = core::str::from_utf8(&st.text).map(str::to_owned) else {
            return BAD;
        };
        let Some(s) = slot(st, h) else { return BAD };
        let r = if mode == 0 {
            s.apply_yaml(&text)
        } else {
            s.apply_env_text(&text)
        };
        match r {
            Ok(n) => {
                st.value = f64::from(u32::try_from(n).unwrap_or(u32::MAX));
                0
            }
            Err(e) => fail(st, e),
        }
    })
}

/// Writes the `.yml` text of the record into the output text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_yaml(h: u32) -> i32 {
    with_store(|st| {
        let Some(s) = slot(st, h).copied() else {
            return BAD;
        };
        st.out.clear();
        match write!(st.out, "{}", s.yaml()) {
            Ok(()) => 0,
            Err(_) => BAD,
        }
    })
}

/// The fingerprint of the record; 0 for a bad handle.
#[unsafe(no_mangle)]
pub extern "C" fn rm_astroobs_wasm_settings_fingerprint(h: u32) -> u64 {
    with_store(|st| slot(st, h).map_or(0, |s| s.fingerprint()))
}

type Pick<'a> = &'a dyn Fn(&[f64]) -> Option<Result<f64, Error>>;

/// Calls the `_with` form of a function (the same number as the plain function). The argument
/// list holds the arguments of the plain function without the ones that the record gives.
pub(crate) fn call_with(
    h: u32,
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let s =
        with_store(|st| slot(st, h).copied()).ok_or(Fault::BadCall("unknown settings handle"))?;
    if function >= 61 {
        call_with_spectral(&s, function, args, out)
    } else {
        call_with_plain(&s, function, args, out)
    }
}

fn push(out: &mut Vec<f64>, args: &[f64], names: &[&str], f: Pick<'_>) -> Result<(), Fault> {
    let r = f(args).ok_or(Fault::BadCall("wrong argument count"))?;
    out.push(r.map_err(|e| Fault::Core(fault_of(&e, names)))?);
    Ok(())
}

fn call_with_plain(
    s: &Settings,
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let mut one = |names: &[&str], f: Pick<'_>| push(out, args, names, f);
    match function {
        23 => one(&["flux_density", "out"], &|a| {
            Some(fluxdensity::ab_magnitude_with(s, *a.first()?))
        }),
        24 => one(&["magnitude", "out"], &|a| {
            Some(fluxdensity::flux_density_from_ab_with(s, *a.first()?))
        }),
        25 => one(&["flux_density", "out"], &|a| {
            Some(fluxdensity::st_magnitude_with(s, *a.first()?))
        }),
        26 => one(&["magnitude", "out"], &|a| {
            Some(fluxdensity::flux_density_from_st_with(s, *a.first()?))
        }),
        41 => one(
            &[
                "tau_ref",
                "wavelength",
                "wavelength_ref",
                "pressure",
                "pressure_ref",
                "out",
            ],
            &|a| match a {
                [t, w, wr, p, pr] => Some(extinction::rayleigh_optical_depth_with(
                    &s, *t, *w, *wr, *p, *pr,
                )),
                _ => None,
            },
        ),
        53 => one(&["aperture", "out"], &|a| {
            Some(seeing::dawes_limit_with(s, *a.first()?))
        }),
        54 => one(&["wavelength", "r0", "out"], &|a| match a {
            [w, r] => Some(seeing::seeing_fwhm_fried_with(s, *w, *r)),
            _ => None,
        }),
        55 => one(
            &["fwhm_ref", "wavelength", "reference_wavelength", "out"],
            &|a| match a {
                [f, w, r] => Some(seeing::seeing_fwhm_power_with(s, *f, *w, *r)),
                _ => None,
            },
        ),
        _ => Err(Fault::BadCall("no _with form for this function number")),
    }
}

fn call_with_spectral(
    s: &Settings,
    function: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let mut one = |names: &[&str], f: Pick<'_>| push(out, args, names, f);
    match function {
        61 => one(&["wavelength_um", "out"], &|a| {
            Some(dust::dust_extinction_ratio_with(s, *a.first()?))
        }),
        62 => one(&["wavelength_um", "out"], &|a| {
            Some(dust::dust_extinction_coefficient_with(s, *a.first()?))
        }),
        63 => one(&["wavelength_um", "colour_excess", "out"], &|a| match a {
            [w, e] => Some(dust::dust_extinction_magnitude_with(s, *w, *e)),
            _ => None,
        }),
        66 => one(&["nebular_colour_excess", "out"], &|a| {
            Some(dust::stellar_colour_excess_with(s, *a.first()?))
        }),
        67 => one(&["vacuum_wavelength", "out"], &|a| {
            Some(spectrum::air_refractivity_with(s, *a.first()?))
        }),
        68 => one(&["vacuum_wavelength", "out"], &|a| {
            Some(spectrum::air_wavelength_from_vacuum_with(s, *a.first()?))
        }),
        69 => one(&["air_wavelength", "out"], &|a| {
            Some(spectrum::vacuum_wavelength_from_air_with(s, *a.first()?))
        }),
        70 => one(&["redshift", "out"], &|a| {
            Some(spectrum::velocity_from_redshift_with(s, *a.first()?))
        }),
        71 => one(&["velocity_km_s", "out"], &|a| {
            Some(spectrum::redshift_from_velocity_with(s, *a.first()?))
        }),
        72 => one(&["wavelength", "rest_wavelength", "out"], &|a| match a {
            [w, r] => Some(spectrum::velocity_from_wavelength_with(s, *w, *r)),
            _ => None,
        }),
        _ => Err(Fault::BadCall("no _with form for this function number")),
    }
}
