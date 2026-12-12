//! Welcome and the return from CamDigiKey.

use dioxus::prelude::*;
use domain::{MsgKey, RecordKind};

use super::{LoadError, Shell, stub};
use crate::Route;
use crate::components::{Button, ButtonVariant};
use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

/// `persona` picks the demo student until the real CamDigiKey redirect is
/// wired through the API (`/?persona=dara`); empty means Sophea.
#[component]
pub fn Welcome(persona: String) -> Element {
    let lang = use_lang()();
    rsx! {
        Shell {
            main { class: "student-main stack stack-lg", id: "content",
                div { class: "stack",
                    h1 { class: "page-title", {tr(lang, MsgKey::AppTagline)} }
                    p { class: "lede", {tr(lang, MsgKey::WelcomeBody)} }
                }
                ul { class: "source-list",
                    for record in RecordKind::ALL {
                        li { key: "{record:?}",
                            Ico { icon: Icon::Building }
                            div {
                                p { class: "source-name", {tr(lang, record.label())} }
                                p { class: "caption", {tr(lang, record.ministry().label())} }
                            }
                        }
                    }
                }
                p { class: "note", Ico { icon: Icon::Eye } span { {tr(lang, MsgKey::WelcomePrivacy)} } }
            }
            div { class: "action-bar",
                div { class: "action-bar-inner",
                    Button {
                        variant: ButtonVariant::Primary,
                        block: true,
                        icon: Icon::ShieldCheck,
                        onclick: move |_| {
                            navigator().push(Route::SignInCallback { persona: persona.clone() });
                        },
                        {tr(lang, MsgKey::SignInWithCamDigiKey)}
                    }
                }
            }
        }
    }
}

/// Back from CamDigiKey: start the session, then go to the scholarships.
#[component]
pub fn SignInCallback(persona: String) -> Element {
    let lang = use_lang()();
    let mut attempt = use_signal(|| 0_u32);
    let mut failed = use_signal(|| None::<MsgKey>);
    use_effect(move || {
        let _ = attempt();
        let persona = persona.clone();
        spawn(async move {
            failed.set(None);
            match stub::sign_in(&persona).await {
                Ok(_) => {
                    navigator().replace(Route::Scholarships {});
                }
                Err(e) => failed.set(Some(e.message_key)),
            }
        });
    });
    rsx! {
        Shell {
            main { class: "student-main", id: "content",
                if let Some(message) = failed() {
                    LoadError { message, on_retry: move |()| attempt += 1 }
                } else {
                    div { class: "state-panel", role: "status",
                        Ico { icon: Icon::Loader, class: "icon-xl spin" }
                        h1 { class: "section-title", {tr(lang, MsgKey::SignInProgress)} }
                    }
                }
            }
        }
    }
}
