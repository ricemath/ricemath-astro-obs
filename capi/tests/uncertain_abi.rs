//! Checks the optional uncertainty C header: layouts, shared guards, note text, packaging and
//! the plain header. Each scenario is named in its test: Given / When / Then in the comments.

#[cfg(test)]
mod tool_present;

#[cfg(test)]
mod tests {
    use std::ffi::CStr;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    use ricemath_astro_obs_capi::note::rm_astro_obs_note_text;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = root().join("target").join("uncertain-abi").join(name);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Compiles `source` with `compiler` and `flags` and runs it; `None` when no compiler exists.
    fn build_and_run(
        compiler: &str,
        flags: &[&str],
        dir: &PathBuf,
        source: &str,
        ext: &str,
    ) -> Option<()> {
        let src = dir.join(format!("t.{ext}"));
        fs::write(&src, source).unwrap();
        let exe = dir.join(format!("t_{ext}.out"));
        let include = root().join("capi/include");
        let Ok(out) = Command::new(compiler)
            .args(flags)
            .args(["-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(&include)
            .arg("-I")
            .arg(dir)
            .arg(&src)
            .arg("-o")
            .arg(&exe)
            .output()
        else {
            return None;
        };
        assert!(
            out.status.success(),
            "{compiler}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let run = Command::new(&exe).output().unwrap();
        assert!(run.status.success(), "{compiler} program failed");
        Some(())
    }

    const LAYOUT_C: &str = r#"
    #include <stddef.h>
    #include "ricemath_astro_obs_uncertain.h"
    #define CHECK(c) do { if (!(c)) return 1; } while (0)
    int main(void) {
        CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, value) == 0 && offsetof(rm_measured, std_dev) == 8);
        CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
        CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
        CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
        {
            rm_measured_out o; int32_t *n = &o.note; double *v = &o.value; float f = 0;
            rm_measured_out_f32 g; float *gv = &g.value; int32_t *gn = &g.note;
            (void)n; (void)v; (void)gv; (void)gn; (void)f;
        }
        return 0;
    }
    "#;

    /// A second library header with the same guarded types, and a program that shares a value.
    const OTHER_H: &str = r#"
    #ifndef OTHER_LIB_H
    #define OTHER_LIB_H
    #include <stdint.h>
    #ifdef __cplusplus
    extern "C" {
    #endif
    #ifndef RM_MEASURED_DEFINED
    #define RM_MEASURED_DEFINED
    typedef struct { double value, std_dev; } rm_measured;
    #endif
    #ifndef RM_MEASURED_OUT_DEFINED
    #define RM_MEASURED_OUT_DEFINED
    typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
    #endif
    #ifndef RM_MEASURED_F32_DEFINED
    #define RM_MEASURED_F32_DEFINED
    typedef struct { float value, std_dev; } rm_measured_f32;
    #endif
    #ifndef RM_MEASURED_OUT_F32_DEFINED
    #define RM_MEASURED_OUT_F32_DEFINED
    typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
    #endif
    static inline double other_twice(rm_measured m) { return 2.0 * m.value; }
    #ifdef __cplusplus
    }
    #endif
    #endif
    "#;

    fn shared_program(first: &str, second: &str) -> String {
        format!(
            "#include \"{first}\"\n#include \"{second}\"\nint main(void) {{\n\
             rm_measured m = {{1.5, 0.25}}; rm_measured_out_f32 o = {{1.0f, 0.5f, 0}};\n\
             return (other_twice(m) == 3.0 && o.note == 0) ? 0 : 1;\n}}\n"
        )
    }

    #[test]
    fn frozen_measured_layouts() {
        if !crate::tool_present::tool_present("cc", "--version")
            && !crate::tool_present::tool_present("c++", "--version")
        {
            return;
        }
        // Given the frozen layouts, When a C99 and a C++ fixture check sizeof and offsetof,
        // Then each field has its type, order, size and offset.
        let dir = scratch("layout");
        let c = build_and_run("cc", &["-std=c99"], &dir, LAYOUT_C, "c");
        let cpp = build_and_run("c++", &["-std=c++11", "-x", "c++"], &dir, LAYOUT_C, "cpp");
        assert!(
            c.is_some() || cpp.is_some() || cfg!(not(unix)),
            "no compiler found"
        );
    }

    #[test]
    fn shared_types_coexist_across_libraries() {
        // Given a second header with the same guarded types, When both are included in either
        // order from C99 and C++, Then no declaration conflicts and a value is shared.
        let dir = scratch("shared");
        fs::write(dir.join("other_lib.h"), OTHER_H).unwrap();
        for (a, b) in [
            ("ricemath_astro_obs_uncertain.h", "other_lib.h"),
            ("other_lib.h", "ricemath_astro_obs_uncertain.h"),
        ] {
            let src = shared_program(a, b);
            build_and_run("cc", &["-std=c99"], &dir, &src, "c");
            build_and_run("c++", &["-std=c++11", "-x", "c++"], &dir, &src, "cpp");
        }
    }

    #[test]
    fn decode_uncertainty_notes() {
        // Given note 0 and notes kind + 256 * (position + 1), When the text is read,
        // Then the text names the kind and the position is recoverable.
        let text = |n: i32| {
            // SAFETY: the function returns a static NUL-terminated string.
            unsafe { CStr::from_ptr(rm_astro_obs_note_text(n)) }
                .to_str()
                .unwrap()
                .to_owned()
        };
        assert_eq!(text(0), "no report");
        for position in 0..5 {
            let near = 1 + 256 * (position + 1);
            let unavailable = 2 + 256 * (position + 1);
            assert_eq!(text(near), "near_limit");
            assert_eq!(text(unavailable), "unavailable");
            assert_eq!((near >> 8) - 1, position);
        }
        assert_eq!(text(3), "unknown");
    }

    #[test]
    fn ship_and_verify_both_c_headers() {
        // Given the release workflow and the headers, When the checks run, Then both headers are
        // staged and checked in the archive and every declared function is exported by the crate.
        let workflow = fs::read_to_string(root().join(".github/workflows/c-release.yml")).unwrap();
        assert!(workflow.contains("ricemath_astro_obs_uncertain.h"));
        assert!(workflow.contains("\"include/$LIB_HEADER_UNCERTAIN\""));
        let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
        assert!(gate.contains(
            "ricemath_astro_obs_uncertain.h capi/include/ricemath_astroobs_batch.h | LC_ALL=C sort"
        ));
        let header =
            fs::read_to_string(root().join("capi/include/ricemath_astro_obs_uncertain.h")).unwrap();
        assert!(header.contains("rm_astro_obs_note_text(int32_t note)"));
        assert!(header.contains("#include \"ricemath_astroobs.h\""));
    }

    #[test]
    fn plain_header_unchanged() {
        // Given the plain header, When the optional header exists, Then the plain header has no
        // measured type, no uncertain include and no note function.
        let plain = fs::read_to_string(root().join("capi/include/ricemath_astroobs.h")).unwrap();
        for word in ["rm_measured", "uncertain", "note_text", "RM_MEASURED"] {
            assert!(!plain.contains(word), "plain header mentions {word}");
        }
        assert!(plain.contains("RM_ASTROOBS_UNKNOWN_ERROR INT32_C(5)"));
    }
}
