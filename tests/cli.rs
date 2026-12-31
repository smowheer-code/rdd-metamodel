// RDD: REQ-0007

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_TEMP_ID: AtomicUsize = AtomicUsize::new(0);

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("rdd-checker-cli-test-{}-{id}", std::process::id()));
        fs::create_dir_all(root.join(".rdd/goals")).unwrap();
        fs::create_dir_all(root.join(".rdd/requirements")).unwrap();
        fs::create_dir_all(root.join(".rdd/adrs")).unwrap();
        fs::create_dir_all(root.join("tests")).unwrap();
        fs::write(
            root.join(".rdd/goals/G-0001-test-goal.md"),
            "# G-0001: Test goal\n\n## Status\n\nProposed\n\n## Related\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n",
        )
        .unwrap();
        fs::write(
            root.join(".rdd/requirements/REQ-0001-test.md"),
            "# REQ-0001: Test requirement\n\n## Status\n\nProposed\n\n## Goal\n\n[G-0001](../goals/G-0001-test-goal.md)\n\n## Acceptance criteria\n\n- AC-1: It works\n\n## Verification\n\n- AC-1: Test `check` in [Evidence](../../tests/check.rs)\n",
        )
        .unwrap();
        fs::write(
            root.join(".rdd/adrs/ADR-0001-test.md"),
            "# ADR-0001: Test decision\n\n## Status\n\nProposed\n\n## Related\n\n[REQ-0001](../requirements/REQ-0001-test.md)\n",
        )
        .unwrap();
        fs::write(
            root.join(".rdd/README.md"),
            "[G-0001](goals/G-0001-test-goal.md)\n[REQ-0001](requirements/REQ-0001-test.md)\n[ADR-0001](adrs/ADR-0001-test.md)\n",
        )
        .unwrap();
        fs::write(root.join("tests/check.rs"), "fn check() {}\n").unwrap();
        Self { root }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

fn checker() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rdd-checker"))
}

#[test]
fn exits_successfully_for_valid_project() {
    let fixture = Fixture::new();

    let output = checker().arg(&fixture.root).output().unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("RDD structure is valid"));
}

#[test]
fn exits_nonzero_for_structural_errors() {
    let fixture = Fixture::new();
    fs::write(
        fixture.root.join("tests/check.rs"),
        format!("// {}: REQ-9999\nfn check() {{}}\n", "RDD"),
    )
    .unwrap();

    let output = checker().arg(&fixture.root).output().unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("tests/check.rs:1: error: trace marker references unknown artifact REQ-9999")
    );
}

#[test]
fn rejects_extra_arguments_after_help() {
    let output = checker().args(["--help", "unexpected"]).output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage:"));
}
