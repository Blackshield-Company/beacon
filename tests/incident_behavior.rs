use beacon::incident::{checklist, IncidentType};

#[test]
fn incident_metadata_is_stable_and_matches_display_order() {
    let expected = [
        (IncidentType::OnlineFraud, "Online Fraud", "online-fraud"),
        (
            IncidentType::IdentityTheft,
            "Identity Theft",
            "identity-theft",
        ),
        (
            IncidentType::Cyberstalking,
            "Cyberstalking / Harassment",
            "cyberstalking",
        ),
        (IncidentType::Phishing, "Phishing", "phishing"),
        (IncidentType::Ransomware, "Ransomware", "ransomware"),
        (IncidentType::Sextortion, "Sextortion", "sextortion"),
        (IncidentType::Csam, "CSAM Discovery", "csam"),
    ];

    let actual = IncidentType::all();
    for ((expected_kind, label, slug), actual_kind) in expected.into_iter().zip(actual) {
        assert_eq!(actual_kind, expected_kind);
        assert_eq!(actual_kind.label(), label);
        assert_eq!(actual_kind.to_string(), label);
        assert_eq!(actual_kind.slug(), slug);
    }
}

#[test]
fn specialized_safety_guidance_follows_the_shared_precautions() {
    let required_guidance = [
        (IncidentType::OnlineFraud, "chargebacks"),
        (IncidentType::IdentityTheft, "credit freeze"),
        (IncidentType::Cyberstalking, "mute instead"),
        (IncidentType::Phishing, "change that password everywhere"),
        (IncidentType::Ransomware, "do not power it off"),
        (IncidentType::Sextortion, "do not send more images"),
    ];
    let shared = checklist(IncidentType::OnlineFraud);

    for (kind, guidance) in required_guidance {
        let steps = checklist(kind);
        assert_eq!(
            &steps[..10],
            &shared[..10],
            "shared steps changed for {kind:?}"
        );
        let specialized = steps[10..].join("\n").to_lowercase();
        assert!(
            specialized.contains(guidance),
            "{kind:?} is missing specialized guidance: {guidance}"
        );
    }
}

#[test]
fn csam_checklist_does_not_inherit_generic_capture_instructions() {
    let steps = checklist(IncidentType::Csam);
    let joined = steps.join("\n").to_lowercase();

    assert!(steps[0].starts_with("STOP."));
    for generic_instruction in [
        "take screenshots with timestamps",
        "save original emails with full headers",
        "export or save chat logs",
        "back up all preserved evidence",
    ] {
        assert!(
            !joined.contains(generic_instruction),
            "CSAM checklist inherited unsafe generic instruction: {generic_instruction}"
        );
    }
    assert!(joined.contains("location metadata only, never the material"));
}
