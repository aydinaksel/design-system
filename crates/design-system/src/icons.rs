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

#[must_use]
pub fn contained(glyph: LucideGlyph) -> AnyView {
    view! { <Icon glyph=glyph /> }.into_any()
}

#[must_use]
pub fn contained_spinner() -> AnyView {
    view! { <Icon glyph=LucideGlyph::LoaderCircle class="animate-spin" /> }.into_any()
}

#[must_use]
pub fn line_icon(glyph: LucideGlyph, size: IconSize, colour: &'static str) -> AnyView {
    view! {
        <span aria-hidden="true" class=format!("flex h-lh shrink-0 items-center {colour}")>
            <Icon glyph=glyph class=String::from(size) />
        </span>
    }
    .into_any()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpandMotion {
    FlipsUp,
    TurnsDown,
}

#[must_use]
pub fn expand_indicator(motion: ExpandMotion, size: IconSize) -> AnyView {
    let (glyph, class) = match motion {
        ExpandMotion::FlipsUp => (
            LucideGlyph::ChevronDown,
            "flex h-lh shrink-0 items-center text-gray-400 transition-[rotate,color] duration-200 motion-reduce:transition-none group-hover/expander:text-gray-600 group-open/expander:rotate-180 group-aria-expanded/expander:rotate-180",
        ),
        ExpandMotion::TurnsDown => (
            LucideGlyph::ChevronRight,
            "flex h-lh shrink-0 items-center text-gray-400 transition-[rotate,color] duration-200 motion-reduce:transition-none group-hover/expander:text-gray-600 group-open/expander:rotate-90 group-aria-expanded/expander:rotate-90",
        ),
    };
    view! {
        <span aria-hidden="true" class=class>
            <Icon glyph=glyph class=String::from(size) />
        </span>
    }
    .into_any()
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
