//! The student's application: status, the committee's decision, records and
//! the timeline. Updates live as events arrive.

use dioxus::prelude::*;
use domain::{ApplicationId, ApplicationStatus, DecisionOutcome, MsgKey};

use super::store::STORE;
use super::{LoadError, ScreenSkeleton, StudentNav, Tab, stub};
use crate::components::{
    Button, ButtonVariant, RecordRow, RecordsLive, StatusBadge, Timeline, TimelineItem, Tone,
    record_views,
};
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

#[component]
pub fn ApplicationPage(id: ApplicationId) -> Element {
    let mut load = use_resource(move || stub::application(id));
    let body = match &*load.read() {
        None => rsx! { ScreenSkeleton {} },
        Some(Err(e)) => {
            rsx! { LoadError { message: e.message_key, on_retry: move |()| load.restart() } }
        }
        Some(Ok(())) => rsx! { ApplicationBody { id } },
    };
    rsx! {
        StudentNav { current: Tab::Scholarships }
        main { class: "student-main stack stack-lg", id: "content", {body} }
    }
}

#[component]
fn ApplicationBody(id: ApplicationId) -> Element {
    let lang = use_lang()();
    let store = STORE.read();
    let Some(app) = store.application(id) else {
        return rsx! {};
    };
    let today = stub::now().date();
    let timeline: Vec<TimelineItem> = store.timeline(id).iter().map(TimelineItem::from).collect();
    let status_label = tr(lang, app.status.label());
    let note = match app.status {
        ApplicationStatus::Submitted | ApplicationStatus::Verifying => {
            Some((Icon::Hourglass, MsgKey::StatusVerifyingNote))
        }
        ApplicationStatus::UnderReview => Some((Icon::Clock, MsgKey::StatusUnderReviewNote)),
        _ => None,
    };
    rsx! {
        RecordsLive { message: status_label.to_owned() }
        div { class: "stack stack-sm",
            p { class: "caption", {app.program_name.get(lang)} }
            h1 { class: "page-title", {tr(lang, MsgKey::ApplicationYours)} }
            div { class: "cluster",
                StatusBadge { status: app.status }
                if let Some(at) = app.submitted_at {
                    span { class: "caption tabular",
                        {domain::tf(lang, MsgKey::StatusSubmittedOn, &[("date", &domain::format_date(lang, at.date()))])}
                    }
                }
            }
        }
        if let Some((icon, key)) = note {
            div { class: "banner tone-info",
                Ico { icon }
                p { {tr(lang, key)} }
            }
        }
        if let Some(decision) = &app.latest_decision {
            {
                let tone = match decision.outcome {
                    DecisionOutcome::Approve => Tone::Success,
                    DecisionOutcome::Waitlist => Tone::Neutral,
                    DecisionOutcome::Reject => Tone::Danger,
                };
                rsx! {
                    section { class: "decision-note", "data-tone": tone.name(),
                        h2 { class: "section-title", {tr(lang, MsgKey::DecisionReasonTitle)} }
                        p { "{decision.reason}" }
                    }
                }
            }
        }
        if app.status == ApplicationStatus::Draft {
            Button {
                variant: ButtonVariant::Primary, icon_end: Icon::ChevronRight,
                onclick: move |_| {
                    navigator().push(super::programs::resume_route(id));
                },
                {tr(lang, MsgKey::ApplicationContinue)}
            }
        }
        section { class: "stack stack-sm",
            h2 { class: "section-title", {tr(lang, MsgKey::RecordsTitle)} }
            ul { class: "records",
                for (record, view) in record_views(lang, &app.evidence, today) {
                    RecordRow { key: "{record:?}", record, view, compact: true, explain: false }
                }
            }
        }
        section { class: "stack",
            h2 { class: "section-title", {tr(lang, MsgKey::TimelineTitle)} }
            Timeline { items: timeline }
        }
    }
}
