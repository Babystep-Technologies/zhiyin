//! F02 self-test: the commit-msg hook must block unapproved changes to protected files.
//!
//! Runs tools/protect.py in a throwaway git repository, so the real history is never touched.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs")
        .status
        .success()
}

fn write(dir: &Path, path: &str, text: &str) {
    let p = dir.join(path);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// Q11 of 0.13 (E01): whatever files a fixture has, each of them is protected.
#[test]
fn every_file_of_a_fixture_is_protected() {
    let check = "import pathlib, sys; sys.path.insert(0, 'tools'); import protect; \
        files = [str(p) for p in pathlib.Path('tests/fixtures').rglob('*') if p.is_file()]; \
        assert len(files) > 2000, len(files); \
        open_to_all = [f for f in files + ['tools/hooks/commit-msg'] if not protect.protected(f)]; \
        assert not open_to_all, open_to_all";
    let python = Command::new("python3")
        .args(["-B", "-c", check])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert!(
        python.status.success(),
        "{}",
        String::from_utf8_lossy(&python.stderr)
    );
}

#[test]
fn protected_changes_need_approval() {
    let tmp = std::env::temp_dir().join(format!("zy-protect-selftest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let root = repo_root();
    write(
        &tmp,
        "tools/protect.py",
        &std::fs::read_to_string(root.join("tools/protect.py")).unwrap(),
    );
    write(
        &tmp,
        "tools/hooks/commit-msg",
        &std::fs::read_to_string(root.join("tools/hooks/commit-msg")).unwrap(),
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            tmp.join("tools/hooks/commit-msg"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }
    assert!(git(&tmp, &["init", "-q"]));
    assert!(git(&tmp, &["config", "user.name", "selftest"]));
    assert!(git(
        &tmp,
        &["config", "user.email", "selftest@example.invalid"]
    ));
    assert!(git(&tmp, &["config", "core.hooksPath", "tools/hooks"]));

    // Adding new files, protected or not, is allowed.
    write(
        &tmp,
        "tests/fixtures/x/expected.notes",
        "melody 1 0 1/4 C4\n",
    );
    write(
        &tmp,
        "loops/0.1/features.json",
        r#"{"features":[{"id":"F01","title":"t","passes":false,"evidence":null}]}"#,
    );
    assert!(git(&tmp, &["add", "-A"]));
    assert!(
        git(&tmp, &["commit", "-q", "-m", "add fixtures"]),
        "adding files must be allowed"
    );

    // Changing an approved expectation without approval is blocked...
    write(
        &tmp,
        "tests/fixtures/x/expected.notes",
        "melody 1 0 1/4 D4\n",
    );
    assert!(git(&tmp, &["add", "-A"]));
    assert!(
        !git(&tmp, &["commit", "-q", "-m", "make the test pass"]),
        "an unapproved expectation change must be blocked"
    );
    // ...and allowed with Marshall's approval.
    assert!(
        git(
            &tmp,
            &[
                "commit",
                "-q",
                "-m",
                "fix expectation\n\napproved-by: Marshall"
            ]
        ),
        "an approved change must be allowed"
    );

    // In features.json, agents may change passes and evidence...
    write(
        &tmp,
        "loops/0.1/features.json",
        r#"{"features":[{"id":"F01","title":"t","passes":true,"evidence":"verify PASS"}]}"#,
    );
    assert!(git(&tmp, &["add", "-A"]));
    assert!(
        git(&tmp, &["commit", "-q", "-m", "F01 passes"]),
        "flipping passes/evidence must be allowed"
    );
    // ...but nothing else.
    write(
        &tmp,
        "loops/0.1/features.json",
        r#"{"features":[{"id":"F01","title":"easier","passes":true,"evidence":"verify PASS"}]}"#,
    );
    assert!(git(&tmp, &["add", "-A"]));
    assert!(
        !git(&tmp, &["commit", "-q", "-m", "rename feature"]),
        "changing other feature fields must be blocked"
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
