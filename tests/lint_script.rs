//! Checks of tools/lint.sh in a temporary git repository with a false linter.
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(dir: &Path, program: &str, args: &[&str], path: &str) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .env("HOME", dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.org")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.org")
        .output()
        .unwrap()
}

/// A repository with the script, the folders capi and perl, and one clean commit known to origin.
/// Returns the repository and the PATH with the false linters first.
fn setup(name: &str) -> Option<(PathBuf, String)> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The crate includes a few tools/ files, but no language folders or lint script.
    if !manifest.join("capi").is_dir() {
        eprintln!("SKIP: capi/ is not in this tree; lint script tests need the repository");
        return None;
    }
    let text = fs::read_to_string(manifest.join("tools/lint.sh"))
        .expect("tools/lint.sh is missing");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    let fake = root.join("fake-bin");
    fs::create_dir_all(&fake).unwrap();
    // The false linter fails for a source file that holds the word BAD.
    let linter = "#!/bin/sh\nfor a; do last=$a; done\n! grep -q BAD \"$last\" 2>/dev/null\n";
    for tool in ["cc", "c++", "perlcritic", "podchecker"] {
        let file = fake.join(tool);
        fs::write(&file, linter).unwrap();
        let _ = run(
            &root,
            "chmod",
            &["+x", file.to_str().unwrap()],
            "/usr/bin:/bin",
        );
    }
    let repo = root.join("repo");
    fs::create_dir_all(repo.join("tools")).unwrap();
    fs::create_dir_all(repo.join("capi")).unwrap();
    fs::create_dir_all(repo.join("perl/lib")).unwrap();
    fs::write(repo.join("tools/lint.sh"), text).unwrap();
    fs::write(repo.join("capi/a.c"), "int a;\n").unwrap();
    fs::write(repo.join("perl/lib/A.pm"), "1;\n").unwrap();
    let path = format!("{}:/usr/bin:/bin", fake.display());
    for args in [
        &["init", "-q"][..],
        &["add", "."],
        &["commit", "-q", "-m", "start"],
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        let out = run(&repo, "git", args, &path);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Some((repo, path))
}

fn lint(repo: &Path, path: &str, args: &[&str]) -> (bool, String) {
    let mut all = vec!["tools/lint.sh"];
    all.extend_from_slice(args);
    let out = run(repo, "sh", &all, path);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn clean_branch_names_no_language() {
    // Given a branch with no change, when the script runs, then it names no language.
    let Some((repo, path)) = setup("lint-script-clean") else {
        return;
    };
    let (ok, text) = lint(&repo, &path, &[]);
    assert!(ok, "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

#[test]
fn new_file_lints_only_its_language() {
    // Given a new file in one language folder, when the script runs, then it lints that language only.
    let Some((repo, path)) = setup("lint-script-new") else {
        return;
    };
    fs::write(repo.join("perl/lib/B.pm"), "1;\n").unwrap();
    let (ok, text) = lint(&repo, &path, &[]);
    assert!(ok, "{text}");
    assert!(text.contains("lint: perl is done"), "{text}");
    assert!(!text.contains("capi"), "{text}");
}

#[test]
fn finding_exits_one_and_names_the_language() {
    // Given a lint finding, when the script runs, then it exits 1 and names the language.
    let Some((repo, path)) = setup("lint-script-finding") else {
        return;
    };
    fs::write(repo.join("capi/b.c"), "BAD\n").unwrap();
    let add = run(&repo, "git", &["add", "capi/b.c"], &path);
    assert!(add.status.success());
    let (ok, text) = lint(&repo, &path, &[]);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: capi has findings"), "{text}");
    assert!(!text.contains("perl"), "{text}");
}

#[test]
fn missing_tool_fails() {
    // Given a tool that is not installed, when the script needs it, then it fails.
    let Some((repo, _)) = setup("lint-script-missing") else {
        return;
    };
    let (ok, text) = lint(&repo, "/usr/bin:/bin", &["--all"]);
    // The fake linters are not on this PATH; perlcritic and cc may exist on the host,
    // so the check only needs the script to fail when the perl tool is absent.
    let perl_tool =
        Path::new("/usr/bin/perlcritic").exists() || Path::new("/bin/perlcritic").exists();
    if !perl_tool {
        assert!(!ok, "{text}");
        assert!(text.contains("has findings"), "{text}");
    }
}
