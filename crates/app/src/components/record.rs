//! The Verified Record row: record name, value, source ministry, fetch time
//! and the X-Road message id. The product's visual identity; used in the
//! consent preview, after verification, and in the committee evidence panel.

use dioxus::prelude::*;
use domain::{
    Enrollment, EnrollmentStatus, Evidence, ExamResult, IdPoorRecord, IdPoorStatus, Lang, Lookup,
    MsgKey, RecordKind, UnavailableReason,
};
use time::{Date, OffsetDateTime};

use crate::i18n::{tr, use_lang};
use crate::icons::{Ico, Icon};

/// What a row shows, already put into words for one language.
#[derive(Debug, Clone, PartialEq)]
pub enum RecordView {
    Pending,
    Verified {
        value: String,
        detail: Option<String>,
        fetched_at: OffsetDateTime,
        xroad_id: String,
        /// The value needs a reviewer's eye (expired card, deferred study...).
        attention: bool,
    },
    NotFound {
        fetched_at: OffsetDateTime,
        xroad_id: String,
    },
    Unavailable {
        reason: UnavailableReason,
        retry_after_secs: Option<u32>,
    },
}

fn from_lookup<T>(
    lookup: &Lookup<T>,
    words: impl FnOnce(&T) -> (String, Option<String>, bool),
) -> RecordView {
    match lookup {
        Lookup::Pending { .. } => RecordView::Pending,
        Lookup::Verified {
            data,
            fetched_at,
            xroad_id,
            ..
        } => {
            let (value, detail, attention) = words(data);
            RecordView::Verified {
                value,
                detail,
                fetched_at: *fetched_at,
                xroad_id: xroad_id.clone(),
                attention,
            }
        }
        Lookup::NotFound {
            fetched_at,
            xroad_id,
            ..
        } => RecordView::NotFound {
            fetched_at: *fetched_at,
            xroad_id: xroad_id.clone(),
        },
        Lookup::Unavailable {
            reason,
            retry_after_secs,
            ..
        } => RecordView::Unavailable {
            reason: *reason,
            retry_after_secs: *retry_after_secs,
        },
    }
}

/// Two whole values side by side ("In IDPoor · Level 1"). A list, not a sentence.
fn pair(a: &str, b: &str) -> String {
    format!("{a} · {b}")
}

impl RecordView {
    pub fn idpoor(lang: Lang, lookup: &Lookup<IdPoorRecord>, today: Date) -> Self {
        from_lookup(lookup, |r| {
            let expired = r.is_expired_on(today);
            let status = if expired {
                IdPoorStatus::Expired
            } else {
                r.status
            };
            let level = r
                .level
                .map_or(MsgKey::PovertyLevelNotStated, domain::PovertyLevel::label);
            let value = if status == IdPoorStatus::Eligible || status == IdPoorStatus::Expired {
                pair(tr(lang, status.label()), tr(lang, level))
            } else {
                tr(lang, status.label()).to_owned()
            };
            let date = domain::format_date(lang, r.valid_until);
            let detail = domain::tf(lang, MsgKey::ValidUntil, &[("date", &date)]);
            (value, Some(detail), status != IdPoorStatus::Eligible)
        })
    }

    pub fn exam(lang: Lang, lookup: &Lookup<ExamResult>) -> Self {
        from_lookup(lookup, |r| {
            let value = domain::tf(
                lang,
                MsgKey::BacIIGradeValue,
                &[("grade", r.grade.letter())],
            );
            let detail = domain::tf(
                lang,
                MsgKey::ExamYearValue,
                &[("year", &r.exam_year.to_string())],
            );
            (value, Some(detail), false)
        })
    }

    pub fn enrollment(lang: Lang, lookup: &Lookup<Enrollment>) -> Self {
        from_lookup(lookup, |r| {
            let status = tr(lang, r.status.label());
            let value = if r.year_of_study > 0 {
                let year = domain::tf(
                    lang,
                    MsgKey::YearOfStudyValue,
                    &[("year", &r.year_of_study.to_string())],
                );
                pair(status, &year)
            } else {
                status.to_owned()
            };
            let programme = r.programme.get(lang);
            let institution = r.institution.get(lang);
            let detail = if programme.is_empty() {
                institution.to_owned()
            } else {
                pair(institution, programme)
            };
            (value, Some(detail), r.status != EnrollmentStatus::Active)
        })
    }

    const fn state(&self) -> &'static str {
        match self {
            RecordView::Pending => "pending",
            RecordView::Verified { .. } => "verified",
            RecordView::NotFound { .. } => "not_found",
            RecordView::Unavailable { .. } => "unavailable",
        }
    }

    const fn visual(&self) -> (Icon, MsgKey) {
        match self {
            RecordView::Pending => (Icon::CircleDashed, MsgKey::LookupPending),
            RecordView::Verified { .. } => (Icon::CircleCheck, MsgKey::LookupVerified),
            RecordView::NotFound { .. } => (Icon::SearchX, MsgKey::LookupNotFound),
            RecordView::Unavailable { .. } => (Icon::RefreshCw, MsgKey::LookupUnavailable),
        }
    }
}

/// The three rows of an application's evidence, in the order the records are fetched.
pub fn record_views(lang: Lang, ev: &Evidence, today: Date) -> [(RecordKind, RecordView); 3] {
    [
        (
            RecordKind::IdPoor,
            RecordView::idpoor(lang, &ev.idpoor, today),
        ),
        (RecordKind::BacII, RecordView::exam(lang, &ev.exam)),
        (
            RecordKind::Enrollment,
            RecordView::enrollment(lang, &ev.enrollment),
        ),
    ]
}

/// `01a26928…` from a UUID; sandbox references are kept short too.
fn short_id(id: &str) -> String {
    let short: String = id.chars().take(8).collect();
    if id.chars().count() > 8 {
        format!("{short}…")
    } else {
        short
    }
}

/// One record. `animate` plays the arrival once each time the state changes
/// (the verifying screen); leave it off where records are already settled.
#[component]
pub fn RecordRow(
    record: RecordKind,
    view: RecordView,
    #[props(default)] compact: bool,
    #[props(default)] animate: bool,
    /// Show the student-facing explanation under "not found".
    #[props(default = true)]
    explain: bool,
    on_retry: Option<EventHandler<()>>,
) -> Element {
    let lang = use_lang()();
    let state = view.state();
    let (icon, state_key) = view.visual();
    let attention = matches!(
        view,
        RecordView::Verified {
            attention: true,
            ..
        }
    );
    let class = if compact {
        "record record-compact"
    } else {
        "record"
    };
    let arrive = if animate && state != "pending" {
        " record-arrive"
    } else {
        ""
    };
    let arrive_icon = if animate && state != "pending" {
        "record-icon record-arrive-icon"
    } else {
        "record-icon"
    };
    rsx! {
        li { class, "data-state": state, "data-attention": if attention { "true" },
            // Keyed on the state so the arrival replays when it changes.
            for s in std::iter::once(state) {
                div { key: "{s}-icon", class: arrive_icon, Ico { icon } }
            }
            div { class: "record-body",
                div { class: "record-head",
                    h3 { class: "record-name", {tr(lang, record.label())} }
                    span { class: "record-state", {tr(lang, state_key)} }
                }
                for s in std::iter::once(state) {
                    div { key: "{s}-body", class: "stack stack-sm{arrive}", style: "--stack-gap: var(--space-1)",
                        RecordContent { view: view.clone(), explain, on_retry }
                    }
                }
                RecordSource { record, view: view.clone() }
            }
        }
    }
}

#[component]
fn RecordContent(view: RecordView, explain: bool, on_retry: Option<EventHandler<()>>) -> Element {
    let lang = use_lang()();
    match view {
        RecordView::Pending => rsx! {
            span { class: "skeleton skeleton-pulse", style: "--sk-w: 55%; --sk-h: 1.25rem" }
            span { class: "skeleton skeleton-pulse", style: "--sk-w: 35%; --sk-h: 0.875rem" }
        },
        RecordView::Verified { value, detail, .. } => rsx! {
            p { class: "record-value", "{value}" }
            if let Some(detail) = detail {
                p { class: "record-detail", "{detail}" }
            }
        },
        RecordView::NotFound { .. } => rsx! {
            if explain {
                p { class: "record-detail", {tr(lang, MsgKey::RecordNotFoundDetail)} }
            }
        },
        RecordView::Unavailable {
            reason,
            retry_after_secs,
        } => rsx! {
            p { class: "record-detail", {tr(lang, reason.label())} }
            if let Some(secs) = retry_after_secs {
                p { class: "record-detail tabular",
                    {domain::tf(lang, MsgKey::RecordRetryIn, &[("seconds", &secs.to_string())])}
                }
            }
            if let Some(retry) = on_retry {
                div { class: "record-actions",
                    button {
                        class: "btn btn-secondary btn-compact",
                        r#type: "button",
                        onclick: move |_| retry.call(()),
                        Ico { icon: Icon::RefreshCw }
                        span { {tr(lang, MsgKey::UiRetryNow)} }
                    }
                }
            }
        },
    }
}

/// Provenance: ministry · fetched at · X-Road message id.
#[component]
fn RecordSource(record: RecordKind, view: RecordView) -> Element {
    let lang = use_lang()();
    let ministry = tr(lang, record.ministry().label());
    let fetched = match &view {
        RecordView::Verified {
            fetched_at,
            xroad_id,
            ..
        }
        | RecordView::NotFound {
            fetched_at,
            xroad_id,
        } => Some((domain::format_time(*fetched_at), xroad_id.clone())),
        _ => None,
    };
    rsx! {
        div { class: "record-source",
            span { class: "src-line",
                Ico { icon: Icon::Building }
                span { "{ministry}" }
            }
            if let Some((time, id)) = fetched {
                span { class: "src-line src-sub tabular",
                    span { {domain::tf(lang, MsgKey::RecordFetchedAt, &[("time", &time)])} }
                    span { title: "{id}", {domain::tf(lang, MsgKey::RecordXRoadId, &[("id", &short_id(&id))])} }
                }
            }
        }
    }
}

/// Polite live region announcing records as they arrive.
#[component]
pub fn RecordsLive(message: String) -> Element {
    rsx! {
        p { class: "sr-only", role: "status", "aria-live": "polite", "aria-atomic": "true", "{message}" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_ids() {
        assert_eq!(
            short_id("01a26928-23c9-7698-b61e-1a4945e6e122"),
            "01a26928…"
        );
        assert_eq!(short_id("abc"), "abc");
    }
}
