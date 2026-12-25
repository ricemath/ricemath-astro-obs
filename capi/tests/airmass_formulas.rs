//! The six interpolative air mass formulas through the C ABI: reference table and one invalid input.
use c::RmAstroobsErrorDetail;
use ricemath_astro_obs_capi as c;

const TABLE: &str = include_str!("../../tests/data/airmass_formulas.tsv");

type F64 = unsafe extern "C" fn(f64, *mut f64, *mut RmAstroobsErrorDetail) -> i32;
type F32 = unsafe extern "C" fn(f32, *mut f32, *mut RmAstroobsErrorDetail) -> i32;

fn pick(name: &str) -> Option<(F64, F32)> {
    Some(match name {
        "airmass_young_irvine" => (
            c::rm_astroobs_airmass_young_irvine,
            c::rm_astroobs_airmass_young_irvine_f32,
        ),
        "airmass_hardie" => (
            c::rm_astroobs_airmass_hardie,
            c::rm_astroobs_airmass_hardie_f32,
        ),
        "airmass_rozenberg" => (
            c::rm_astroobs_airmass_rozenberg,
            c::rm_astroobs_airmass_rozenberg_f32,
        ),
        "airmass_kasten_young" => (
            c::rm_astroobs_airmass_kasten_young,
            c::rm_astroobs_airmass_kasten_young_f32,
        ),
        "airmass_young" => (
            c::rm_astroobs_airmass_young,
            c::rm_astroobs_airmass_young_f32,
        ),
        "airmass_pickering" => (
            c::rm_astroobs_airmass_pickering,
            c::rm_astroobs_airmass_pickering_f32,
        ),
        _ => return None,
    })
}

#[test]
fn c_matches_reference_table() {
    let mut rows = 0;
    for line in TABLE.lines().filter(|l| !l.starts_with('#')) {
        let mut p = line.split('\t');
        let name = p.next().expect("name");
        let pair = pick(name);
        assert!(pair.is_some(), "unknown function {name}");
        let Some((f, f32f)) = pair else { continue };
        let zd_text = p.next().expect("zenith");
        let zd: f64 = zd_text.parse().expect("number");
        let single_deg: f32 = zd_text.parse().expect("number");
        let want: f64 = p.next().expect("value").parse().expect("number");
        let z = zd.to_radians();
        let single_rad = single_deg.to_radians();
        let mut out = 0.0f64;
        // SAFETY: out is valid; null detail is allowed.
        let code = unsafe { f(z, &raw mut out, core::ptr::null_mut()) };
        assert_eq!(code, 0, "{line}");
        assert!(
            (out - want).abs() <= 1e-12 * want.abs().max(1.0),
            "{line}: {out}"
        );
        let mut o32 = 0.0f32;
        // SAFETY: as above.
        let code = unsafe { f32f(single_rad, &raw mut o32, core::ptr::null_mut()) };
        assert_eq!(code, 0, "{line}");
        assert!(
            (f64::from(o32) - want).abs() <= 1e-4 * want.abs().max(1.0),
            "{line}: {o32}"
        );
        rows += 1;
    }
    assert_eq!(rows, 111);
}

#[test]
fn c_invalid_input_gives_status_and_detail() {
    let mut out = 7.0f64;
    let mut d = core::mem::MaybeUninit::<RmAstroobsErrorDetail>::zeroed();
    // SAFETY: out and detail are valid for one write; the struct is plain data.
    let code = unsafe { c::rm_astroobs_airmass_hardie(f64::NAN, &raw mut out, d.as_mut_ptr()) };
    assert_ne!(code, 0);
    assert_eq!(out, 7.0);
    // SAFETY: zeroed plain data written by the call.
    let d = unsafe { d.assume_init() };
    assert_eq!(d.code, code);
    let field: Vec<u8> = d.field[..6].iter().flat_map(|c| c.to_ne_bytes()).collect();
    assert_eq!(field, b"zenith");
}
