mod common;

use beacon::incident::resources_text;
use common::TestDir;
use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn beacon() -> Command {
    Command::new(env!("CARGO_BIN_EXE_beacon"))
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn read_only_commands_print_complete_guidance() {
    let start = beacon().args(["start", "--type", "csam"]).output().unwrap();
    assert!(start.status.success(), "{}", stderr(&start));
    assert!(stderr(&start).is_empty());
    let start_stdout = stdout(&start);
    assert!(start_stdout.contains("Incident type: CSAM Discovery"));
    assert!(start_stdout.contains("!!! CRITICAL WARNING — READ FIRST !!!"));
    assert!(start_stdout.contains("Do NOT download, copy, screenshot, or forward the material."));
    assert!(start_stdout.contains("Next: run `beacon report --type csam`"));

    let resources = beacon().arg("resources").output().unwrap();
    assert!(resources.status.success(), "{}", stderr(&resources));
    assert!(stderr(&resources).is_empty());
    assert_eq!(stdout(&resources), format!("{}\n", resources_text()));
}

#[test]
fn non_interactive_report_maps_every_flag_into_the_output_file() {
    let dir = TestDir::new("cli-flags");
    let path = dir.path().join("report with spaces.md");
    let values = [
        ("--date", "2026-01-02 to 2026-01-03"),
        ("--description", "Fraudulent account opened"),
        ("--amount", "USD 1,250"),
        ("--platform", "bank.example"),
        ("--account", "victim@example.test"),
        ("--suspect", "handle: ghost"),
        ("--evidence", "letters and credit reports"),
        ("--contact", "Victim <victim@example.test>"),
        ("--existing-report", "FTC-123"),
    ];
    let mut command = beacon();
    command.args(["report", "--type", "identity-theft", "--non-interactive"]);
    for (flag, value) in values {
        command.arg(flag).arg(value);
    }

    let output = command.arg("--output").arg(&path).output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stderr(&output).is_empty());
    assert_eq!(
        stdout(&output),
        format!(
            "\nReport written to: {}\nAttach this file to your IC3 complaint or bring it to local police.\n",
            path.display()
        )
    );
    let markdown = fs::read_to_string(path).unwrap();
    assert!(markdown.starts_with("# Cybercrime Incident Report — Identity Theft\n"));
    for (_, value) in values {
        assert!(
            markdown.contains(value),
            "report omitted flag value: {value}"
        );
    }
}

#[test]
fn interactive_report_consumes_stdin_and_writes_the_requested_file() {
    let dir = TestDir::new("cli-interactive");
    let path = dir.path().join("interactive.md");
    let scripted = "2026-02-03\nAccount taken over\nnone\nwebmail\n\
                    victim@example.test\nunknown attacker\nsaved login alerts\n\
                    Victim\nPOLICE-42\n";
    let mut child = beacon()
        .args(["report", "--type", "phishing"])
        .arg("--output")
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(scripted.as_bytes())
        .unwrap();

    let output = child.wait_with_output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stderr(&output).is_empty());
    let output_text = stdout(&output);
    assert!(output_text.contains("BEACON — building your Phishing report."));
    assert!(output_text.contains("Existing report/case numbers, if any (IC3, police, FTC):"));
    let markdown = fs::read_to_string(path).unwrap();
    assert!(markdown.contains("Account taken over"));
    assert!(markdown.contains("## 6. Prior Reports\n\nPOLICE-42\n"));
    assert!(markdown.contains("## 7. Victim Contact\n\nVictim\n"));
}

#[test]
fn non_interactive_report_without_fields_fails_without_creating_a_file() {
    let dir = TestDir::new("cli-empty");
    let path = dir.path().join("empty.md");

    let output = beacon()
        .args(["report", "--type", "phishing", "--non-interactive"])
        .arg("--output")
        .arg(&path)
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(stdout(&output).is_empty());
    assert!(
        stderr(&output).contains("--non-interactive was given but no field flags were provided")
    );
    assert!(!path.exists());
}

#[test]
fn invalid_incident_type_is_rejected_before_any_report_is_written() {
    let dir = TestDir::new("cli-invalid-type");
    let path = dir.path().join("invalid.md");

    let output = beacon()
        .args([
            "report",
            "--type",
            "unknown",
            "--non-interactive",
            "--description",
            "should not be written",
        ])
        .arg("--output")
        .arg(&path)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(stdout(&output).is_empty());
    let error = stderr(&output);
    assert!(error.contains("invalid value 'unknown' for '--type <TYPE>'"));
    assert!(error.contains("online-fraud"));
    assert!(!path.exists());
}
