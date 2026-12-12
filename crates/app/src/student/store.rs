//! The signed-in student's data, held in one global signal. Screens read it
//! reactively; [`Store::apply`] folds server events (SSE) into it, so a record
//! arriving or a status change re-renders every screen that shows it.

use std::collections::HashMap;

use dioxus::prelude::*;
use domain::{ApplicationId, ProgramId};
use shared::{AccessLogEntry, ApplicationDto, Me, RecordLookup, ServerEvent, TimelineEntry};

#[derive(Debug, Clone, Default)]
pub struct Store {
    pub me: Option<Me>,
    pub applications: Vec<ApplicationDto>,
    /// Oldest first, per application.
    pub timelines: HashMap<ApplicationId, Vec<TimelineEntry>>,
    /// Newest first.
    pub access_log: Vec<AccessLogEntry>,
}

pub static STORE: GlobalSignal<Store> = Signal::global(Store::default);

impl Store {
    pub fn application(&self, id: ApplicationId) -> Option<&ApplicationDto> {
        self.applications.iter().find(|a| a.id == id)
    }

    pub fn application_mut(&mut self, id: ApplicationId) -> Option<&mut ApplicationDto> {
        self.applications.iter_mut().find(|a| a.id == id)
    }

    pub fn application_for(&self, program: ProgramId) -> Option<&ApplicationDto> {
        self.applications.iter().find(|a| a.program_id == program)
    }

    pub fn timeline(&self, id: ApplicationId) -> &[TimelineEntry] {
        self.timelines.get(&id).map_or(&[], Vec::as_slice)
    }

    /// Folds one server event into the store. Events for unknown
    /// applications are ignored; a repeated timeline entry is kept once.
    pub fn apply(&mut self, event: ServerEvent) {
        let id = event.application_id();
        let Some(app) = self.applications.iter_mut().find(|a| a.id == id) else {
            return;
        };
        match event {
            ServerEvent::RecordResolved { result, .. } => match result {
                RecordLookup::IdPoor(l) => app.evidence.idpoor = l,
                RecordLookup::BacII(l) => app.evidence.exam = l,
                RecordLookup::Enrollment(l) => app.evidence.enrollment = l,
            },
            ServerEvent::StatusChanged { status, entry, .. } => {
                app.status = status;
                app.updated_at = entry.at;
                let timeline = self.timelines.entry(id).or_default();
                if !timeline.iter().any(|e| e.id == entry.id) {
                    timeline.push(entry);
                }
            }
            ServerEvent::DecisionMade { decision, .. } => app.latest_decision = Some(decision),
            ServerEvent::EvaluationUpdated { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::fixtures::{self, sophea};
    use domain::{
        ApplicationStatus, Declaration, EventId, EventKind, Evidence, LookupState, RecordKind,
        Role, UserId,
    };
    use time::macros::datetime;
    use uuid::Uuid;

    fn store_with_draft() -> (Store, ApplicationId) {
        let id = ApplicationId(Uuid::from_u128(7));
        let program = fixtures::moeys_program();
        let at = datetime!(2026-12-12 10:00 +7);
        let app = ApplicationDto {
            id,
            program_id: program.id,
            program_name: program.name,
            student_id: UserId(Uuid::from_u128(1)),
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
        };
        let store = Store {
            applications: vec![app],
            ..Store::default()
        };
        (store, id)
    }

    #[test]
    fn record_resolved_fills_only_that_record() {
        let (mut store, id) = store_with_draft();
        store.apply(ServerEvent::RecordResolved {
            application_id: id,
            result: RecordLookup::BacII(sophea().evidence.exam),
        });
        let ev = &store.application(id).map(|a| a.evidence.clone()).unwrap();
        assert_eq!(ev.state_of(RecordKind::BacII), LookupState::Verified);
        assert_eq!(ev.state_of(RecordKind::IdPoor), LookupState::Pending);
    }

    #[test]
    fn status_change_updates_status_and_appends_entry_once() {
        let (mut store, id) = store_with_draft();
        let entry = TimelineEntry {
            id: EventId(Uuid::from_u128(9)),
            at: datetime!(2026-12-12 10:05 +7),
            kind: EventKind::Submitted,
            from: ApplicationStatus::Draft,
            to: ApplicationStatus::Submitted,
            actor_role: Role::Student,
        };
        let event = ServerEvent::StatusChanged {
            application_id: id,
            status: ApplicationStatus::Submitted,
            entry,
        };
        store.apply(event.clone());
        store.apply(event);
        assert_eq!(
            store.application(id).map(|a| a.status),
            Some(ApplicationStatus::Submitted)
        );
        assert_eq!(store.timeline(id).len(), 1);
    }

    #[test]
    fn events_for_unknown_applications_are_ignored() {
        let (mut store, _) = store_with_draft();
        store.apply(ServerEvent::RecordResolved {
            application_id: ApplicationId(Uuid::from_u128(99)),
            result: RecordLookup::BacII(sophea().evidence.exam),
        });
        assert!(store.timelines.is_empty());
    }
}
