//! Student surface (mobile-first): sign in, apply in three steps, follow the
//! status, see who viewed my data, manage consent.

mod apply;
mod privacy;
mod programs;
pub(crate) mod review_preview;
mod status;
mod store;
mod stub;
mod welcome;

pub use apply::{ConsentStep, RecordsStep, SubmitStep};
pub use privacy::{AccessLog, Settings};
pub use programs::{Scholarship, Scholarships};
pub use status::ApplicationPage;
pub use welcome::{SignInCallback, Welcome};

use dioxus::prelude::*;
use domain::MsgKey;

use crate::Route;
use crate::components::{ErrorState, LanguageSwitch, OfflineBanner, Skeleton};
use crate::i18n::{preview_label, tr, use_lang};
use crate::icons::{Ico, Icon};
use store::STORE;

static ONLINE: GlobalSignal<bool> = Signal::global(|| true);

/// Follows `navigator.onLine`. Called once from the app root.
pub fn use_online_watch() {
    use_future(|| async {
        let mut eval = document::eval(
            "dioxus.send(navigator.onLine);
             addEventListener('online', () => dioxus.send(true));
             addEventListener('offline', () => dioxus.send(false));
             await new Promise(() => {});",
        );
        while let Ok(online) = eval.recv::<bool>().await {
            *ONLINE.write() = online;
        }
    });
}

/// The navy header, skip link and offline banner around one screen.
#[component]
pub fn Shell(children: Element) -> Element {
    let lang = use_lang()();
    rsx! {
        div { class: "student-page",
            a { class: "skip-link", href: "#content", {tr(lang, MsgKey::UiSkipToContent)} }
            header { class: "shell-bar",
                Link { class: "shell-brand", to: Route::Scholarships {},
                    Ico { icon: Icon::ShieldCheck }
                    {tr(lang, MsgKey::AppName)}
                }
                Link { class: "committee-switch", to: Route::Committee {},
                    {preview_label(lang, "គណៈកម្មការ", "Committee")}
                }
                LanguageSwitch {}
            }
            p { class: "committee-preview-note",
                {preview_label(lang, "ទិន្នន័យសាកល្បង · ការផ្លាស់ប្តូររក្សាទុកតែក្នុងផ្ទាំងនេះ",
                    "Demo data · Changes stay in this tab")}
            }
            if !ONLINE() {
                div { class: "student-banner", OfflineBanner {} }
            }
            {children}
        }
    }
}

/// Layout for every signed-in screen: back to the welcome screen if signed out.
#[component]
pub fn StudentShell() -> Element {
    let signed_in = STORE.read().me.is_some();
    use_effect(move || {
        if STORE.read().me.is_none() {
            navigator().replace(Route::Welcome {
                persona: String::new(),
            });
        }
    });
    rsx! {
        if signed_in {
            Shell { Outlet::<Route> {} }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Scholarships,
    Privacy,
    Settings,
}

/// The three hub screens. Task screens (the application steps) hide it.
#[component]
fn StudentNav(current: Tab) -> Element {
    let lang = use_lang()();
    let tabs = [
        (
            Tab::Scholarships,
            MsgKey::NavScholarships,
            Route::Scholarships {},
        ),
        (Tab::Privacy, MsgKey::NavPrivacy, Route::AccessLog {}),
        (Tab::Settings, MsgKey::NavSettings, Route::Settings {}),
    ];
    rsx! {
        nav { class: "student-nav", "aria-label": tr(lang, MsgKey::AppName),
            for (tab, label, to) in tabs {
                Link { key: "{label:?}", to, "aria-current": if tab == current { "page" }, {tr(lang, label)} }
            }
        }
    }
}

/// Placeholder shaped like a screen: a title, two lines, then `blocks` panels.
#[component]
fn ScreenSkeleton(#[props(default = 3)] blocks: usize) -> Element {
    let lang = use_lang()();
    rsx! {
        div { class: "stack", "aria-busy": "true",
            span { class: "sr-only", {tr(lang, MsgKey::UiLoading)} }
            Skeleton { width: "70%", height: "1.75rem" }
            Skeleton { width: "95%" }
            Skeleton { width: "60%" }
            for i in 0..blocks {
                Skeleton { key: "{i}", height: "5.5rem" }
            }
        }
    }
}

/// A screen that could not load. The message never blames the student.
#[component]
fn LoadError(message: MsgKey, on_retry: EventHandler<()>) -> Element {
    let lang = use_lang()();
    rsx! {
        ErrorState {
            title: tr(lang, MsgKey::UiLoadErrorTitle).to_owned(),
            body: tr(lang, message).to_owned(),
            on_retry,
        }
    }
}

/// Back link at the top of a task screen.
#[component]
fn BackLink(to: Route) -> Element {
    let lang = use_lang()();
    rsx! {
        Link { class: "back-link", to,
            Ico { icon: Icon::ChevronLeft }
            {tr(lang, MsgKey::UiBack)}
        }
    }
}
