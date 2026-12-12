//! Prints example JSON for docs/API.md, built from the real DTOs and the demo
//! personas, so the docs can't drift from the types.
//!
//! `cargo run -p shared --example api_examples`
#![allow(clippy::unwrap_used, clippy::wildcard_imports, clippy::too_many_lines)] // doc generator script

use serde::Serialize;
use time::macros::datetime;
use uuid::Uuid;

use domain::fixtures;
use domain::{
    ApplicationId, ApplicationStatus, Consent, ConsentChannel, ConsentId, DecisionId,
    DecisionOutcome, EventId, EventKind, Lang, PriorityBand, Purpose, RecordKind, Role, UserId,
    evaluate,
};
use shared::*;

fn show(title: &str, value: &impl Serialize) {
    println!(
        "### {title}\n\n```json\n{}\n```\n",
        serde_json::to_string_pretty(value).unwrap()
    );
}

fn main() {
    let app_id = ApplicationId(Uuid::from_u128(0x0193_b8f4_aaaa_7000_8000_0000_0000_0001));
    let student = UserId(Uuid::from_u128(0x0193_b8f4_5555_7000_8000_0000_0000_0001));
    let program = fixtures::moeys_program();
    let sophea = fixtures::sophea();
    let dara = fixtures::dara();

    show(
        "StartCamDigiKeyResponse",
        &StartCamDigiKeyResponse {
            authorize_url: "http://localhost:3001/oauth/authorize?client_id=scholarlink-dev&redirect_uri=…&state=Zk3…&response_type=code".into(),
            state: "Zk3…".into(),
        },
    );
    show(
        "SessionResponse",
        &SessionResponse {
            token: "eyJhbGciOiJIUzI1NiJ9…".into(),
            expires_at: datetime!(2026-12-12 18:00 +7),
            me: Me {
                id: student,
                role: Role::Student,
                name: sophea.name.clone(),
                email: None,
                province: Some(sophea.province.clone()),
                preferred_lang: Lang::Km,
            },
        },
    );
    show(
        "ProgramSummary (item of GET /programs)",
        &ProgramSummary {
            program: program.clone(),
            my_application: None,
        },
    );
    let consent = Consent {
        id: ConsentId(Uuid::from_u128(0x0193_b8f4_cccc_7000_8000_0000_0000_0001)),
        application_id: app_id,
        student_id: student,
        records: RecordKind::ALL.to_vec(),
        purpose: Purpose::ScholarshipApplication {
            program_id: program.id,
        },
        granted_at: datetime!(2026-12-12 10:41 +7),
        expires_at: datetime!(2027-03-31 23:59:59 +7),
        revoked_at: None,
        channel: ConsentChannel::SelfService,
    };
    show("Consent (POST /applications/{id}/consent)", &consent);
    show(
        "ApplicationDto",
        &ApplicationDto {
            id: app_id,
            program_id: program.id,
            program_name: program.name.clone(),
            student_id: student,
            status: ApplicationStatus::UnderReview,
            declaration: sophea.declaration.clone(),
            evidence: sophea.evidence.clone(),
            consent: Some(consent),
            latest_decision: None,
            info_request: None,
            created_at: datetime!(2026-12-12 10:40 +7),
            submitted_at: Some(datetime!(2026-12-12 10:43 +7)),
            updated_at: datetime!(2026-12-12 10:43 +7),
            version: 4,
        },
    );
    let entry = TimelineEntry {
        id: EventId(Uuid::from_u128(0x0193_b8f4_eeee_7000_8000_0000_0000_0001)),
        at: datetime!(2026-12-12 10:43 +7),
        kind: EventKind::Submitted,
        from: ApplicationStatus::Draft,
        to: ApplicationStatus::Submitted,
        actor_role: Role::Student,
    };
    show("TimelineEntry", &entry);
    show(
        "AccessLogEntry",
        &AccessLogEntry {
            id: domain::AccessLogId(Uuid::from_u128(0x0193_b8f4_1010_7000_8000_0000_0000_0001)),
            at: datetime!(2026-12-12 10:42 +7),
            application_id: app_id,
            accessor_role: Role::System,
            action: AccessAction::CamdxFetch {
                record: RecordKind::IdPoor,
                xroad_id: sophea.evidence.idpoor.xroad_id().map(str::to_owned),
                outcome: domain::LookupState::Verified,
            },
            consent_id: Some(ConsentId(Uuid::from_u128(
                0x0193_b8f4_cccc_7000_8000_0000_0000_0001,
            ))),
        },
    );
    let eval = evaluate(&program, &dara.declaration, &dara.evidence, fixtures::TODAY);
    show(
        "QueueItem (Dara, flagged)",
        &QueueItem {
            id: app_id,
            student_name: dara.name.clone(),
            province: Some(dara.province.clone()),
            program_id: program.id,
            program_code: program.code.clone(),
            status: ApplicationStatus::UnderReview,
            priority: eval.priority,
            flags: eval.flags.clone(),
            records: RecordStates::from(&dara.evidence),
            submitted_at: Some(datetime!(2026-12-12 09:15 +7)),
        },
    );
    show("Evaluation (Dara)", &eval);
    show(
        "DecisionRequest",
        &DecisionRequest {
            action: ReviewAction::Approve,
            reason: "IDPoor Level 1 verified, BacII B, enrolled in year 1.".into(),
            expected_version: Some(4),
        },
    );
    show(
        "ServerEvent::RecordResolved (Vichea, IDPoor timed out)",
        &ServerEvent::RecordResolved {
            application_id: app_id,
            result: RecordLookup::IdPoor(fixtures::vichea().evidence.idpoor),
        },
    );
    show(
        "ServerEvent::RecordResolved (BacII verified)",
        &ServerEvent::RecordResolved {
            application_id: app_id,
            result: RecordLookup::BacII(sophea.evidence.exam.clone()),
        },
    );
    show(
        "ServerEvent::StatusChanged",
        &ServerEvent::StatusChanged {
            application_id: app_id,
            status: ApplicationStatus::Submitted,
            entry,
        },
    );
    show(
        "ServerEvent::DecisionMade",
        &ServerEvent::DecisionMade {
            application_id: app_id,
            decision: DecisionDto {
                id: DecisionId(Uuid::from_u128(0x0193_b8f4_dddd_7000_8000_0000_0000_0001)),
                outcome: DecisionOutcome::Approve,
                reason: "IDPoor Level 1 verified, BacII B, enrolled in year 1.".into(),
                decided_by_role: Role::Reviewer,
                decided_at: datetime!(2026-12-12 10:50 +7),
            },
        },
    );
    show(
        "ServerEvent::EvaluationUpdated",
        &ServerEvent::EvaluationUpdated {
            application_id: app_id,
            priority: PriorityBand::High,
            flags: vec![],
        },
    );
    show(
        "ApiError (consent missing)",
        &ApiError::new(ErrorCode::ConsentRequired),
    );
    show(
        "ApiError (validation)",
        &ApiError::validation(&[FieldError {
            field: "reason".into(),
            message_key: domain::MsgKey::ErrorReasonTooLong,
        }]),
    );
}
