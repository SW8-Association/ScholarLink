//! Wire-contract tests: every DTO round-trips through JSON, and the shapes
//! the app and api depend on are pinned.
#![allow(clippy::unwrap_used, clippy::wildcard_imports)] // test helpers outside #[test] fns; DTO-wide imports

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use time::macros::datetime;
use uuid::Uuid;

use domain::fixtures;
use domain::{
    Actor, ApplicationId, ApplicationStatus, Command, Consent, ConsentChannel, ConsentError,
    ConsentId, DecisionId, DecisionOutcome, EventId, EventKind, FlagKind, Lang, MsgKey, ProgramId,
    Purpose, RecordKind, Role, TransitionError, UserId, evaluate, transition,
};
use shared::*;

fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: &T) -> Value {
    let json = serde_json::to_value(value).unwrap();
    let back: T = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(&back, value);
    json
}

fn app_id() -> ApplicationId {
    ApplicationId(Uuid::from_u128(0xA))
}

fn student() -> UserId {
    UserId(Uuid::from_u128(0x5))
}

fn consent() -> Consent {
    Consent {
        id: ConsentId(Uuid::from_u128(0xC)),
        application_id: app_id(),
        student_id: student(),
        records: RecordKind::ALL.to_vec(),
        purpose: Purpose::ScholarshipApplication {
            program_id: fixtures::moeys_program().id,
        },
        granted_at: datetime!(2026-12-12 10:41 +7),
        expires_at: datetime!(2027-03-31 23:59 +7),
        revoked_at: None,
        channel: ConsentChannel::SelfService,
    }
}

fn decision() -> DecisionDto {
    DecisionDto {
        id: DecisionId(Uuid::from_u128(0xD)),
        outcome: DecisionOutcome::Approve,
        reason: "IDPoor Level 1 verified; BacII B; enrolled.".into(),
        decided_by_role: Role::Reviewer,
        decided_at: datetime!(2026-12-12 10:50 +7),
    }
}

fn application() -> ApplicationDto {
    let p = fixtures::sophea();
    ApplicationDto {
        id: app_id(),
        program_id: fixtures::moeys_program().id,
        program_name: fixtures::moeys_program().name,
        student_id: student(),
        status: ApplicationStatus::UnderReview,
        declaration: p.declaration,
        evidence: p.evidence,
        consent: Some(consent()),
        latest_decision: None,
        info_request: None,
        created_at: datetime!(2026-12-12 10:40 +7),
        submitted_at: Some(datetime!(2026-12-12 10:43 +7)),
        updated_at: datetime!(2026-12-12 10:43 +7),
        version: 3,
    }
}

fn timeline_entry() -> TimelineEntry {
    let (to, event) = transition(
        ApplicationStatus::Draft,
        &Command::Submit,
        &Actor::Student(student()),
    )
    .unwrap();
    TimelineEntry {
        id: EventId(Uuid::from_u128(0xE)),
        at: datetime!(2026-12-12 10:43 +7),
        kind: event.kind,
        from: event.from,
        to,
        actor_role: event.actor.role(),
    }
}

#[test]
fn auth_dtos_round_trip() {
    round_trip(&StartCamDigiKeyRequest::default());
    let start: StartCamDigiKeyRequest = serde_json::from_value(json!({})).unwrap();
    assert_eq!(start.client, ClientKind::Web);
    round_trip(&StartCamDigiKeyResponse {
        authorize_url: "http://localhost:3001/oauth/authorize?state=s".into(),
        state: "s".into(),
    });
    round_trip(&CamDigiKeyCallbackQuery {
        code: "c".into(),
        state: "s".into(),
    });
    round_trip(&CommitteeLoginRequest {
        email: "reviewer@scholarlink.test".into(),
        password: "x".into(),
    });
    let session = SessionResponse {
        token: "t".into(),
        expires_at: datetime!(2026-12-12 18:00 +7),
        me: Me {
            id: student(),
            role: Role::Student,
            name: fixtures::sophea().name,
            email: None,
            province: Some(fixtures::sophea().province),
            preferred_lang: Lang::Km,
        },
    };
    let v = round_trip(&session);
    assert_eq!(v["me"]["role"], "student");
    assert_eq!(v["me"]["preferred_lang"], "km");
    assert_eq!(v["expires_at"], "2026-12-12T18:00:00+07:00");
    assert!(
        v["me"].get("personal_id").is_none(),
        "national id never leaves the server"
    );
}

#[test]
fn program_summary_flattens_the_programme() {
    let s = ProgramSummary {
        program: fixtures::moeys_program(),
        my_application: Some(MyApplicationRef {
            id: app_id(),
            status: ApplicationStatus::Draft,
        }),
    };
    let v = round_trip(&s);
    assert_eq!(v["code"], "MOEYS-2027");
    assert_eq!(v["deadline"], "2027-01-31");
    assert_eq!(v["criteria"]["min_bacii_grade"], "C");
    assert_eq!(
        v["required_records"],
        json!(["idpoor", "bacii", "enrollment"])
    );
    assert_eq!(v["my_application"]["status"], "draft");
    round_trip(&ListResponse::new(vec![s]));
}

#[test]
fn application_dtos_round_trip() {
    round_trip(&CreateApplicationRequest {
        program_id: ProgramId(Uuid::from_u128(1)),
        declaration: fixtures::dara().declaration,
    });
    let minimal: CreateApplicationRequest =
        serde_json::from_value(json!({ "program_id": Uuid::from_u128(1) })).unwrap();
    assert!(!minimal.declaration.low_income_household);
    round_trip(&UpdateApplicationRequest::default());
    round_trip(&GrantConsentRequest {
        records: RecordKind::ALL.to_vec(),
    });
    round_trip(&VerifyResponse {
        application_id: app_id(),
        requested: RecordKind::ALL.to_vec(),
    });
    round_trip(&ProvideInfoRequest { note: None });

    let v = round_trip(&application());
    assert_eq!(v["status"], "under_review");
    assert_eq!(v["evidence"]["idpoor"]["state"], "verified");
    assert_eq!(v["evidence"]["idpoor"]["data"]["level"], "level1");
    assert_eq!(
        v["evidence"]["idpoor"]["source"]["service"],
        "CAMDX-DEV/GOV/MOP/IDPOOR/household-status"
    );
    assert_eq!(v["consent"]["channel"]["kind"], "self");
    assert_eq!(v["consent"]["purpose"]["kind"], "scholarship_application");

    let mut decided = application();
    decided.status = ApplicationStatus::Approved;
    decided.latest_decision = Some(decision());
    let v = round_trip(&decided);
    assert_eq!(v["latest_decision"]["outcome"], "approve");

    let v = round_trip(&timeline_entry());
    assert_eq!(v["kind"]["type"], "submitted");
    assert_eq!(v["from"], "draft");
    assert_eq!(v["to"], "submitted");
    assert_eq!(v["actor_role"], "student");
}

#[test]
fn access_log_round_trips_and_labels() {
    let fetch = AccessLogEntry {
        id: domain::AccessLogId(Uuid::from_u128(1)),
        at: datetime!(2026-12-12 10:42 +7),
        application_id: app_id(),
        accessor_role: Role::System,
        action: AccessAction::CamdxFetch {
            record: RecordKind::IdPoor,
            xroad_id: Some("0193b8f4-1111".into()),
            outcome: domain::LookupState::Verified,
        },
        consent_id: Some(consent().id),
    };
    let v = round_trip(&fetch);
    assert_eq!(v["action"]["type"], "camdx_fetch");
    assert_eq!(fetch.action.label(), MsgKey::AccessFetchIdPoor);
    let view = AccessLogEntry {
        accessor_role: Role::Reviewer,
        action: AccessAction::CommitteeView,
        consent_id: None,
        ..fetch
    };
    round_trip(&view);
    assert_eq!(view.action.label(), MsgKey::AccessCommitteeView);
}

#[test]
fn review_dtos_round_trip() {
    let q: QueueQuery = serde_json::from_value(json!({
        "status": "under_review",
        "flag": "self_declared_low_income_not_in_idpoor",
        "sort": "priority",
        "q": "Dara"
    }))
    .unwrap();
    assert_eq!(q.flag, Some(FlagKind::SelfDeclaredLowIncomeButNotInIdPoor));
    round_trip(&q);
    round_trip(&QueueQuery::default());

    let dara = fixtures::dara();
    let eval = evaluate(
        &fixtures::moeys_program(),
        &dara.declaration,
        &dara.evidence,
        fixtures::TODAY,
    );
    let item = QueueItem {
        id: app_id(),
        student_name: dara.name.clone(),
        province: Some(dara.province.clone()),
        program_id: fixtures::moeys_program().id,
        program_code: "MOEYS-2027".into(),
        status: ApplicationStatus::UnderReview,
        priority: eval.priority,
        flags: eval.flags.clone(),
        records: RecordStates::from(&dara.evidence),
        submitted_at: Some(datetime!(2026-12-12 09:15 +7)),
    };
    let v = round_trip(&item);
    assert_eq!(
        v["flags"],
        json!([{ "type": "self_declared_low_income_not_in_idpoor" }])
    );
    assert_eq!(v["records"]["idpoor"], "not_found");
    assert_eq!(v["priority"], "standard");
    round_trip(&QueuePage {
        items: vec![item],
        total: 1,
        next_cursor: None,
    });

    let detail = ReviewDetail {
        application: application(),
        student: StudentProfile {
            id: student(),
            name: fixtures::sophea().name,
            dob: Some(time::macros::date!(2008 - 04 - 14)),
            gender: Some(Gender::Female),
            province: Some(fixtures::sophea().province),
            personal_id_masked: Some("•••• 4512".into()),
        },
        evaluation: eval,
        timeline: vec![timeline_entry()],
        decisions: vec![decision()],
    };
    let v = round_trip(&detail);
    assert_eq!(v["student"]["dob"], "2008-04-14");
    assert_eq!(v["evaluation"]["checks"][0]["rule"], "idpoor_status");
    assert_eq!(v["evaluation"]["checks"][0]["outcome"], "needs_human");
    assert_eq!(
        v["evaluation"]["checks"][0]["explain"],
        "explain_id_poor_not_found"
    );

    let req = DecisionRequest {
        action: ReviewAction::Reject,
        reason: "Not in IDPoor; no other evidence of need.".into(),
        expected_version: Some(3),
    };
    let v = round_trip(&req);
    assert_eq!(v["action"], "reject");
}

#[test]
fn review_actions_map_to_state_machine_commands() {
    let reviewer = Actor::Reviewer(UserId(Uuid::from_u128(9)));
    for action in ReviewAction::ALL {
        let cmd = action.to_command("Reason".into());
        let (to, _) = transition(ApplicationStatus::UnderReview, &cmd, &reviewer).unwrap();
        let expected = match action {
            ReviewAction::Approve => ApplicationStatus::Approved,
            ReviewAction::Waitlist => ApplicationStatus::Waitlisted,
            ReviewAction::Reject => ApplicationStatus::Rejected,
            ReviewAction::RequestInfo => ApplicationStatus::NeedsInfo,
        };
        assert_eq!(to, expected, "{action:?}");
    }
}

#[test]
fn server_events_are_tagged_and_named() {
    let vichea = fixtures::vichea();
    let unavailable = ServerEvent::RecordResolved {
        application_id: app_id(),
        result: RecordLookup::IdPoor(vichea.evidence.idpoor.clone()),
    };
    let v = round_trip(&unavailable);
    assert_eq!(unavailable.name(), "record_resolved");
    assert_eq!(v["type"], "record_resolved");
    assert_eq!(v["result"]["record"], "idpoor");
    assert_eq!(v["result"]["lookup"]["state"], "unavailable");
    assert_eq!(v["result"]["lookup"]["reason"], "timeout");
    assert_eq!(v["result"]["lookup"]["retry_after_secs"], 5);

    let exam = ServerEvent::RecordResolved {
        application_id: app_id(),
        result: RecordLookup::BacII(vichea.evidence.exam.clone()),
    };
    let v = round_trip(&exam);
    assert_eq!(v["result"]["record"], "bacii");
    assert_eq!(v["result"]["lookup"]["data"]["grade"], "B");

    let status = ServerEvent::StatusChanged {
        application_id: app_id(),
        status: ApplicationStatus::Submitted,
        entry: timeline_entry(),
    };
    assert_eq!(round_trip(&status)["type"], "status_changed");

    let decided = ServerEvent::DecisionMade {
        application_id: app_id(),
        decision: decision(),
    };
    assert_eq!(decided.name(), "decision_made");
    assert_eq!(decided.application_id(), app_id());
    round_trip(&decided);

    let eval = ServerEvent::EvaluationUpdated {
        application_id: app_id(),
        priority: domain::PriorityBand::High,
        flags: vec![],
    };
    assert_eq!(round_trip(&eval)["priority"], "high");
}

#[test]
fn record_lookup_reports_record_and_state() {
    let p = fixtures::sokha();
    let l = RecordLookup::Enrollment(p.evidence.enrollment);
    assert_eq!(l.record(), RecordKind::Enrollment);
    assert_eq!(l.state(), domain::LookupState::Verified);
}

#[test]
fn ops_dtos_round_trip() {
    round_trip(&HealthResponse {
        ok: true,
        version: "0.1.0".into(),
    });
    round_trip(&ReadyResponse {
        ready: false,
        checks: vec![ReadyCheck {
            name: "camdx".into(),
            ok: false,
            detail: Some("timeout".into()),
        }],
    });
}

#[test]
fn errors_have_codes_statuses_and_message_keys() {
    let e = ApiError::new(ErrorCode::ConsentRequired);
    let v = serde_json::to_value(&e).unwrap();
    assert_eq!(
        v,
        json!({ "code": "consent_required", "message_key": "error_consent_required" })
    );
    assert_eq!(e.http_status(), 428);

    let e: ApiError = TransitionError::ReasonRequired.into();
    assert_eq!(e.code, ErrorCode::ReasonRequired);
    assert_eq!(e.http_status(), 422);

    let e: ApiError = TransitionError::NotAllowed {
        from: ApplicationStatus::Approved,
        command: domain::CommandKind::Decide,
    }
    .into();
    assert_eq!(e.http_status(), 409);
    assert_eq!(e.details.unwrap()["from"], "approved");

    let e: ApiError = TransitionError::Forbidden {
        role: Role::Student,
        command: domain::CommandKind::Decide,
    }
    .into();
    assert_eq!(e.http_status(), 403);

    let e: ApiError = TransitionError::ReasonTooLong.into();
    assert_eq!(e.code, ErrorCode::Validation);
    assert_eq!(
        e.details.unwrap()["fields"][0]["message_key"],
        "error_reason_too_long"
    );

    let e: ApiError = ConsentError::Revoked.into();
    assert_eq!(e.code, ErrorCode::ConsentInactive);
    let e: ApiError = ConsentError::RecordNotCovered.into();
    assert_eq!(e.code, ErrorCode::ConsentRequired);

    let codes = [
        ErrorCode::Unauthorized,
        ErrorCode::Forbidden,
        ErrorCode::NotFound,
        ErrorCode::Validation,
        ErrorCode::InvalidCredentials,
        ErrorCode::ConsentRequired,
        ErrorCode::ConsentInactive,
        ErrorCode::TransitionNotAllowed,
        ErrorCode::ReasonRequired,
        ErrorCode::Conflict,
        ErrorCode::DeadlinePassed,
        ErrorCode::AlreadyApplied,
        ErrorCode::RateLimited,
        ErrorCode::ServiceUnavailable,
        ErrorCode::Internal,
    ];
    for code in codes {
        let e = ApiError::new(code);
        assert!((400..600).contains(&e.http_status()), "{code:?}");
        let back: ApiError = serde_json::from_value(serde_json::to_value(&e).unwrap()).unwrap();
        assert_eq!(back, e);
    }
}

#[test]
fn timeline_event_kinds_cover_non_transition_facts() {
    let fact = domain::Event::fact(
        EventKind::ConsentGranted {
            records: RecordKind::ALL.to_vec(),
        },
        ApplicationStatus::Draft,
        Actor::Student(student()),
    );
    assert_eq!(fact.from, fact.to);
    let v = serde_json::to_value(&fact.kind).unwrap();
    assert_eq!(v["type"], "consent_granted");
}
