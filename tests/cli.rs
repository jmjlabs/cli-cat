use std::io::Write;
use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::NamedTempFile;

fn tmp(content: &str) -> NamedTempFile {
    let mut f = NamedTempFile::new().unwrap();
    f.write_all(content.as_bytes()).unwrap();
    f
}

#[test]
fn concatenates_multiple_files() {
    let f1 = tmp("hello\n");
    let f2 = tmp("world\n");
    Command::cargo_bin("cli-cat")
        .unwrap()
        .args([f1.path().to_str().unwrap(), f2.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout("hello\nworld\n");
}

#[test]
fn numbers_lines_from_stdin() {
    Command::cargo_bin("cli-cat")
        .unwrap()
        .arg("-n")
        .write_stdin("one\ntwo\n")
        .assert()
        .success()
        .stdout("     1\tone\n     2\ttwo\n");
}

#[test]
fn b_overrides_n_and_handles_missing_file() {
    let f = tmp("a\n\nb\n");
    Command::cargo_bin("cli-cat")
        .unwrap()
        .args(["-nb", f.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout("     1\ta\n\n     2\tb\n");

    Command::cargo_bin("cli-cat")
        .unwrap()
        .arg("missing_file_xyz")
        .assert()
        .failure()
        .stderr(predicate::str::contains("cli-cat: missing_file_xyz"));
}
