//! The three application steps: consent, records arriving, check and submit.

use dioxus::prelude::*;
use domain::{ApplicationId, Declaration, LookupState, MsgKey, RecordKind};
use shared::GrantConsentRequest;

use super::store::STORE;
use super::{BackLink, LoadError, ScreenSkeleton, stub};
use crate::Route;
use crate::components::{
    Button, ButtonVariant, RecordRow, RecordsLive, Stepper, TextArea, Toast, Tone, record_views,
};
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

const STEPS: u8 = 3;
const MAX_STATEMENT_CHARS: usize = 500;

/// Loads the application and, once loaded, renders `ready`; otherwise the
/// skeleton or a retryable error.
#[component]
fn Loaded(id: ApplicationId, children: Element) -> Element {
    let mut load = use_resource(move || stub::application(id));
    match &*load.read() {
        None => rsx! { ScreenSkeleton {} },
        Some(Err(e)) => {
            rsx! { LoadError { message: e.message_key, on_retry: move |()| load.restart() } }
        }
        Some(Ok(())) => children,
    }
}

/// A primary action with its error toast, in the thumb zone.
#[component]
fn ActionBar(children: Element, failed: Option<MsgKey>) -> Element {
    let lang = use_lang()();
    rsx! {
        div { class: "action-bar",
            div { class: "action-bar-inner",
                if let Some(message) = failed {
                    Toast { tone: Tone::Danger, inline: true, message: tr(lang, message).to_owned() }
                }
                {children}
            }
        }
    }
}

#[component]
pub fn ConsentStep(id: ApplicationId) -> Element {
    let lang = use_lang()();
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None::<MsgKey>);
    let mut allowed = use_signal(Vec::<RecordKind>::new);
    let mut program = use_resource(move || async move {
        stub::application(id).await?;
        let program_id = STORE.peek().application(id).map(|a| a.program_id);
        match program_id {
            Some(pid) => stub::program(pid).await,
            None => Err(shared::ApiError::new(shared::ErrorCode::NotFound)),
        }
    });
    let back = STORE
        .read()
        .application(id)
        .map_or(Route::Scholarships {}, |a| Route::Scholarship {
            id: a.program_id,
        });
    let loaded = program.read().clone();
    let ready = matches!(&loaded, Some(Ok(p)) if p.program.required_records.iter().all(|record| allowed.read().contains(record)));
    let body = match loaded {
        None => rsx! { ScreenSkeleton {} },
        Some(Err(e)) => {
            rsx! { LoadError { message: e.message_key, on_retry: move |()| program.restart() } }
        }
        Some(Ok(p)) => {
            let until = domain::format_date(lang, p.program.consent_valid_until);
            rsx! {
                div { class: "stack stack-sm",
                    h1 { class: "page-title", {tr(lang, MsgKey::ConsentTitle)} }
                    p { class: "lede", {tr(lang, MsgKey::ConsentIntro)} }
                }
                ul { class: "consent-list",
                    for record in p.program.required_records.iter().copied() {
                        li { key: "{record:?}",
                            div { class: "consent-head",
                                Ico { icon: Icon::Building }
                                div {
                                    label { class: "check source-name",
                                        input {
                                            r#type: "checkbox",
                                            checked: allowed.read().contains(&record),
                                            aria_describedby: "consent-{record:?}",
                                            onchange: move |event| allowed.with_mut(|records| {
                                                records.retain(|candidate| *candidate != record);
                                                if event.checked() {
                                                    records.push(record);
                                                }
                                            }),
                                        }
                                        span { {tr(lang, record.label())} }
                                    }
                                    p { class: "caption", {tr(lang, record.ministry().label())} }
                                }
                            }
                            p { id: "consent-{record:?}", {domain::tf(lang, record.consent_purpose(), &[("date", &until)])} }
                        }
                    }
                }
            }
        }
    };
    rsx! {
        main { class: "student-main stack", id: "content",
            BackLink { to: back }
            Stepper { step: 1, total: STEPS }
            {body}
        }
        ActionBar { failed: failed(),
            Button {
                variant: ButtonVariant::Primary, block: true, icon: Icon::ShieldCheck, loading: busy(),
                disabled: !ready,
                onclick: move |_| async move {
                    busy.set(true);
                    failed.set(None);
                    let request = GrantConsentRequest { records: allowed.peek().clone() };
                    match stub::consent_and_verify(id, request).await {
                        Ok(()) => { navigator().replace(Route::RecordsStep { id }); }
                        Err(e) => failed.set(Some(e.message_key)),
                    }
                    busy.set(false);
                },
                {tr(lang, MsgKey::ConsentAgree)}
            }
        }
    }
}

#[component]
pub fn RecordsStep(id: ApplicationId) -> Element {
    let lang = use_lang()();
    let today = stub::now().date();
    let evidence = STORE.read().application(id).map(|a| a.evidence.clone());
    let states = evidence.as_ref().map_or([LookupState::Pending; 3], |ev| {
        RecordKind::ALL.map(|r| ev.state_of(r))
    });
    // Continue once every ministry has answered or is being retried; only
    // definite answers count as received.
    let answered = states
        .iter()
        .filter(|s| **s != LookupState::Pending)
        .count();
    let received = states
        .iter()
        .filter(|s| matches!(s, LookupState::Verified | LookupState::NotFound))
        .count();
    let waiting = states.contains(&LookupState::Unavailable);
    let progress = domain::tf(
        lang,
        MsgKey::RecordsProgress,
        &[("done", &received.to_string()), ("total", "3")],
    );
    rsx! {
        main { class: "student-main stack", id: "content",
            Stepper { step: 2, total: STEPS }
            Loaded { id,
                div { class: "stack stack-sm",
                    h1 { class: "page-title", {tr(lang, MsgKey::RecordsTitle)} }
                    p { class: "lede", {tr(lang, MsgKey::RecordsIntro)} }
                }
                if let Some(ev) = &evidence {
                    ul { class: "records",
                        for (record, view) in record_views(lang, ev, today) {
                            RecordRow { key: "{record:?}", record, view, animate: true }
                        }
                    }
                }
                RecordsLive { message: progress.clone() }
                p { class: "caption tabular", "aria-hidden": "true", "{progress}" }
                if waiting {
                    div { class: "banner tone-info", role: "status",
                        Ico { icon: Icon::RefreshCw }
                        p { {tr(lang, MsgKey::RecordsWaitingNote)} }
                    }
                }
            }
        }
        ActionBar { failed: None,
            Button {
                variant: ButtonVariant::Primary, block: true, icon_end: Icon::ChevronRight,
                disabled: answered < 3,
                onclick: move |_| { navigator().push(Route::SubmitStep { id }); },
                {tr(lang, MsgKey::UiContinue)}
            }
        }
    }
}

#[component]
pub fn SubmitStep(id: ApplicationId) -> Element {
    let lang = use_lang()();
    let today = stub::now().date();
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None::<MsgKey>);
    let mut low_income = use_signal(|| false);
    let mut statement = use_signal(String::new);
    let too_long = statement.read().trim().chars().count() > MAX_STATEMENT_CHARS;
    let evidence = STORE.read().application(id).map(|a| a.evidence.clone());
    rsx! {
        main { class: "student-main stack", id: "content",
            BackLink { to: Route::RecordsStep { id } }
            Stepper { step: 3, total: STEPS }
            Loaded { id,
                h1 { class: "page-title", {tr(lang, MsgKey::SubmitTitle)} }
                section { class: "stack stack-sm",
                    h2 { class: "section-title", {tr(lang, MsgKey::RecordsTitle)} }
                    if let Some(ev) = &evidence {
                        ul { class: "records",
                            for (record, view) in record_views(lang, ev, today) {
                                RecordRow { key: "{record:?}", record, view, compact: true, explain: false }
                            }
                        }
                    }
                }
                fieldset { class: "stack fieldset",
                    legend { class: "section-title", {tr(lang, MsgKey::DeclarationTitle)} }
                    label { class: "check",
                        input {
                            r#type: "checkbox",
                            checked: low_income(),
                            "aria-describedby": "low-income-hint",
                            onchange: move |e| low_income.set(e.checked()),
                        }
                        span { {tr(lang, MsgKey::DeclarationLowIncome)} }
                    }
                    p { class: "field-hint", id: "low-income-hint", {tr(lang, MsgKey::DeclarationLowIncomeHint)} }
                    TextArea {
                        id: "statement",
                        label: tr(lang, MsgKey::DeclarationStatement).to_owned(),
                        value: statement(),
                        max_chars: MAX_STATEMENT_CHARS,
                        oninput: move |e: FormEvent| statement.set(e.value()),
                    }
                }
                p { class: "note", Ico { icon: Icon::Info } span { {tr(lang, MsgKey::SubmitNote)} } }
            }
        }
        ActionBar { failed: failed(),
            Button {
                variant: ButtonVariant::Primary, block: true, icon: Icon::Send,
                loading: busy(), disabled: too_long,
                onclick: move |_| async move {
                    busy.set(true);
                    failed.set(None);
                    let text = statement.peek().trim().to_owned();
                    let declaration = Declaration {
                        low_income_household: low_income(),
                        statement: (!text.is_empty()).then_some(text),
                        phone: None,
                    };
                    match stub::submit(id, declaration).await {
                        Ok(()) => { navigator().replace(Route::ApplicationPage { id }); }
                        Err(e) => failed.set(Some(e.message_key)),
                    }
                    busy.set(false);
                },
                {tr(lang, MsgKey::SubmitAction)}
            }
        }
    }
}
