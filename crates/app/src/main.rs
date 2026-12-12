//! ScholarLink UI: student (mobile-first) and committee (desktop) surfaces.

use dioxus::prelude::*;
use domain::{Lang, MsgKey};

mod committee;
mod components;
mod i18n;
mod icons;
mod student;
mod styleguide;

use i18n::{tr, use_lang};
use icons::Icon;
use styleguide::Styleguide;

const TOKENS_CSS: Asset = asset!("/assets/tokens.css");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const COMMITTEE_CSS: Asset = asset!("/assets/committee.css");
const FONT_KHMER: Asset = asset!("/assets/fonts/KantumruyPro-khmer.woff2");
const FONT_LATIN: Asset = asset!("/assets/fonts/KantumruyPro-latin.woff2");
const FONT_LATIN_EXT: Asset = asset!("/assets/fonts/KantumruyPro-latin-ext.woff2");

mod route {
    // The router derive emits unreachable code for a catch-all route (dioxus-router 0.7).
    #![allow(unreachable_code)]
    use super::{NotFound, Root, Styleguide};
    use crate::committee::Committee;
    use crate::student::{
        AccessLog, ApplicationPage, ConsentStep, RecordsStep, Scholarship, Scholarships, Settings,
        SignInCallback, StudentShell, SubmitStep, Welcome,
    };
    use dioxus::prelude::*;
    use domain::{ApplicationId, ProgramId};

    #[derive(Debug, Clone, PartialEq, Routable)]
    #[rustfmt::skip]
    pub enum Route {
        #[layout(Root)]
            #[route("/?:persona")]
            Welcome { persona: String },
            #[route("/auth/callback?:persona")]
            SignInCallback { persona: String },
            #[layout(StudentShell)]
                #[route("/scholarships")]
                Scholarships {},
                #[route("/scholarships/:id")]
                Scholarship { id: ProgramId },
                #[route("/applications/:id/consent")]
                ConsentStep { id: ApplicationId },
                #[route("/applications/:id/records")]
                RecordsStep { id: ApplicationId },
                #[route("/applications/:id/submit")]
                SubmitStep { id: ApplicationId },
                #[route("/applications/:id")]
                ApplicationPage { id: ApplicationId },
                #[route("/privacy")]
                AccessLog {},
                #[route("/settings")]
                Settings {},
            #[end_layout]
            #[route("/committee")]
            Committee {},
            #[route("/styleguide")]
            Styleguide {},
        #[end_layout]
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
    }
}
pub use route::Route;

fn main() {
    dioxus::launch(App);
}

/// Kantumruy Pro, self-hosted (OFL), split by script so a Latin-only page
/// never downloads the Khmer subset and vice versa.
fn font_faces() -> String {
    let face = |src: &Asset, range: &str| {
        format!(
            r#"@font-face{{font-family:"Kantumruy Pro";font-style:normal;font-weight:300 700;font-display:swap;src:url("{src}") format("woff2");unicode-range:{range};}}"#
        )
    };
    [
        face(&FONT_KHMER, "U+1780-17FF,U+19E0-19FF,U+200C-200D,U+25CC"),
        face(
            &FONT_LATIN_EXT,
            "U+0100-02BA,U+02BD-02C5,U+02C7-02CC,U+02CE-02D7,U+02DD-02FF,U+1E00-1E9F,U+2020,U+20A0-20AB,U+20AD-20C4,U+2113,U+2C60-2C7F,U+A720-A7FF",
        ),
        face(
            &FONT_LATIN,
            "U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+2000-206F,U+20AC,U+2122,U+2212,U+FEFF,U+FFFD",
        ),
    ]
    .concat()
}

#[component]
fn App() -> Element {
    use_context_provider(|| Signal::new(Lang::Km));
    let faces = font_faces();
    rsx! {
        document::Link { rel: "preload", href: FONT_KHMER, r#as: "font", r#type: "font/woff2", crossorigin: "anonymous" }
        document::Style { "{faces}" }
        document::Stylesheet { href: TOKENS_CSS }
        document::Stylesheet { href: MAIN_CSS }
        document::Stylesheet { href: COMMITTEE_CSS }
        document::Meta { name: "theme-color", content: "#13213f" }
        Router::<Route> {}
    }
}

/// Sets the document language so screen readers and `:lang()` follow the switch.
#[component]
fn Root() -> Element {
    let lang = use_lang();
    student::use_online_watch();
    use_effect(move || {
        let tag = lang().tag();
        document::eval(&format!("document.documentElement.lang = '{tag}';"));
    });
    rsx! {
        div { lang: lang().tag(), Outlet::<Route> {} }
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    let lang = use_lang()();
    let _ = segments;
    rsx! {
        main { class: "student-main",
            components::EmptyState {
                icon: Icon::SearchX,
                title: tr(lang, MsgKey::ErrorNotFound).to_owned(),
                body: String::new(),
                Link { to: Route::Welcome { persona: String::new() }, {tr(lang, MsgKey::UiBack)} }
            }
        }
    }
}
