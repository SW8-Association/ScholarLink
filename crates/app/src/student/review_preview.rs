//! Committee fixtures backed by the same tab-local student store as the demo.

use dioxus::prelude::*;
use domain::fixtures;
use domain::{
    AccessLogId, Actor, ApplicationId, ApplicationStatus, DecisionId, EventId, EventKind, Role,
    UserId, evaluate, transition,
};
use shared::{
    AccessAction, AccessLogEntry, ApiError, ApplicationDto, DecisionDto, DecisionRequest,
    ErrorCode, QueueItem, ReviewDetail, StudentProfile, TimelineEntry,
};
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

use super::store::STORE;
use super::stub::{next_uuid, now};
use crate::Route;

const DARA_ID: ApplicationId = ApplicationId(Uuid::from_u128(0xD2));
const REVIEWER: Actor = Actor::Reviewer(UserId(Uuid::from_u128(0xC1)));
static DARA: GlobalSignal<ReviewDetail> = Signal::global(seed_dara);

pub fn student_route() -> Route {
    let store = STORE.read();
    if let Some(application) = store.applications.first() {
        return Route::ApplicationPage { id: application.id };
    }
    if store.me.is_some() {
        return Route::Scholarships {};
    }
    Route::Welcome {
        persona: String::new(),
    }
}

pub fn queue() -> Vec<QueueItem> {
    let store = STORE.read();
    let mut items = vec![];
    if let Some(student) = &store.me {
        for app in store
            .applications
            .iter()
            .filter(|app| reviewable(app.status))
        {
            let detail = make_detail(
                app.clone(),
                StudentProfile {
                    id: student.id,
                    name: student.name.clone(),
                    province: student.province.clone(),
                    dob: None,
                    gender: None,
                    personal_id_masked: None,
                },
                store.timeline(app.id).to_vec(),
            );
            items.push(queue_item(detail));
        }
    }
    let dara = DARA.read();
    // Prefer the signed-in Dara’s own case when the student demo uses that persona.
    if store
        .me
        .as_ref()
        .is_none_or(|me| me.name != dara.student.name)
    {
        items.push(queue_item(dara.clone()));
    }
    items
}

pub fn detail(id: ApplicationId) -> Option<ReviewDetail> {
    if id == DARA_ID {
        return Some(DARA.read().clone());
    }
    let store = STORE.read();
    let student = store.me.as_ref()?;
    let app = store.application(id)?;
    reviewable(app.status).then(|| {
        make_detail(
            app.clone(),
            StudentProfile {
                id: student.id,
                name: student.name.clone(),
                province: student.province.clone(),
                dob: None,
                gender: None,
                personal_id_masked: None,
            },
            store.timeline(id).to_vec(),
        )
    })
}

pub fn record_open(id: ApplicationId) {
    let mut store = STORE.write();
    if store
        .application(id)
        .is_some_and(|app| reviewable(app.status))
    {
        store.access_log.insert(
            0,
            AccessLogEntry {
                id: AccessLogId(next_uuid()),
                at: now(),
                application_id: id,
                accessor_role: Role::Reviewer,
                action: AccessAction::CommitteeView,
                consent_id: None,
            },
        );
    }
}

pub fn decide(id: ApplicationId, request: DecisionRequest) -> Result<(), ApiError> {
    let at = now();
    let entry_id = EventId(next_uuid());
    let decision_id = DecisionId(next_uuid());
    if id == DARA_ID {
        let mut detail = DARA.write();
        let entry = apply_decision(&mut detail.application, request, at, entry_id, decision_id)?;
        if let Some(decision) = &detail.application.latest_decision {
            let decision = decision.clone();
            detail.decisions.push(decision);
        }
        detail.timeline.push(entry);
    } else {
        let mut store = STORE.write();
        let app = store
            .application_mut(id)
            .ok_or_else(|| ApiError::new(ErrorCode::NotFound))?;
        let entry = apply_decision(app, request, at, entry_id, decision_id)?;
        store.timelines.entry(id).or_default().push(entry);
    }
    Ok(())
}

fn apply_decision(
    app: &mut ApplicationDto,
    request: DecisionRequest,
    at: OffsetDateTime,
    entry_id: EventId,
    decision_id: DecisionId,
) -> Result<TimelineEntry, ApiError> {
    if request.expected_version != Some(app.version) {
        return Err(ApiError::new(ErrorCode::Conflict));
    }
    let (status, event) = transition(
        app.status,
        &request.action.to_command(request.reason),
        &REVIEWER,
    )?;
    match &event.kind {
        EventKind::Decided { outcome, reason } => {
            app.latest_decision = Some(DecisionDto {
                id: decision_id,
                outcome: *outcome,
                reason: reason.clone(),
                decided_by_role: Role::Reviewer,
                decided_at: at,
            });
        }
        EventKind::InfoRequested { reason } => app.info_request = Some(reason.clone()),
        _ => {}
    }
    app.status = status;
    app.version += 1;
    app.updated_at = at;
    Ok(TimelineEntry {
        id: entry_id,
        at,
        kind: event.kind,
        from: event.from,
        to: event.to,
        actor_role: Role::Reviewer,
    })
}

fn reviewable(status: ApplicationStatus) -> bool {
    !matches!(
        status,
        ApplicationStatus::Draft
            | ApplicationStatus::Submitted
            | ApplicationStatus::Verifying
            | ApplicationStatus::Withdrawn
    )
}

fn make_detail(
    app: ApplicationDto,
    student: StudentProfile,
    timeline: Vec<TimelineEntry>,
) -> ReviewDetail {
    let evaluation = evaluate(
        &fixtures::moeys_program(),
        &app.declaration,
        &app.evidence,
        fixtures::TODAY,
    );
    let decisions = app.latest_decision.iter().cloned().collect();
    ReviewDetail {
        application: app,
        student,
        evaluation,
        timeline,
        decisions,
    }
}

fn queue_item(detail: ReviewDetail) -> QueueItem {
    let app = detail.application;
    QueueItem {
        id: app.id,
        student_name: detail.student.name,
        province: detail.student.province,
        program_id: app.program_id,
        program_code: fixtures::moeys_program().code,
        status: app.status,
        priority: detail.evaluation.priority,
        flags: detail.evaluation.flags,
        records: (&app.evidence).into(),
        submitted_at: app.submitted_at,
    }
}

fn seed_dara() -> ReviewDetail {
    let dara = fixtures::dara();
    let program = fixtures::moeys_program();
    let student_id = UserId(Uuid::from_u128(0xD1));
    let at = datetime!(2026-12-12 10:42 +07:00);
    make_detail(
        ApplicationDto {
            id: DARA_ID,
            student_id,
            program_id: program.id,
            program_name: program.name,
            status: ApplicationStatus::UnderReview,
            declaration: dara.declaration,
            evidence: dara.evidence,
            consent: None,
            latest_decision: None,
            info_request: None,
            created_at: at,
            submitted_at: Some(at),
            updated_at: at,
            version: 1,
        },
        StudentProfile {
            id: student_id,
            name: dara.name,
            province: Some(dara.province),
            dob: None,
            gender: None,
            personal_id_masked: None,
        },
        vec![TimelineEntry {
            id: EventId(Uuid::from_u128(0xD3)),
            at,
            kind: EventKind::VerificationCompleted,
            from: ApplicationStatus::Verifying,
            to: ApplicationStatus::UnderReview,
            actor_role: Role::System,
        }],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::ReviewAction;

    #[test]
    fn required_reason_and_version_checks_leave_the_application_unchanged() {
        let mut app = seed_dara().application;
        let original = app.clone();
        let at = app.updated_at;
        let entry_id = EventId(Uuid::nil());
        let decision_id = DecisionId(Uuid::nil());
        let mut request = DecisionRequest {
            action: ReviewAction::Approve,
            reason: "  ".to_owned(),
            expected_version: Some(app.version),
        };
        let missing_reason = apply_decision(&mut app, request.clone(), at, entry_id, decision_id);
        assert!(matches!(missing_reason, Err(error) if error.code == ErrorCode::ReasonRequired));
        assert_eq!(app, original);
        request.reason = "Evidence reviewed.".to_owned();
        let approval = apply_decision(&mut app, request.clone(), at, entry_id, decision_id);
        assert!(matches!(approval, Ok(entry) if entry.to == ApplicationStatus::Approved));
        assert_eq!(
            app.latest_decision.as_ref().map(|d| d.reason.as_str()),
            Some("Evidence reviewed.")
        );
        let stale = apply_decision(&mut app, request, at, entry_id, decision_id);
        assert!(matches!(stale, Err(error) if error.code == ErrorCode::Conflict));
        assert_eq!(app.version, original.version + 1);
    }
}
