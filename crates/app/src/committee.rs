use dioxus::prelude::*;
use domain::{ApplicationId, ApplicationStatus, CheckOutcome, MsgKey, fixtures};
use shared::{DecisionRequest, ReviewDetail};

use crate::components::{
    Badge, Button, ButtonVariant, DecisionBar, EmptyState, FilterChip, FlagNotice, LanguageSwitch,
    PriorityBadge, QueueRow, RecordRow, SplitView, StatusBadge, TextField, Timeline, TimelineItem,
    Tone, record_views,
};
use crate::i18n::{preview_label as label, tr, use_lang};
use crate::icons::{Ico, Icon};
use crate::student::review_preview;

#[component]
pub fn Committee() -> Element {
    let lang = use_lang()();
    let mut selected = use_signal(|| None::<ApplicationId>);
    let mut search = use_signal(String::new);
    let mut flagged_only = use_signal(|| false);
    let mut open_only = use_signal(|| false);
    let queue_label = label(lang, "ពាក្យសុំអាហារូបករណ៍", "Scholarship applications");
    let query = search.read().trim().to_lowercase();
    let rows: Vec<_> = review_preview::queue()
        .into_iter()
        .filter(|row| {
            (!open_only() || row.status == ApplicationStatus::UnderReview)
                && (!flagged_only() || !row.flags.is_empty())
                && (row.student_name.km.contains(&query)
                    || row.student_name.en.to_lowercase().contains(&query))
        })
        .collect();
    let current = selected().filter(|id| rows.iter().any(|row| row.id == *id));
    let list = rsx! {
        div { class: "queue-toolbar",
            h1 { class: "section-title", "{queue_label}" }
            TextField {
                id: "queue-search",
                label: label(lang, "ស្វែងរកតាមឈ្មោះ", "Search by name").to_owned(),
                value: search(),
                compact: true,
                oninput: move |event: FormEvent| search.set(event.value()),
            }
            div { class: "cluster",
                FilterChip {
                    label: label(lang, "មានចំណុចត្រូវពិនិត្យ", "Flagged").to_owned(),
                    pressed: flagged_only(),
                    onclick: move |_| flagged_only.toggle(),
                }
                FilterChip {
                    label: tr(lang, MsgKey::StatusUnderReview).to_owned(),
                    pressed: open_only(),
                    onclick: move |_| open_only.toggle(),
                }
            }
        }
        if rows.is_empty() {
            div { class: "committee-queue-empty",
                EmptyState {
                    icon: Icon::SearchX,
                    title: tr(lang, MsgKey::QueueEmptyTitle).to_owned(),
                    body: tr(lang, MsgKey::QueueEmptyBody).to_owned(),
                    Button { variant: ButtonVariant::Secondary, compact: true,
                        onclick: move |_| { search.set(String::new()); flagged_only.set(false); open_only.set(false); },
                        {tr(lang, MsgKey::QueueClearFilters)}
                    }
                }
            }
        } else {
            ul { class: "committee-queue", onkeydown: move |event| queue_shortcuts(&event),
                for row in rows {
                    {
                        let id = row.id;
                        rsx! {
                            QueueRow {
                                key: "{id}",
                                name: row.student_name.get(lang).to_owned(),
                                sub: row.province.map_or_else(String::new, |province| province.get(lang).to_owned()),
                                status: row.status,
                                priority: row.priority,
                                flags: row.flags,
                                current: current == Some(id),
                                onclick: move |_| {
                                    if selected() != Some(id) {
                                        review_preview::record_open(id);
                                        selected.set(Some(id));
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    };
    let detail = rsx! {
        if let Some(detail) = current.and_then(review_preview::detail) {
            ReviewPanel { key: "{detail.application.id}", detail }
        } else {
            div { class: "split-detail-body",
                EmptyState {
                    icon: Icon::SearchX,
                    title: label(lang, "ជ្រើសពាក្យសុំមួយ", "Select an application").to_owned(),
                    body: label(lang, "ជ្រើសឈ្មោះក្នុងបញ្ជី ដើម្បីមើលកំណត់ត្រា និងបញ្ជីត្រួតពិនិត្យ។",
                        "Choose a name in the queue to see the records and eligibility checklist.").to_owned(),
                }
            }
        }
    };
    rsx! {
        div { class: "committee-page",
            a { class: "skip-link", href: "#committee-main", {tr(lang, MsgKey::UiSkipToContent)} }
            header { class: "shell-bar",
                span { class: "shell-brand", Ico { icon: Icon::ShieldCheck } {tr(lang, MsgKey::AppName)} }
                Link { to: review_preview::student_route(), class: "committee-switch",
                    {label(lang, "សិស្ស", "Student")}
                }
                LanguageSwitch {}
            }
            p { class: "committee-preview-note",
                {label(lang, "ទិន្នន័យសាកល្បង · ការផ្លាស់ប្តូររក្សាទុកតែក្នុងផ្ទាំងនេះ", "Demo data · Changes stay in this tab")}
            }
            main { id: "committee-main", tabindex: "-1", class: "committee-main",
                SplitView { list_label: queue_label.to_owned(), list, detail }
            }
        }
    }
}

fn queue_shortcuts(event: &KeyboardEvent) {
    if event.modifiers().ctrl() || event.modifiers().alt() || event.modifiers().meta() {
        return;
    }
    let direction = match event.key() {
        Key::ArrowDown => 1,
        Key::ArrowUp => -1,
        Key::Character(key) if key == "j" => 1,
        Key::Character(key) if key == "k" => -1,
        _ => return,
    };
    event.prevent_default();
    document::eval(&format!(
        "const rows = Array.from(document.querySelectorAll('.committee-queue .queue-item'));
         const focused = rows.indexOf(document.activeElement);
         if (focused >= 0) rows[focused + {direction}]?.focus();"
    ));
}

#[component]
fn ReviewPanel(detail: ReviewDetail) -> Element {
    let lang = use_lang()();
    let mut error = use_signal(|| None::<MsgKey>);
    let app = &detail.application;
    let id = app.id;
    let version = app.version;
    rsx! {
        article { class: "split-detail-body stack stack-lg",
            header { class: "stack stack-sm",
                h2 {
                    class: "section-title",
                    tabindex: "-1",
                    onmounted: move |event| async move { let _ = event.set_focus(true).await; },
                    "{detail.student.name.get(lang)}"
                }
                p { class: "caption", "{app.program_name.get(lang)}"
                    if let Some(province) = &detail.student.province {
                        " · {province.get(lang)}"
                    }
                }
                div { class: "cluster", role: "status",
                    StatusBadge { status: app.status }
                    PriorityBadge { band: detail.evaluation.priority }
                }
            }
            for (index, flag) in detail.evaluation.flags.into_iter().enumerate() {
                FlagNotice { key: "{index}", flag }
            }
            div { class: "committee-review-grid",
                section { class: "stack stack-sm", aria_labelledby: "review-evidence",
                    h3 { id: "review-evidence", {label(lang, "កំណត់ត្រា", "Evidence")} }
                    ul { class: "records",
                        for (record, view) in record_views(lang, &app.evidence, fixtures::TODAY) {
                            RecordRow { key: "{record:?}", record, view, compact: true, explain: false }
                        }
                    }
                }
                section { class: "stack stack-sm", aria_labelledby: "review-checklist",
                    h3 { id: "review-checklist", {label(lang, "បញ្ជីត្រួតពិនិត្យលក្ខខណ្ឌ", "Eligibility checklist")} }
                    ul { class: "committee-checklist",
                        for check in detail.evaluation.checks {
                            {
                                let (tone, icon) = match check.outcome {
                                    CheckOutcome::Pass => (Tone::Success, Icon::CircleCheck),
                                    CheckOutcome::Fail | CheckOutcome::NeedsHuman => (Tone::Attention, Icon::Flag),
                                    CheckOutcome::Missing => (Tone::Neutral, Icon::CircleDashed),
                                };
                                rsx! {
                                    li { key: "{check.rule:?}", class: "stack stack-sm",
                                        strong { {tr(lang, check.rule.label())} }
                                        Badge { tone, icon, {tr(lang, check.outcome.label())} }
                                        p { class: "caption", {tr(lang, check.explain)} }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            section { class: "stack stack-sm", aria_labelledby: "review-decision",
                h3 { id: "review-decision", {label(lang, "ការសម្រេច", "Decision")} }
                if app.status == ApplicationStatus::UnderReview {
                    DecisionBar {
                        error: error().map(|key| tr(lang, key).to_owned()),
                        on_submit: move |(action, reason)| {
                            let request = DecisionRequest { action, reason, expected_version: Some(version) };
                            error.set(review_preview::decide(id, request).err().map(|err| err.message_key));
                        },
                    }
                } else {
                    p { {tr(lang, app.status.label())} }
                }
            }
            section { class: "stack stack-sm", aria_labelledby: "review-history",
                h3 { id: "review-history", {tr(lang, MsgKey::TimelineTitle)} }
                Timeline { items: detail.timeline.iter().map(TimelineItem::from).collect::<Vec<_>>() }
            }
        }
    }
}
