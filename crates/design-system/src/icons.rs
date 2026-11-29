use lepticons::Icon;
use leptos::prelude::*;

use crate::tooltip::Tooltip;

pub use lepticons::LucideGlyph;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconSize {
    Small,
    Standard,
    Large,
    ExtraLarge,
    Illustration,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconTone {
    #[default]
    Inherit,
    Muted,
    Subdued,
    Accent,
    Faded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconStyle {
    size: IconSize,
    tone: IconTone,
}

impl IconSize {
    #[must_use]
    pub const fn with(self, tone: IconTone) -> IconStyle {
        IconStyle { size: self, tone }
    }

    const fn class(self) -> &'static str {
        match self {
            Self::Small => "size-3.5 shrink-0",
            Self::Standard => "size-4 shrink-0",
            Self::Large => "size-5 shrink-0",
            Self::ExtraLarge => "size-6 shrink-0",
            Self::Illustration => "size-10 shrink-0",
        }
    }
}

impl IconTone {
    const fn class(self) -> &'static str {
        match self {
            Self::Inherit => "",
            Self::Muted => "text-gray-400",
            Self::Subdued => "text-gray-500",
            Self::Accent => "text-accent-600",
            Self::Faded => "opacity-70",
        }
    }
}

impl From<IconStyle> for String {
    fn from(style: IconStyle) -> Self {
        format!("{} {}", style.size.class(), style.tone.class())
            .trim_end()
            .to_owned()
    }
}

impl From<IconSize> for String {
    fn from(size: IconSize) -> Self {
        size.with(IconTone::Inherit).into()
    }
}

pub fn icon(glyph: LucideGlyph, class: impl Into<String>) -> AnyView {
    let class = class.into();
    view! { <Icon glyph=glyph class=class /> }.into_any()
}

pub fn spinner(class: impl Into<String>) -> AnyView {
    let class = format!("animate-spin {}", class.into());
    view! { <Icon glyph=LucideGlyph::LoaderCircle class=class /> }.into_any()
}

#[must_use]
pub fn loading_indicator() -> AnyView {
    view! {
        <div class="flex justify-center py-8" role="status" aria-label="Loading">
            <Icon glyph=LucideGlyph::LoaderCircle class="w-5 h-5 text-gray-400 animate-spin" />
        </div>
    }
    .into_any()
}

pub fn labelled_icon(glyph: LucideGlyph, class: impl Into<String>, title: &'static str) -> AnyView {
    let class = class.into();
    view! {
        <Tooltip label=title>
            <span class="inline-flex" role="img" aria-label=title>
                <Icon glyph=glyph class=class />
            </span>
        </Tooltip>
    }
    .into_any()
}
