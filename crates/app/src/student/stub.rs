//! shortcut: an in-browser stand-in for the `/api/v1` student routes and the
//! SSE stream, built on the domain fixtures and the real state machine, so the
//! student flow runs before Laptop 2's API lands. State lives in memory, so a
//! reload signs out. Upgrade at the integration check: call `api_client` with
//! the same function names, feed SSE events to `Store::apply`, delete this file.

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use domain::fixtures::{self, Persona};
use domain::{
    Actor, ApplicationId, ApplicationStatus, Command, Consent, ConsentChannel, ConsentId,
    Declaration, EventId, EventKind, Evidence, Lang, Lookup, ProgramId, Purpose, RecordKind, Role,
    UserId,
};
use shared::{
    AccessAction, AccessLogEntry, ApiError, ApplicationDto, ErrorCode, GrantConsentRequest, Me,
    ProgramSummary, RecordLookup, ServerEvent, TimelineEntry,
};
use time::OffsetDateTime;
use uuid::Uuid;

use super::store::STORE;

static PERSONA: GlobalSignal<Option<Persona>> = Signal::global(|| None);
static SEQ: GlobalSignal<u128> = Signal::global(|| 0);

pub(super) fn next_uuid() -> Uuid {
    *SEQ.write() += 1;
    Uuid::from_u128(0x0193_b8f4_5000_7000_8000_0000_0000_0000 + *SEQ.peek())
}

pub fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc().to_offset(domain::i18n::ICT)
}

/// Network-like latency. `eval` works on web and in the mobile webview alike.
async fn sleep(ms: u32) {
    let _ = document::eval(&format!(
        "await new Promise(r => setTimeout(r, {ms})); return 0;"
    ))
    .await;
}

fn err(code: ErrorCode) -> ApiError {
    ApiError::new(code)
}

fn me() -> Result<Me, ApiError> {
    STORE
        .peek()
        .me
        .clone()
        .ok_or_else(|| err(ErrorCode::Unauthorized))
}

/// `GET /auth/camdigikey/callback`: here the persona key stands in for the
/// CamDigiKey code. Unknown keys sign in as Sophea, the demo's hero.
pub async fn sign_in(persona_key: &str) -> Result<Me, ApiError> {
    sleep(500).await;
    let persona = fixtures::personas()
        .into_iter()
        .find(|p| p.key == persona_key)
        .unwrap_or_else(fixtures::sophea);
    let me = Me {
        id: UserId(next_uuid()),
        role: Role::Student,
        name: persona.name.clone(),
        email: None,
        province: Some(persona.province.clone()),
        preferred_lang: Lang::Km,
    };
    *PERSONA.write() = Some(persona);
    *STORE.write() = super::store::Store {
        me: Some(me.clone()),
        ..Default::default()
    };
    Ok(me)
}

pub fn sign_out() {
    *PERSONA.write() = None;
    *STORE.write() = super::store::Store::default();
}

/// `GET /programs`
pub async fn programs() -> Result<Vec<ProgramSummary>, ApiError> {
    me()?;
    sleep(350).await;
    Ok(vec![summary(fixtures::moeys_program().id)?])
}

/// `GET /programs/{id}`
pub async fn program(id: ProgramId) -> Result<ProgramSummary, ApiError> {
    me()?;
    sleep(250).await;
    summary(id)
}

fn summary(id: ProgramId) -> Result<ProgramSummary, ApiError> {
    let program = fixtures::moeys_program();
    if program.id != id {
        return Err(err(ErrorCode::NotFound));
    }
    let my_application = STORE
        .peek()
        .application_for(id)
        .map(|a| shared::MyApplicationRef {
            id: a.id,
            status: a.status,
        });
    Ok(ProgramSummary {
        program,
        my_application,
    })
}

/// `GET /applications/{id}` and its timeline: the store already holds them.
pub async fn application(id: ApplicationId) -> Result<(), ApiError> {
    me()?;
    sleep(250).await;
    STORE
        .peek()
        .application(id)
        .map(|_| ())
        .ok_or_else(|| err(ErrorCode::NotFound))
}

/// `GET /me/access-log`: the store already holds it.
pub async fn access_log() -> Result<(), ApiError> {
    me()?;
    sleep(300).await;
    Ok(())
}

fn push_fact(id: ApplicationId, kind: EventKind, actor_role: Role) {
    let mut store = STORE.write();
    let Some(status) = store.application(id).map(|a| a.status) else {
        return;
    };
    let entry = TimelineEntry {
        id: EventId(next_uuid()),
        at: now(),
        kind,
        from: status,
        to: status,
        actor_role,
    };
    store.timelines.entry(id).or_default().push(entry);
}

fn step(id: ApplicationId, command: &Command, actor: &Actor) -> Result<(), ApiError> {
    let from = STORE
        .peek()
        .application(id)
        .map(|a| a.status)
        .ok_or_else(|| err(ErrorCode::NotFound))?;
    let (status, event) = domain::transition(from, command, actor)
        .map_err(|_| err(ErrorCode::TransitionNotAllowed))?;
    let entry = TimelineEntry {
        id: EventId(next_uuid()),
        at: now(),
        kind: event.kind,
        from: event.from,
        to: event.to,
        actor_role: actor.role(),
    };
    STORE.write().apply(ServerEvent::StatusChanged {
        application_id: id,
        status,
        entry,
    });
    Ok(())
}

/// `POST /applications`. Returns the existing one if the student already applied.
pub async fn create_application(program_id: ProgramId) -> Result<ApplicationId, ApiError> {
    let me = me()?;
    sleep(400).await;
    if let Some(existing) = STORE.peek().application_for(program_id) {
        return Ok(existing.id);
    }
    let program = summary(program_id)?.program;
    let at = now();
    let id = ApplicationId(next_uuid());
    STORE.write().applications.push(ApplicationDto {
        id,
        program_id,
        program_name: program.name,
        student_id: me.id,
        status: ApplicationStatus::Draft,
        declaration: Declaration::default(),
        evidence: Evidence::pending(),
        consent: None,
        latest_decision: None,
        info_request: None,
        created_at: at,
        submitted_at: None,
        updated_at: at,
        version: 1,
    });
    push_fact(id, EventKind::Created, Role::Student);
    Ok(id)
}

/// `POST /applications/{id}/consent`, then `POST /applications/{id}/verify`:
/// the records arrive one by one as `RecordResolved` events.
pub async fn consent_and_verify(
    id: ApplicationId,
    request: GrantConsentRequest,
) -> Result<(), ApiError> {
    let me = me()?;
    sleep(400).await;
    let program = fixtures::moeys_program();
    if !program
        .required_records
        .iter()
        .all(|kind| request.records.contains(kind))
    {
        return Err(err(ErrorCode::ConsentRequired));
    }
    let expires_at = program
        .consent_valid_until
        .with_time(time::macros::time!(23:59:59))
        .assume_offset(domain::i18n::ICT);
    let consent_id = {
        let mut store = STORE.write();
        let app = store
            .application_mut(id)
            .ok_or_else(|| err(ErrorCode::NotFound))?;
        if app.status != ApplicationStatus::Draft {
            return Err(err(ErrorCode::TransitionNotAllowed));
        }
        let granted_at = now();
        if app
            .consent
            .as_ref()
            .is_some_and(|consent| consent.is_active(granted_at))
        {
            return Ok(());
        }
        let consent_id = ConsentId(next_uuid());
        app.consent = Some(Consent {
            id: consent_id,
            application_id: id,
            student_id: me.id,
            records: program.required_records.clone(),
            purpose: Purpose::ScholarshipApplication {
                program_id: program.id,
            },
            granted_at,
            expires_at,
            revoked_at: None,
            channel: ConsentChannel::SelfService,
        });
        app.evidence = Evidence::pending();
        consent_id
    };
    push_fact(
        id,
        EventKind::ConsentGranted {
            records: program.required_records,
        },
        Role::Student,
    );
    spawn_forever(fetch_records(id, consent_id));
    Ok(())
}

/// The answer as of now: a fresh fetch time on definite answers.
fn stamp<T>(l: Lookup<T>, at: OffsetDateTime) -> Lookup<T> {
    match l {
        Lookup::Verified {
            data,
            source,
            xroad_id,
            ..
        } => Lookup::Verified {
            data,
            source,
            fetched_at: at,
            xroad_id,
        },
        Lookup::NotFound {
            source, xroad_id, ..
        } => Lookup::NotFound {
            source,
            fetched_at: at,
            xroad_id,
        },
        other => other,
    }
}

/// The persona's answer for `record`. On a retry, Vichea's IDPoor service has recovered.
fn answer(record: RecordKind, retry: bool) -> Option<RecordLookup> {
    let persona = PERSONA.peek().clone()?;
    let ev = if retry && persona.key == "vichea" {
        fixtures::vichea_recovered().evidence
    } else {
        persona.evidence
    };
    let at = now();
    Some(match record {
        RecordKind::IdPoor => RecordLookup::IdPoor(stamp(ev.idpoor, at)),
        RecordKind::BacII => RecordLookup::BacII(stamp(ev.exam, at)),
        RecordKind::Enrollment => RecordLookup::Enrollment(stamp(ev.enrollment, at)),
    })
}

fn consent_active(id: ApplicationId, consent_id: ConsentId) -> bool {
    let store = STORE.peek();
    store
        .application(id)
        .and_then(|app| app.consent.as_ref())
        .is_some_and(|consent| consent.id == consent_id && consent.is_active(now()))
}

fn resolve(id: ApplicationId, consent_id: ConsentId, result: RecordLookup) {
    let record = result.record();
    let outcome = result.state();
    let xroad_id = match &result {
        RecordLookup::IdPoor(l) => l.xroad_id(),
        RecordLookup::BacII(l) => l.xroad_id(),
        RecordLookup::Enrollment(l) => l.xroad_id(),
    }
    .map(str::to_owned);
    let settled = outcome != domain::LookupState::Unavailable;
    {
        let mut store = STORE.write();
        store.apply(ServerEvent::RecordResolved {
            application_id: id,
            result,
        });
        store.access_log.insert(
            0,
            AccessLogEntry {
                id: domain::AccessLogId(next_uuid()),
                at: now(),
                application_id: id,
                accessor_role: Role::System,
                action: AccessAction::CamdxFetch {
                    record,
                    xroad_id,
                    outcome,
                },
                consent_id: Some(consent_id),
            },
        );
    }
    if settled {
        push_fact(id, EventKind::RecordResolved { record }, Role::System);
    }
}

async fn fetch_records(id: ApplicationId, consent_id: ConsentId) {
    for (record, delay) in [
        (RecordKind::IdPoor, 900),
        (RecordKind::BacII, 700),
        (RecordKind::Enrollment, 800),
    ] {
        sleep(delay).await;
        if !consent_active(id, consent_id) {
            return;
        }
        if let Some(result) = answer(record, false) {
            resolve(id, consent_id, result);
        }
    }
    // A ministry service was down: retry when it said to, then hand over.
    loop {
        let retry = STORE
            .peek()
            .application(id)
            .and_then(|a| match a.evidence.idpoor {
                Lookup::Unavailable {
                    retry_after_secs, ..
                } => Some(retry_after_secs.unwrap_or(5)),
                _ => None,
            });
        let Some(secs) = retry else { break };
        sleep(secs * 1000).await;
        if !consent_active(id, consent_id) {
            return;
        }
        if let Some(result) = answer(RecordKind::IdPoor, true) {
            resolve(id, consent_id, result);
        }
    }
    settle(id);
}

/// `Verifying` → `UnderReview` once every record has a definite answer.
fn settle(id: ApplicationId) {
    let (status, settled, unsettled) = match STORE.peek().application(id) {
        Some(a) => (a.status, a.evidence.is_settled(), a.evidence.unsettled()),
        None => return,
    };
    if status != ApplicationStatus::Verifying {
        return;
    }
    let command = if settled {
        Command::RecordsSettled
    } else {
        Command::VerificationDeferred {
            records: unsettled,
            retry_after_secs: Some(5),
        }
    };
    let _ = step(id, &command, &Actor::System);
}

/// `POST /applications/{id}/submit` with the student's declaration.
pub async fn submit(id: ApplicationId, declaration: Declaration) -> Result<(), ApiError> {
    let me = me()?;
    sleep(500).await;
    {
        let mut store = STORE.write();
        let app = store
            .application_mut(id)
            .ok_or_else(|| err(ErrorCode::NotFound))?;
        let actor = Actor::Student(me.id);
        let (status, event) = domain::transition(app.status, &Command::Submit, &actor)?;
        let at = now();
        if !app
            .consent
            .as_ref()
            .is_some_and(|consent| consent.is_active(at))
        {
            return Err(err(ErrorCode::ConsentRequired));
        }
        app.declaration = declaration;
        app.submitted_at = Some(at);
        app.version += 1;
        let entry = TimelineEntry {
            id: EventId(next_uuid()),
            at,
            kind: event.kind,
            from: event.from,
            to: status,
            actor_role: actor.role(),
        };
        store.apply(ServerEvent::StatusChanged {
            application_id: id,
            status,
            entry,
        });
    }
    spawn_forever(async move {
        sleep(900).await;
        if step(id, &Command::BeginVerification, &Actor::System).is_ok() {
            sleep(1100).await;
            settle(id);
        }
    });
    Ok(())
}

/// `POST /consents/{id}/revoke`
pub async fn revoke_consent(id: ConsentId) -> Result<(), ApiError> {
    me()?;
    sleep(400).await;
    let app_id = {
        let mut store = STORE.write();
        let app = store
            .applications
            .iter_mut()
            .find(|a| a.consent.as_ref().is_some_and(|c| c.id == id))
            .ok_or_else(|| err(ErrorCode::NotFound))?;
        if let Some(consent) = app.consent.as_mut().filter(|c| c.revoked_at.is_none()) {
            consent.revoked_at = Some(now());
        }
        app.id
    };
    push_fact(app_id, EventKind::ConsentRevoked, Role::Student);
    Ok(())
}
