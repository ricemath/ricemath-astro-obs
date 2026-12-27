//! Runs each example block of docs/c-api.md and compares its output with the block after it.
#[cfg(test)]
#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

#[cfg(test)]
#[cfg(all(unix, not(target_env = "musl")))]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const PAGE: &str = include_str!("../../docs/c-api.md");

    /// Pairs of (C source, expected output): a `c` block, one blank line, then a `text` block.
    /// A fence may be indented by two spaces inside a list item; the indent is removed.
    fn pairs() -> Vec<(String, String)> {
        let lines: Vec<&str> = PAGE.lines().collect();
        let mut found = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            if lines.get(i).map(|l| l.trim_start()) == Some("```c") {
                let (code, next) = take_block(&lines, i + 1);
                let blank = lines.get(next + 1).is_some_and(|l| l.trim().is_empty());
                let fence = lines.get(next + 2).map(|l| l.trim_start());
                if blank && fence == Some("```text") {
                    let (text, after) = take_block(&lines, next + 3);
                    found.push((code, text));
                    i = after;
                }
            }
            i += 1;
        }
        found
    }

    /// Collects lines from `start` up to the closing fence; returns the text and the fence index.
    fn take_block(lines: &[&str], start: usize) -> (String, usize) {
        let mut body = Vec::new();
        let mut j = start;
        while let Some(line) = lines.get(j) {
            if line.trim_start() == "```" {
                break;
            }
            body.push(line.strip_prefix("  ").unwrap_or(line));
            j += 1;
        }
        (body.join("\n"), j)
    }

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn archive(root: &Path) -> PathBuf {
        let target = std::env::var_os("CARGO_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("target"));
        target.join("release/libricemath_astro_obs_capi.a")
    }

    /// Builds the release static library, compiles `source` and returns what the program prints.
    fn compile_and_run(source: &str, name: &str) -> String {
        let root = root();
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let built = Command::new(cargo)
            .args(["build", "--release", "--offline", "--locked"])
            .args(["-p", "ricemath-astro-obs-capi"])
            .current_dir(&root)
            .status()
            .expect("run cargo");
        assert!(built.success(), "cargo build failed");
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(&dir).expect("make dir");
        let c_file = dir.join(format!("{name}.c"));
        let exe = dir.join(name);
        fs::write(&c_file, source).expect("write C file");
        let cc = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
            .arg("-I")
            .arg(root.join("capi/include"))
            .arg(&c_file)
            .arg(archive(&root))
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("run cc");
        assert!(
            cc.status.success(),
            "cc failed: {}",
            String::from_utf8_lossy(&cc.stderr)
        );
        let run = Command::new(&exe).output().expect("run example");
        String::from_utf8_lossy(&run.stdout).into_owned()
    }

    #[test]
    fn page_examples_print_what_the_page_shows() {
        // Given the example blocks of docs/c-api.md, when each runs against the static library,
        // then its output equals the text block after it.
        let all = pairs();
        let (programs, fragments): (Vec<_>, Vec<_>) = all
            .into_iter()
            .partition(|(code, _)| code.starts_with("#include"));
        assert!(
            programs.len() >= 2,
            "need a result program and an error program"
        );
        assert!(fragments.len() >= 53, "need one example for each function");
        if !crate::tool_present::tool_present("cc", "--version") {
            return;
        }
        for (index, (code, shown)) in programs.iter().enumerate() {
            let got = compile_and_run(code, &format!("page_program_{index}"));
            assert_eq!(got.trim_end(), shown.trim_end(), "program {index} differs");
        }
        let mut source = String::from(
            "#include <stdio.h>\n#include <stdint.h>\n#include \"ricemath_astroobs.h\"\nint main(void) {\n",
        );
        for (code, _) in &fragments {
            source.extend(["{\n", code, "\n}\nputs(\"@@\");\n"]);
        }
        source.push_str("return 0;\n}\n");
        let got = compile_and_run(&source, "page_fragments");
        let outputs: Vec<&str> = got.split("@@\n").filter(|s| !s.is_empty()).collect();
        assert_eq!(outputs.len(), fragments.len());
        for ((code, shown), got) in fragments.iter().zip(outputs) {
            assert_eq!(got.trim_end(), shown.trim_end(), "example differs:\n{code}");
        }
    }
}
