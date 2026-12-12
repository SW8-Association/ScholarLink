//! ScholarLink design-system components. Every screen is built from these;
//! styles live in `assets/main.css` and use `assets/tokens.css` only.

mod badges;
mod button;
mod decision;
mod feedback;
mod field;
mod lang_switch;
mod record;
mod split;
mod stepper;
mod table;
mod timeline;

pub use badges::{Badge, FilterChip, FlagNotice, PriorityBadge, StatusBadge};
pub use button::{Button, ButtonVariant};
pub use decision::DecisionBar;
pub use feedback::{
    EmptyState, ErrorState, OfflineBanner, QueueItemSkeleton, Skeleton, Toast, ToastRegion,
};
pub use field::{SelectField, TextArea, TextField};
pub use lang_switch::LanguageSwitch;
pub use record::{RecordRow, RecordView, RecordsLive, record_views};
pub use split::SplitView;
pub use stepper::Stepper;
pub use table::{QueueRow, SortHeader};
pub use timeline::{Timeline, TimelineItem};

/// Semantic tone. Colour always comes with an icon and text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Attention,
    Success,
    Danger,
    Ink,
}

impl Tone {
    pub const fn class(self) -> &'static str {
        match self {
            Tone::Neutral => "tone-neutral",
            Tone::Info => "tone-info",
            Tone::Attention => "tone-attention",
            Tone::Success => "tone-success",
            Tone::Danger => "tone-danger",
            Tone::Ink => "tone-ink",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Tone::Neutral => "neutral",
            Tone::Info => "info",
            Tone::Attention => "attention",
            Tone::Success => "success",
            Tone::Danger => "danger",
            Tone::Ink => "ink",
        }
    }
}
