mod common;

use beacon::incident::IncidentType;
use beacon::report::{collect_interactive, run, ReportFields};
use common::TestDir;
use std::fs;

fn fields_with_description(description: &str) -> ReportFields {
    ReportFields {
        description: description.into(),
        ..ReportFields::default()
    }
}

#[test]
fn interactive_eof_identifies_the_unanswered_prompt() {
    let mut input = &b"2026-09-05\nclicked a fake login link\n"[..];
    let mut out = Vec::new();

    let error = collect_interactive(&mut input, &mut out, IncidentType::Phishing).unwrap_err();

    assert_eq!(
        error.to_string(),
        "input ended before reading response for 'Money lost, if any (e.g. 'USD 500' or 'none')'"
    );
    let output = String::from_utf8(out).unwrap();
    assert!(output.ends_with("Money lost, if any (e.g. 'USD 500' or 'none'): "));
    assert!(!output.contains("Platforms / websites / apps involved:"));
}

#[test]
fn run_rejects_whitespace_only_fields_without_creating_a_file() {
    let dir = TestDir::new("blank-report");
    let path = dir.path().join("report.md");
    let mut input = &b""[..];
    let mut out = Vec::new();

    let error = run(
        &mut input,
        &mut out,
        IncidentType::Phishing,
        Some(fields_with_description(" \t\r\n ")),
        Some(path.clone()),
    )
    .unwrap_err();

    assert!(error
        .to_string()
        .contains("--non-interactive was given but no field flags were provided"));
    assert!(!path.exists());
    assert!(out.is_empty());
}

#[test]
fn run_trims_field_values_and_marks_omitted_fields() {
    let dir = TestDir::new("trimmed-report");
    let path = dir.path().join("report.md");
    let mut input = &b""[..];
    let mut out = Vec::new();

    let returned_path = run(
        &mut input,
        &mut out,
        IncidentType::Ransomware,
        Some(fields_with_description("  Files were encrypted.  ")),
        Some(path.clone()),
    )
    .unwrap();

    assert_eq!(returned_path, path);
    let markdown = fs::read_to_string(&path).unwrap();
    assert!(markdown.contains("- **Date(s) of incident:** _Not provided._\n"));
    assert!(markdown.contains(
        "## 2. Description of What Happened\n\nFiles were encrypted.\n\n## 3. Platforms and Accounts"
    ));
    assert!(markdown.contains(
        "## 6. Prior Reports\n\n_Not provided._\n\n## 7. Victim Contact\n\n_Not provided._"
    ));
    assert_eq!(
        String::from_utf8(out).unwrap(),
        format!(
            "\nReport written to: {}\nAttach this file to your IC3 complaint or bring it to local police.\n",
            path.display()
        )
    );
}

#[test]
fn csam_run_prints_the_safe_reporting_route_after_writing() {
    let dir = TestDir::new("csam-report");
    let path = dir.path().join("report.md");
    let mut input = &b""[..];
    let mut out = Vec::new();

    run(
        &mut input,
        &mut out,
        IncidentType::Csam,
        Some(fields_with_description("Encountered at the recorded URL")),
        Some(path.clone()),
    )
    .unwrap();

    let markdown = fs::read_to_string(path).unwrap();
    assert!(markdown.contains("No abusive material is attached"));
    assert!(String::from_utf8(out).unwrap().ends_with(
        "For CSAM: file at https://report.cybertip.org — do NOT attach or send the material itself.\n"
    ));
}

#[test]
fn run_preserves_existing_output_and_does_not_announce_success() {
    let dir = TestDir::new("existing-report");
    let path = dir.path().join("report.md");
    fs::write(&path, "original report").unwrap();
    let mut input = &b""[..];
    let mut out = Vec::new();

    let error = run(
        &mut input,
        &mut out,
        IncidentType::OnlineFraud,
        Some(fields_with_description("replacement report")),
        Some(path.clone()),
    )
    .unwrap_err();

    assert_eq!(
        error.to_string(),
        format!("failed to write report to {}", path.display())
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "original report");
    assert!(out.is_empty());
}
