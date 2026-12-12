//! `/styleguide`: every component in every state, in Khmer and English
//! (switch in the header). Sample data is the seeded demo personas.

use dioxus::prelude::*;
use domain::fixtures::{self, Persona};
use domain::{
    ApplicationStatus, DecisionOutcome, EventKind, Flag, MsgKey, PriorityBand, RecordKind, Role,
    UnavailableReason, evaluate,
};
use time::macros::datetime;

use crate::components::{
    Badge, Button, ButtonVariant, DecisionBar, EmptyState, ErrorState, FilterChip, FlagNotice,
    LanguageSwitch, OfflineBanner, PriorityBadge, QueueItemSkeleton, QueueRow, RecordRow,
    RecordView, RecordsLive, SelectField, Skeleton, SortHeader, SplitView, StatusBadge, Stepper,
    TextArea, TextField, Timeline, TimelineItem, Toast, ToastRegion, Tone,
};
use crate::i18n::{bi, tr, use_lang};
use crate::icons::{Ico, Icon};

#[component]
pub fn Styleguide() -> Element {
    let lang = use_lang()();
    rsx! {
        a { class: "skip-link", href: "#sg-main", {tr(lang, MsgKey::UiSkipToContent)} }
        header { class: "shell-bar",
            span { class: "shell-brand",
                Ico { icon: Icon::ShieldCheck }
                {tr(lang, MsgKey::AppName)}
                span { class: "shell-sub", {bi(lang, "ប្រព័ន្ធរចនា", "Design system")} }
            }
            nav { class: "sg-nav", "aria-label": bi(lang, "ផ្ទៃប្រើប្រាស់", "Surfaces"),
                a { href: "#records", {tr(lang, MsgKey::RoleStudent)} }
                a { href: "#committee", {bi(lang, "គណៈកម្មការ", "Committee")} }
            }
            LanguageSwitch {}
        }
        main { class: "sg", id: "sg-main",
            SgRecords {}
            SgStatus {}
            SgButtons {}
            SgFields {}
            SgProgress {}
            SgFeedback {}
            SgCommittee {}
        }
    }
}

#[component]
fn Section(id: String, title: String, note: String, children: Element) -> Element {
    rsx! {
        section { class: "sg-section", id: "{id}", "aria-labelledby": "{id}-h",
            div { class: "sg-head",
                h2 { class: "section-title", id: "{id}-h", "{title}" }
                p { class: "muted", "{note}" }
            }
            {children}
        }
    }
}

#[component]
fn Specimen(label: String, #[props(default)] wide: bool, children: Element) -> Element {
    rsx! {
        div { class: if wide { "sg-specimen sg-wide" } else { "sg-specimen" },
            p { class: "sg-label", "{label}" }
            {children}
        }
    }
}

// ---------------------------------------------------------------- records

fn views(lang: domain::Lang, p: &Persona) -> [(RecordKind, RecordView); 3] {
    [
        (
            RecordKind::IdPoor,
            RecordView::idpoor(lang, &p.evidence.idpoor, fixtures::TODAY),
        ),
        (RecordKind::BacII, RecordView::exam(lang, &p.evidence.exam)),
        (
            RecordKind::Enrollment,
            RecordView::enrollment(lang, &p.evidence.enrollment),
        ),
    ]
}

#[component]
fn SgRecords() -> Element {
    let lang = use_lang()();
    let sophea = views(lang, &fixtures::sophea());
    let dara = views(lang, &fixtures::dara());
    let unavailable = RecordView::Unavailable {
        reason: UnavailableReason::Timeout,
        retry_after_secs: Some(5),
    };
    rsx! {
        Section {
            id: "records",
            title: bi(lang, "ជួរកំណត់ត្រាដែលបានផ្ទៀងផ្ទាត់", "Verified Record row").to_owned(),
            note: bi(lang, "ស្ថានភាពទាំងបួន៖ កំពុងស្នើសុំ បានផ្ទៀងផ្ទាត់ រកមិនឃើញ និងសេវាមិនឆ្លើយតប។", "All four states: requesting, verified, not found, service not responding.").to_owned(),
            div { class: "sg-grid",
                Specimen { label: bi(lang, "សិស្ស · ស្ថានភាពទាំងបួន", "Student · four states").to_owned(),
                    ul { class: "records",
                        RecordRow { record: RecordKind::IdPoor, view: sophea[0].1.clone() }
                        RecordRow { record: RecordKind::BacII, view: RecordView::Pending }
                        RecordRow { record: RecordKind::IdPoor, view: dara[0].1.clone() }
                        RecordRow { record: RecordKind::IdPoor, view: unavailable, on_retry: move |()| {} }
                    }
                }
                Specimen { label: bi(lang, "មកដល់ម្តងមួយៗ", "Arriving one by one").to_owned(),
                    SgArrival {}
                }
                Specimen { label: bi(lang, "គណៈកម្មការ · បង្រួម (បុប្ផា សុខា)", "Committee · compact (Bopha, Sokha)").to_owned(),
                    SgCompactRecords {}
                }
            }
        }
    }
}

#[component]
fn SgArrival() -> Element {
    let lang = use_lang()();
    let mut step = use_signal(|| 0_usize);
    let all = views(lang, &fixtures::sophea());
    let done = step();
    let message = domain::tf(
        lang,
        MsgKey::RecordsProgress,
        &[("done", &done.to_string()), ("total", "3")],
    );
    rsx! {
        div { class: "stack",
            ul { class: "records",
                for (i, (record, view)) in all.into_iter().enumerate() {
                    RecordRow {
                        key: "{i}",
                        record,
                        view: if i < done { view } else { RecordView::Pending },
                        animate: true,
                    }
                }
            }
            RecordsLive { message: message.clone() }
            p { class: "caption tabular", "aria-hidden": "true", "{message}" }
            div { class: "cluster",
                Button { variant: ButtonVariant::Secondary, compact: true, icon: Icon::ChevronRight,
                    disabled: done >= 3,
                    onclick: move |_| step.set((step() + 1).min(3)),
                    {bi(lang, "កំណត់ត្រាបន្ទាប់", "Next record")}
                }
                Button { variant: ButtonVariant::Quiet, compact: true, icon: Icon::RefreshCw,
                    onclick: move |_| step.set(0),
                    {bi(lang, "ចាប់ផ្តើមឡើងវិញ", "Start over")}
                }
            }
        }
    }
}

#[component]
fn SgCompactRecords() -> Element {
    let lang = use_lang()();
    let bopha = views(lang, &fixtures::bopha());
    let sokha = views(lang, &fixtures::sokha());
    rsx! {
        ul { class: "records",
            RecordRow { record: RecordKind::IdPoor, view: bopha[0].1.clone(), compact: true }
            RecordRow { record: RecordKind::Enrollment, view: sokha[2].1.clone(), compact: true }
            RecordRow { record: RecordKind::IdPoor, view: views(lang, &fixtures::dara())[0].1.clone(), compact: true, explain: false }
        }
    }
}

// ---------------------------------------------------------------- status

const ALL_STATUSES: [ApplicationStatus; 9] = [
    ApplicationStatus::Draft,
    ApplicationStatus::Submitted,
    ApplicationStatus::Verifying,
    ApplicationStatus::UnderReview,
    ApplicationStatus::NeedsInfo,
    ApplicationStatus::Approved,
    ApplicationStatus::Waitlisted,
    ApplicationStatus::Rejected,
    ApplicationStatus::Withdrawn,
];

fn all_flags() -> [Flag; 6] {
    [
        Flag::SelfDeclaredLowIncomeButNotInIdPoor,
        Flag::IdPoorExpired,
        Flag::EnrollmentNotActive,
        Flag::BacIIBelowMinimum,
        Flag::RecordNotFound {
            record: RecordKind::BacII,
        },
        Flag::ServiceUnavailable {
            record: RecordKind::IdPoor,
        },
    ]
}

#[component]
fn SgStatus() -> Element {
    let lang = use_lang()();
    let mut pressed = use_signal(|| [true, false, false]);
    let chips = [
        (bi(lang, "មានទង់សញ្ញា", "Flagged"), 3_u32, Some(Icon::Flag)),
        (bi(lang, "អាទិភាពខ្ពស់", "High priority"), 2, None),
        (bi(lang, "កំពុងផ្ទៀងផ្ទាត់", "Verifying"), 1, Some(Icon::Hourglass)),
    ];
    rsx! {
        Section {
            id: "status",
            title: bi(lang, "ស្ថានភាព អាទិភាព និងទង់សញ្ញា", "Status, priority and flags").to_owned(),
            note: bi(lang, "ពណ៌តែងតែមកជាមួយរូបតំណាង និងអក្សរ។ ទង់សញ្ញាជាការពិតសម្រាប់អ្នកពិនិត្យ មិនមែនជាការសម្រេចទេ។", "Colour always comes with an icon and words. A flag is a fact for the reviewer, never a verdict.").to_owned(),
            div { class: "sg-grid",
                Specimen { label: bi(lang, "ស្ថានភាពពាក្យសុំ", "Application status").to_owned(),
                    div { class: "cluster",
                        for s in ALL_STATUSES { StatusBadge { key: "{s:?}", status: s } }
                    }
                    p { class: "sg-label", style: "margin-top: var(--space-4)", {bi(lang, "ស្លាកទូទៅ", "Generic badges")} }
                    div { class: "cluster",
                        Badge { tone: Tone::Info, icon: Icon::Clock, {bi(lang, "ផុតកំណត់ 31 មីនា 2027", "Deadline 31 Mar 2027")} }
                        Badge { tone: Tone::Ink, icon: Icon::ShieldCheck, {tr(lang, MsgKey::ConsentChannelSelf)} }
                        Badge { tone: Tone::Neutral, {bi(lang, "កន្លែង 120", "120 seats")} }
                    }
                }
                Specimen { label: bi(lang, "អាទិភាព", "Priority").to_owned(),
                    div { class: "cluster", style: "--cluster-gap: var(--space-4)",
                        for b in [PriorityBand::High, PriorityBand::Medium, PriorityBand::Standard, PriorityBand::Undetermined] {
                            PriorityBadge { key: "{b:?}", band: b }
                        }
                    }
                    p { class: "sg-label", style: "margin-top: var(--space-4)", {bi(lang, "តម្រង", "Filters")} }
                    div { class: "cluster",
                        for (i, (label, count, icon)) in chips.into_iter().enumerate() {
                            FilterChip {
                                key: "{i}",
                                label: label.to_owned(),
                                count,
                                icon,
                                pressed: pressed()[i],
                                onclick: move |_| pressed.with_mut(|p| p[i] = !p[i]),
                            }
                        }
                    }
                }
                Specimen { label: bi(lang, "ទង់សញ្ញា · ពេញ", "Flags · full").to_owned(),
                    div { class: "stack stack-sm",
                        for (i, f) in all_flags().into_iter().enumerate() { FlagNotice { key: "{i}", flag: f } }
                    }
                }
                Specimen { label: bi(lang, "ទង់សញ្ញា · ក្នុងជួរ", "Flags · in the queue").to_owned(),
                    div { class: "cluster",
                        for (i, f) in all_flags().into_iter().enumerate() { FlagNotice { key: "{i}", flag: f, compact: true } }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- buttons

#[component]
fn SgButtons() -> Element {
    let lang = use_lang()();
    let next = tr(lang, MsgKey::UiContinue);
    let back = tr(lang, MsgKey::UiBack);
    rsx! {
        Section {
            id: "buttons",
            title: bi(lang, "ប៊ូតុង", "Buttons").to_owned(),
            note: bi(lang, "ពណ៌ទឹកក្រូចសម្រាប់សកម្មភាពចម្បងតែមួយគត់នៅលើអេក្រង់។", "Orange is for the one primary action on a screen.").to_owned(),
            div { class: "sg-grid",
                Specimen { label: bi(lang, "ប្រភេទ និងស្ថានភាព", "Variants and states").to_owned(),
                    div { class: "sg-button-grid",
                        Button { {next} }
                        Button { disabled: true, {next} }
                        Button { loading: true, {next} }
                        Button { variant: ButtonVariant::Secondary, icon: Icon::ChevronLeft, {back} }
                        Button { variant: ButtonVariant::Secondary, disabled: true, {back} }
                        Button { variant: ButtonVariant::Quiet, {tr(lang, MsgKey::UiDismiss)} }
                    }
                }
                Specimen { label: bi(lang, "បង្រួម (កុំព្យូទ័រ)", "Compact (desktop)").to_owned(),
                    div { class: "cluster",
                        Button { compact: true, icon: Icon::Check, {tr(lang, MsgKey::DecisionSubmit)} }
                        Button { compact: true, variant: ButtonVariant::Secondary, icon: Icon::RefreshCw, {tr(lang, MsgKey::UiTryAgain)} }
                        Button { compact: true, variant: ButtonVariant::Quiet, {tr(lang, MsgKey::QueueClearFilters)} }
                    }
                }
                Specimen { label: bi(lang, "សកម្មភាពភ្ជាប់នៅខាងក្រោម (ទូរសព្ទ)", "Pinned action (phone)").to_owned(),
                    div { class: "sg-phone",
                        div { class: "sg-phone-body",
                            Stepper { step: 4, total: 4 }
                            p { class: "muted", {tr(lang, MsgKey::AppTagline)} }
                        }
                        div { class: "action-bar sg-static",
                            div { class: "action-bar-inner",
                                Button { block: true, icon_end: Icon::ChevronRight, {tr(lang, MsgKey::SignInWithCamDigiKey)} }
                                Button { block: true, variant: ButtonVariant::Quiet, {back} }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- fields

#[component]
fn SgFields() -> Element {
    let lang = use_lang()();
    let mut statement = use_signal(String::new);
    let options = vec![
        (
            "all".to_owned(),
            bi(lang, "កម្មវិធីទាំងអស់", "All programmes").to_owned(),
        ),
        (
            "moeys".to_owned(),
            bi(lang, "អាហារូបករណ៍ថ្នាក់ជាតិ 2027", "National Scholarship 2027").to_owned(),
        ),
    ];
    rsx! {
        Section {
            id: "fields",
            title: bi(lang, "វាលបញ្ចូល", "Fields").to_owned(),
            note: bi(lang, "ស្លាកនៅខាងលើជានិច្ច។ កំហុសប្រាប់ពីបញ្ហា និងវិធីដោះស្រាយ។", "Labels always sit above. Errors name the problem and the fix.").to_owned(),
            div { class: "sg-grid",
                Specimen { label: bi(lang, "អត្ថបទ", "Text").to_owned(),
                    div { class: "stack",
                        TextField {
                            id: "sg-phone",
                            label: bi(lang, "លេខទូរសព្ទ (មិនចាំបាច់)", "Phone number (optional)").to_owned(),
                            hint: bi(lang, "យើងប្រើវាតែដើម្បីប្រាប់អ្នកអំពីពាក្យសុំរបស់អ្នកប៉ុណ្ណោះ។", "We only use it to tell you about your application.").to_owned(),
                            input_type: "tel",
                            value: "012 345 678",
                        }
                        TextField {
                            id: "sg-phone-error",
                            label: bi(lang, "លេខទូរសព្ទ (មិនចាំបាច់)", "Phone number (optional)").to_owned(),
                            input_type: "tel",
                            value: "012 34",
                            error: bi(lang, "លេខនេះខ្លីពេក។ សូមបញ្ចូល 9 ឬ 10 ខ្ទង់ ដូចជា 012 345 678។", "This number is too short. Enter 9 or 10 digits, like 012 345 678.").to_owned(),
                        }
                        TextField { id: "sg-disabled", label: tr(lang, MsgKey::RecordIdPoor).to_owned(), value: tr(lang, MsgKey::IdPoorEligible), disabled: true }
                    }
                }
                Specimen { label: bi(lang, "អត្ថបទវែង និងជម្រើស", "Long text and select").to_owned(),
                    div { class: "stack",
                        TextArea {
                            id: "sg-statement",
                            label: bi(lang, "ប្រាប់យើងបន្ថែម (មិនចាំបាច់)", "Anything else we should know (optional)").to_owned(),
                            value: statement(),
                            max_chars: 300_usize,
                            oninput: move |evt: FormEvent| statement.set(evt.value()),
                        }
                        SelectField { id: "sg-programme", label: bi(lang, "កម្មវិធី", "Programme").to_owned(), options, value: "moeys" }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- progress

fn sophea_timeline(lang: domain::Lang) -> Vec<TimelineItem> {
    let reason = bi(
        lang,
        "IDPoor កម្រិត 1 និងបាក់ឌុបនិទ្ទេស B ត្រូវបានផ្ទៀងផ្ទាត់។ កំពុងសិក្សាឆ្នាំទី 1។ បំពេញលក្ខខណ្ឌទាំងអស់។",
        "IDPoor Level 1 and BacII grade B verified. Studying in Year 1. Meets every criterion.",
    )
    .to_owned();
    vec![
        TimelineItem {
            kind: EventKind::Created,
            at: datetime!(2026-12-12 03:40 UTC),
            actor: None,
        },
        TimelineItem {
            kind: EventKind::ConsentGranted {
                records: RecordKind::ALL.to_vec(),
            },
            at: datetime!(2026-12-12 03:41 UTC),
            actor: None,
        },
        TimelineItem {
            kind: EventKind::Submitted,
            at: datetime!(2026-12-12 03:43 UTC),
            actor: None,
        },
        TimelineItem {
            kind: EventKind::VerificationCompleted,
            at: datetime!(2026-12-12 03:43 UTC),
            actor: None,
        },
        TimelineItem {
            kind: EventKind::Decided {
                outcome: DecisionOutcome::Approve,
                reason,
            },
            at: datetime!(2026-12-12 07:15 UTC),
            actor: Some(Role::Reviewer),
        },
    ]
}

fn vichea_timeline() -> Vec<TimelineItem> {
    vec![
        TimelineItem {
            kind: EventKind::Submitted,
            at: datetime!(2026-12-12 04:02 UTC),
            actor: None,
        },
        TimelineItem {
            kind: EventKind::VerificationStarted,
            at: datetime!(2026-12-12 04:02 UTC),
            actor: None,
        },
        TimelineItem {
            kind: EventKind::VerificationRetryScheduled {
                records: vec![RecordKind::IdPoor],
                retry_after_secs: Some(5),
            },
            at: datetime!(2026-12-12 04:03 UTC),
            actor: None,
        },
    ]
}

#[component]
fn SgProgress() -> Element {
    let lang = use_lang()();
    rsx! {
        Section {
            id: "progress",
            title: bi(lang, "ជំហាន និងដំណើរការពាក្យសុំ", "Steps and the status timeline").to_owned(),
            note: bi(lang, "ដំណើរការពាក្យសុំបង្ហាញដូចគ្នាទាំងសិស្ស និងគណៈកម្មការ។", "The timeline looks the same to the student and the committee.").to_owned(),
            div { class: "sg-grid",
                Specimen { label: bi(lang, "ជំហាន", "Stepper").to_owned(),
                    div { class: "stack",
                        for i in 1..=4_u8 { Stepper { key: "{i}", step: i, total: 4 } }
                    }
                }
                Specimen { label: bi(lang, "សុភា · បានអនុម័ត", "Sophea · approved").to_owned(),
                    Timeline { items: sophea_timeline(lang) }
                }
                Specimen { label: bi(lang, "វិជ្ជា · កំពុងព្យាយាមម្តងទៀត", "Vichea · retrying").to_owned(),
                    Timeline { items: vichea_timeline() }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- feedback

#[component]
fn SgFeedback() -> Element {
    let lang = use_lang()();
    rsx! {
        Section {
            id: "feedback",
            title: bi(lang, "សារ ស្ថានភាពទទេ កំហុស និងការផ្ទុក", "Messages, empty, error and loading").to_owned(),
            note: bi(lang, "មិនដែលបន្ទោសសិស្សចំពោះបញ្ហាហេដ្ឋារចនាសម្ព័ន្ធ។", "Never blame the student for infrastructure.").to_owned(),
            div { class: "sg-grid",
                Specimen { label: bi(lang, "សារខ្លី", "Toasts").to_owned(),
                    div { class: "stack stack-sm",
                        Toast { inline: true, tone: Tone::Success, message: tr(lang, MsgKey::EventSubmitted).to_owned(), on_dismiss: move |()| {} }
                        Toast { inline: true, tone: Tone::Info, message: tr(lang, MsgKey::EventVerificationRetry).to_owned() }
                        Toast { inline: true, tone: Tone::Attention, message: tr(lang, MsgKey::EventInfoRequested).to_owned() }
                        Toast { inline: true, tone: Tone::Danger, message: tr(lang, MsgKey::ErrorConflict).to_owned(), on_dismiss: move |()| {} }
                    }
                }
                Specimen { label: bi(lang, "ក្រៅបណ្តាញ និងកំហុស", "Offline and error").to_owned(),
                    div { class: "stack",
                        OfflineBanner {}
                        ErrorState {
                            title: tr(lang, MsgKey::UiLoadErrorTitle).to_owned(),
                            body: tr(lang, MsgKey::ErrorServiceUnavailable).to_owned(),
                            on_retry: move |()| {},
                        }
                    }
                }
                Specimen { label: bi(lang, "ទទេ", "Empty").to_owned(),
                    EmptyState {
                        icon: Icon::Inbox,
                        title: tr(lang, MsgKey::StudentNoApplicationsTitle).to_owned(),
                        body: tr(lang, MsgKey::StudentNoApplicationsBody).to_owned(),
                        Button { icon_end: Icon::ChevronRight, {tr(lang, MsgKey::StudentBrowseScholarships)} }
                    }
                    EmptyState {
                        icon: Icon::SearchX,
                        title: tr(lang, MsgKey::QueueEmptyTitle).to_owned(),
                        body: tr(lang, MsgKey::QueueEmptyBody).to_owned(),
                        Button { variant: ButtonVariant::Secondary, compact: true, {tr(lang, MsgKey::QueueClearFilters)} }
                    }
                }
                Specimen { label: bi(lang, "កំពុងផ្ទុក", "Loading").to_owned(),
                    div { class: "stack",
                        div { class: "stack stack-sm", "aria-hidden": "true",
                            Skeleton { width: "70%", height: "1.75rem" }
                            Skeleton { width: "45%", height: "1rem" }
                        }
                        ul { class: "records",
                            RecordRow { record: RecordKind::Enrollment, view: RecordView::Pending }
                        }
                        div { class: "sg-queue-frame",
                            QueueItemSkeleton {}
                            QueueItemSkeleton {}
                        }
                        p { class: "sr-only", role: "status", {tr(lang, MsgKey::UiLoading)} }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- committee

struct Row {
    persona: Persona,
    status: ApplicationStatus,
    priority: PriorityBand,
    flags: Vec<Flag>,
    submitted: time::OffsetDateTime,
}

fn queue() -> Vec<Row> {
    let program = fixtures::moeys_program();
    let entries = [
        (
            fixtures::sophea(),
            ApplicationStatus::UnderReview,
            datetime!(2026-12-12 03:43 UTC),
        ),
        (
            fixtures::dara(),
            ApplicationStatus::UnderReview,
            datetime!(2026-12-12 03:58 UTC),
        ),
        (
            fixtures::bopha(),
            ApplicationStatus::UnderReview,
            datetime!(2026-12-11 09:20 UTC),
        ),
        (
            fixtures::vichea(),
            ApplicationStatus::Verifying,
            datetime!(2026-12-12 04:02 UTC),
        ),
        (
            fixtures::sokha(),
            ApplicationStatus::UnderReview,
            datetime!(2026-12-10 14:05 UTC),
        ),
    ];
    entries
        .into_iter()
        .map(|(persona, status, submitted)| {
            let e = evaluate(
                &program,
                &persona.declaration,
                &persona.evidence,
                fixtures::TODAY,
            );
            Row {
                persona,
                status,
                priority: e.priority,
                flags: e.flags,
                submitted,
            }
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum SortBy {
    Name,
    Priority,
    Submitted,
}

#[component]
fn SgCommittee() -> Element {
    let lang = use_lang()();
    rsx! {
        Section {
            id: "committee",
            title: bi(lang, "គណៈកម្មការ៖ តារាង ទិដ្ឋភាពបំបែក និងរបារសម្រេច", "Committee: table, split view and decision bar").to_owned(),
            note: bi(lang, "ក្រាស់ អាចតម្រៀប និងប្រើក្តារចុចបាន។ ហេតុផលគឺចាំបាច់។", "Dense, sortable, keyboard-friendly. A reason is always required.").to_owned(),
            Specimen { label: bi(lang, "តារាងជួរពាក្យសុំ", "Queue table").to_owned(), wide: true,
                SgTable {}
            }
            Specimen { label: bi(lang, "ទិដ្ឋភាពបំបែក", "Split view").to_owned(), wide: true,
                SgSplit {}
            }
            div { class: "sg-grid",
                Specimen { label: bi(lang, "របារសម្រេច · ខ្វះហេតុផល", "Decision bar · reason missing").to_owned(),
                    div { class: "sg-frame",
                        DecisionBar { initial: shared::ReviewAction::Reject, show_errors: true, on_submit: move |_| {} }
                    }
                }
                Specimen { label: bi(lang, "របារសម្រេច · កំហុសពីម៉ាស៊ីនមេ", "Decision bar · server conflict").to_owned(),
                    div { class: "sg-frame",
                        DecisionBar {
                            initial: shared::ReviewAction::Approve,
                            error: tr(lang, MsgKey::ErrorConflict).to_owned(),
                            on_submit: move |_| {},
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SgTable() -> Element {
    let lang = use_lang()();
    let mut sort = use_signal(|| (SortBy::Priority, true));
    let mut selected = use_signal(|| 0_usize);
    let mut rows = queue();
    let (by, asc) = sort();
    rows.sort_by(|a, b| {
        let o = match by {
            SortBy::Name => a.persona.name.get(lang).cmp(b.persona.name.get(lang)),
            SortBy::Priority => a.priority.cmp(&b.priority),
            SortBy::Submitted => a.submitted.cmp(&b.submitted),
        };
        if asc { o } else { o.reverse() }
    });
    let mut click = move |col: SortBy| {
        let (cur, asc) = sort();
        sort.set((col, if cur == col { !asc } else { true }));
    };
    let state = move |col: SortBy| (by == col).then_some(asc);
    rsx! {
        div { class: "table-wrap sg-table",
            table { class: "table",
                thead {
                    tr {
                        SortHeader { label: bi(lang, "អ្នកដាក់ពាក្យ", "Applicant").to_owned(), sorted: state(SortBy::Name), onclick: move |_| click(SortBy::Name) }
                        SortHeader { label: bi(lang, "អាទិភាព", "Priority").to_owned(), sorted: state(SortBy::Priority), onclick: move |_| click(SortBy::Priority) }
                        th { scope: "col", {bi(lang, "ទង់សញ្ញា", "Flags")} }
                        th { scope: "col", {bi(lang, "ស្ថានភាព", "Status")} }
                        SortHeader { label: bi(lang, "បានដាក់", "Submitted").to_owned(), sorted: state(SortBy::Submitted), onclick: move |_| click(SortBy::Submitted) }
                    }
                }
                tbody {
                    for (i, row) in rows.into_iter().enumerate() {
                        tr {
                            key: "{row.persona.key}",
                            tabindex: "0",
                            "aria-selected": if selected() == i { "true" } else { "false" },
                            onclick: move |_| selected.set(i),
                            td {
                                div { class: "cell-name", {row.persona.name.get(lang).to_owned()} }
                                div { class: "cell-sub", {row.persona.province.get(lang).to_owned()} }
                            }
                            td { PriorityBadge { band: row.priority } }
                            td {
                                div { class: "cluster",
                                    for (j, f) in row.flags.into_iter().enumerate() { FlagNotice { key: "{j}", flag: f, compact: true } }
                                }
                            }
                            td { StatusBadge { status: row.status } }
                            td { class: "tabular", time { {domain::format_date_time(lang, row.submitted)} } }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SgSplit() -> Element {
    let lang = use_lang()();
    let mut current = use_signal(|| 1_usize);
    let mut toast = use_signal(|| None::<String>);
    let rows = queue();
    let list_label = bi(lang, "ជួរពាក្យសុំ", "Application queue").to_owned();
    rsx! {
        div { class: "sg-split",
            SplitView {
                list_label,
                list: rsx! {
                    div { class: "queue-toolbar",
                        TextField { id: "sg-search", label: bi(lang, "ស្វែងរកតាមឈ្មោះ", "Search by name").to_owned(), compact: true }
                    }
                    ul { class: "queue",
                        for (i, row) in rows.iter().enumerate() {
                            QueueRow {
                                key: "{row.persona.key}",
                                name: row.persona.name.get(lang).to_owned(),
                                sub: row.persona.province.get(lang).to_owned(),
                                status: row.status,
                                priority: row.priority,
                                flags: row.flags.clone(),
                                current: current() == i,
                                onclick: move |_| current.set(i),
                            }
                        }
                    }
                },
                detail: rsx! {
                    SgDetail { index: current() }
                    DecisionBar {
                        on_submit: move |(action, _reason): (shared::ReviewAction, String)| {
                            toast.set(Some(tr(lang, action.label()).to_owned()));
                        },
                    }
                },
            }
        }
        if let Some(message) = toast() {
            ToastRegion {
                Toast { tone: Tone::Success, message, on_dismiss: move |()| toast.set(None) }
            }
        }
    }
}

#[component]
fn SgDetail(index: usize) -> Element {
    let lang = use_lang()();
    let rows = queue();
    let Some(row) = rows.into_iter().nth(index) else {
        return rsx! {};
    };
    let records = views(lang, &row.persona);
    let declared = if row.persona.declaration.low_income_household {
        tr(lang, MsgKey::DeclarationLowIncome)
    } else {
        "—"
    };
    rsx! {
        div { class: "split-detail-body stack stack-lg",
            div { class: "stack stack-sm",
                div { class: "cluster", style: "--cluster-gap: var(--space-3)",
                    h3 { class: "section-title", {row.persona.name.get(lang).to_owned()} }
                    StatusBadge { status: row.status }
                    PriorityBadge { band: row.priority }
                }
                p { class: "muted", {row.persona.province.get(lang).to_owned()} }
            }
            if !row.flags.is_empty() {
                div { class: "stack stack-sm",
                    for (i, f) in row.flags.iter().enumerate() { FlagNotice { key: "{i}", flag: *f } }
                }
            }
            div { class: "sg-detail-grid",
                div { class: "panel stack",
                    h4 { {bi(lang, "ពាក្យសុំ", "Application")} }
                    dl { class: "kv",
                        dt { {bi(lang, "សេចក្តីប្រកាស", "Declaration")} }
                        dd { "{declared}" }
                        dt { {bi(lang, "កម្មវិធី", "Programme")} }
                        dd { {fixtures::moeys_program().name.get(lang).to_owned()} }
                    }
                }
                div { class: "stack stack-sm",
                    h4 { {bi(lang, "ភស្តុតាងពីក្រសួង", "Evidence from the ministries")} }
                    ul { class: "records",
                        for (record, view) in records {
                            RecordRow { key: "{record:?}", record, view, compact: true, explain: false }
                        }
                    }
                }
            }
            p { class: "sg-note",
                Ico { icon: Icon::Eye }
                span { {bi(lang, "ការមើលនេះត្រូវបានកត់ត្រាក្នុងបញ្ជីការចូលមើលរបស់សិស្ស", "This view is recorded in the student’s access log")} }
            }
        }
    }
}
