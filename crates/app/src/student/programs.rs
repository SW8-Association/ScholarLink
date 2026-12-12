//! The scholarship list and one scholarship's detail.

use dioxus::prelude::*;
use domain::{ApplicationStatus, MsgKey, ProgramId};
use shared::ProgramSummary;

use super::store::STORE;
use super::{BackLink, LoadError, ScreenSkeleton, StudentNav, Tab, stub};
use crate::Route;
use crate::components::{Button, ButtonVariant, EmptyState, StatusBadge, Toast, Tone};
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

#[component]
pub fn Scholarships() -> Element {
    let lang = use_lang()();
    let mut programs = use_resource(stub::programs);
    let body = match &*programs.read() {
        None => rsx! { ScreenSkeleton { blocks: 1 } },
        Some(Err(e)) => {
            rsx! { LoadError { message: e.message_key, on_retry: move |()| programs.restart() } }
        }
        Some(Ok(list)) if list.is_empty() => rsx! {
            EmptyState {
                icon: Icon::Inbox,
                title: tr(lang, MsgKey::ProgramsEmptyTitle).to_owned(),
                body: tr(lang, MsgKey::ProgramsEmptyBody).to_owned(),
            }
        },
        Some(Ok(list)) => rsx! {
            ul { class: "program-list",
                for p in list.iter().cloned() {
                    ProgramItem { key: "{p.program.id}", p }
                }
            }
        },
    };
    rsx! {
        StudentNav { current: Tab::Scholarships }
        main { class: "student-main stack", id: "content",
            h1 { class: "page-title", {tr(lang, MsgKey::NavScholarships)} }
            {body}
        }
    }
}

#[component]
fn ProgramItem(p: ProgramSummary) -> Element {
    let lang = use_lang()();
    let program = &p.program;
    let deadline = domain::format_date(lang, program.deadline);
    rsx! {
        li {
            Link { class: "program-item", to: Route::Scholarship { id: program.id },
                p { class: "caption", {program.provider.get(lang)} }
                h2 { class: "program-name", {program.name.get(lang)} }
                p { class: "muted", {program.summary.get(lang)} }
                div { class: "program-meta",
                    span { class: "tabular", Ico { icon: Icon::Clock, class: "icon-sm" }
                        {domain::tf(lang, MsgKey::ProgramApplyBy, &[("date", &deadline)])}
                    }
                    span { class: "tabular", {domain::tf(lang, MsgKey::ProgramSeats, &[("count", &program.seats.to_string())])} }
                    if let Some(mine) = p.my_application {
                        StatusBadge { status: mine.status }
                    }
                    Ico { icon: Icon::ChevronRight, class: "program-go" }
                }
            }
        }
    }
}

/// Where "continue" goes for an application in progress.
pub(super) fn resume_route(id: domain::ApplicationId) -> Route {
    let store = STORE.peek();
    match store.application(id) {
        Some(a)
            if a.status == ApplicationStatus::Draft
                && a.consent
                    .as_ref()
                    .is_none_or(|consent| !consent.is_active(stub::now())) =>
        {
            Route::ConsentStep { id }
        }
        Some(a) if a.status == ApplicationStatus::Draft => Route::RecordsStep { id },
        _ => Route::ApplicationPage { id },
    }
}

#[component]
pub fn Scholarship(id: ProgramId) -> Element {
    let lang = use_lang()();
    let mut program = use_resource(move || stub::program(id));
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None::<MsgKey>);
    let today = stub::now().date();

    let loaded = program.read().clone();
    let (body, action) = match loaded {
        None => (rsx! { ScreenSkeleton {} }, rsx! {}),
        Some(Err(e)) => (
            rsx! { LoadError { message: e.message_key, on_retry: move |()| program.restart() } },
            rsx! {},
        ),
        Some(Ok(p)) => {
            let prog = p.program.clone();
            let open = prog.is_open_on(today);
            let mine = STORE.read().application_for(id).map(|a| (a.id, a.status));
            let action = match mine {
                Some((app_id, status)) => rsx! {
                    Button {
                        variant: ButtonVariant::Primary, block: true, icon_end: Icon::ChevronRight,
                        onclick: move |_| { navigator().push(resume_route(app_id)); },
                        {tr(lang, if status == ApplicationStatus::Draft { MsgKey::ApplicationContinue } else { MsgKey::ApplicationView })}
                    }
                },
                None => rsx! {
                    if !open {
                        p { class: "note", Ico { icon: Icon::Info } span { {tr(lang, MsgKey::ErrorDeadlinePassed)} } }
                    }
                    if let Some(message) = failed() {
                        Toast { tone: Tone::Danger, inline: true, message: tr(lang, message).to_owned() }
                    }
                    Button {
                        variant: ButtonVariant::Primary, block: true, icon_end: Icon::ChevronRight,
                        disabled: !open, loading: busy(),
                        onclick: move |_| async move {
                            busy.set(true);
                            failed.set(None);
                            match stub::create_application(id).await {
                                Ok(app_id) => { navigator().push(Route::ConsentStep { id: app_id }); }
                                Err(e) => failed.set(Some(e.message_key)),
                            }
                            busy.set(false);
                        },
                        {tr(lang, MsgKey::ApplyStart)}
                    }
                },
            };
            let body = rsx! {
                div { class: "stack stack-sm",
                    p { class: "caption", {prog.provider.get(lang)} }
                    h1 { class: "page-title", {prog.name.get(lang)} }
                }
                section { class: "stack stack-sm",
                    h2 { class: "section-title", {tr(lang, MsgKey::ProgramWhoFor)} }
                    p { {prog.summary.get(lang)} }
                }
                dl { class: "kv panel",
                    dt { {tr(lang, MsgKey::ProgramProvider)} }
                    dd { {prog.provider.get(lang)} }
                    dt { {tr(lang, MsgKey::ProgramDeadline)} }
                    dd { class: "tabular", {domain::format_date(lang, prog.deadline)} }
                    dt { {tr(lang, MsgKey::ProgramPlaces)} }
                    dd { class: "tabular", "{prog.seats}" }
                }
                section { class: "stack stack-sm",
                    h2 { class: "section-title", {tr(lang, MsgKey::ProgramRecordsTitle)} }
                    ul { class: "source-list",
                        for record in prog.required_records.iter().copied() {
                            li { key: "{record:?}",
                                Ico { icon: Icon::Building }
                                div {
                                    p { class: "source-name", {tr(lang, record.label())} }
                                    p { class: "caption", {tr(lang, record.ministry().label())} }
                                }
                            }
                        }
                    }
                    p { class: "note", Ico { icon: Icon::CircleCheck } span { {tr(lang, MsgKey::ProgramNoDocuments)} } }
                }
            };
            (body, action)
        }
    };
    rsx! {
        main { class: "student-main stack", id: "content",
            BackLink { to: Route::Scholarships {} }
            {body}
        }
        div { class: "action-bar",
            div { class: "action-bar-inner", {action} }
        }
    }
}
