//! "Who viewed my data" and Settings (language, consent, sign out).

use dioxus::prelude::*;
use domain::{ApplicationId, LookupState, MsgKey};
use shared::{AccessAction, AccessLogEntry};

use super::store::STORE;
use super::{LoadError, ScreenSkeleton, StudentNav, Tab, stub};
use crate::Route;
use crate::components::{Button, ButtonVariant, EmptyState, LanguageSwitch, Toast, Tone};
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

#[component]
pub fn AccessLog() -> Element {
    let lang = use_lang()();
    let mut load = use_resource(stub::access_log);
    let entries = STORE.read().access_log.clone();
    let body = match &*load.read() {
        None => rsx! { ScreenSkeleton {} },
        Some(Err(e)) => {
            rsx! { LoadError { message: e.message_key, on_retry: move |()| load.restart() } }
        }
        Some(Ok(())) if entries.is_empty() => rsx! {
            EmptyState {
                icon: Icon::Eye,
                title: tr(lang, MsgKey::AccessLogEmptyTitle).to_owned(),
                body: tr(lang, MsgKey::AccessLogEmptyBody).to_owned(),
            }
        },
        Some(Ok(())) => rsx! {
            ul { class: "access-list",
                for entry in entries {
                    AccessItem { key: "{entry.id}", entry }
                }
            }
        },
    };
    rsx! {
        StudentNav { current: Tab::Privacy }
        main { class: "student-main stack", id: "content",
            div { class: "stack stack-sm",
                h1 { class: "page-title", {tr(lang, MsgKey::AccessLogTitle)} }
                p { class: "lede", {tr(lang, MsgKey::AccessLogIntro)} }
            }
            {body}
        }
    }
}

#[component]
fn AccessItem(entry: AccessLogEntry) -> Element {
    let lang = use_lang()();
    let icon = match entry.action {
        AccessAction::CamdxFetch { .. } => Icon::Building,
        AccessAction::CommitteeView => Icon::Eye,
    };
    let detail = match &entry.action {
        AccessAction::CamdxFetch {
            outcome: LookupState::Unavailable,
            ..
        } => Some(tr(lang, MsgKey::AccessNoAnswer).to_owned()),
        AccessAction::CamdxFetch {
            xroad_id: Some(xid),
            ..
        } => {
            let short: String = xid.chars().take(8).collect();
            Some(domain::tf(
                lang,
                MsgKey::RecordXRoadId,
                &[("id", &format!("{short}…"))],
            ))
        }
        _ => None,
    };
    rsx! {
        li {
            span { class: "access-icon", Ico { icon } }
            div { class: "stack stack-sm",
                p { {tr(lang, entry.action.label())} }
                p { class: "caption tabular",
                    time { datetime: "{entry.at}", {domain::format_date_time(lang, entry.at)} }
                    " · "
                    {tr(lang, entry.accessor_role.label())}
                }
                if let Some(detail) = detail {
                    p { class: "caption data", "{detail}" }
                }
            }
        }
    }
}

#[component]
pub fn Settings() -> Element {
    let lang = use_lang()();
    let store = STORE.read();
    let name = store
        .me
        .as_ref()
        .map(|m| m.name.get(lang).to_owned())
        .unwrap_or_default();
    let consents: Vec<ApplicationId> = store
        .applications
        .iter()
        .filter(|a| a.consent.is_some())
        .map(|a| a.id)
        .collect();
    drop(store);
    rsx! {
        StudentNav { current: Tab::Settings }
        main { class: "student-main stack stack-lg", id: "content",
            h1 { class: "page-title", {tr(lang, MsgKey::NavSettings)} }
            section { class: "stack stack-sm",
                h2 { class: "section-title", {tr(lang, MsgKey::UiLanguage)} }
                LanguageSwitch {}
            }
            section { class: "stack stack-sm",
                h2 { class: "section-title", {tr(lang, MsgKey::ConsentsTitle)} }
                if consents.is_empty() {
                    p { class: "muted", {tr(lang, MsgKey::ConsentsEmpty)} }
                }
                for id in consents {
                    ConsentItem { key: "{id}", id }
                }
            }
            section { class: "stack stack-sm",
                p { class: "muted", {domain::tf(lang, MsgKey::SignedInAs, &[("name", &name)])} }
                div {
                    Button {
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| {
                            stub::sign_out();
                            navigator().replace(Route::Welcome { persona: String::new() });
                        },
                        {tr(lang, MsgKey::SignOut)}
                    }
                }
            }
        }
    }
}

#[component]
fn ConsentItem(id: ApplicationId) -> Element {
    let lang = use_lang()();
    let mut confirming = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None::<MsgKey>);
    let store = STORE.read();
    let Some((program, consent)) = store
        .application(id)
        .and_then(|a| Some((a.program_name.get(lang).to_owned(), a.consent.clone()?)))
    else {
        return rsx! {};
    };
    drop(store);
    let status = match consent.revoked_at {
        Some(at) => domain::tf(
            lang,
            MsgKey::ConsentWithdrawnOn,
            &[("date", &domain::format_date(lang, at.date()))],
        ),
        None => domain::tf(
            lang,
            MsgKey::ConsentInForceUntil,
            &[(
                "date",
                &domain::format_date(lang, consent.expires_at.date()),
            )],
        ),
    };
    let revoked = consent.revoked_at.is_some();
    let consent_id = consent.id;
    rsx! {
        div { class: "panel stack stack-sm",
            h3 { class: "source-name", "{program}" }
            ul { class: "plain-list",
                for record in consent.records.iter().copied() {
                    li { key: "{record:?}", {tr(lang, record.label())} }
                }
            }
            p { class: "caption tabular", "{status}" }
            if let Some(message) = failed() {
                Toast { tone: Tone::Danger, inline: true, message: tr(lang, message).to_owned() }
            }
            if !revoked && !confirming() {
                div {
                    Button {
                        variant: ButtonVariant::Secondary, compact: true,
                        onclick: move |_| confirming.set(true),
                        {tr(lang, MsgKey::ConsentWithdraw)}
                    }
                }
            }
            if !revoked && confirming() {
                div { class: "confirm stack stack-sm", role: "group",
                    p { {tr(lang, MsgKey::ConsentWithdrawConfirm)} }
                    div { class: "cluster",
                        Button {
                            variant: ButtonVariant::Secondary, compact: true, loading: busy(),
                            onclick: move |_| async move {
                                busy.set(true);
                                failed.set(None);
                                match stub::revoke_consent(consent_id).await {
                                    Ok(()) => confirming.set(false),
                                    Err(e) => failed.set(Some(e.message_key)),
                                }
                                busy.set(false);
                            },
                            {tr(lang, MsgKey::ConsentWithdrawYes)}
                        }
                        Button {
                            variant: ButtonVariant::Quiet, compact: true,
                            onclick: move |_| confirming.set(false),
                            {tr(lang, MsgKey::UiCancel)}
                        }
                    }
                }
            }
        }
    }
}
