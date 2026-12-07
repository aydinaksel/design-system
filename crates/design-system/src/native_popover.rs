use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::HtmlDivElement;

use crate::element_key::ElementKey;

const OPEN_SELECTOR: &str = ":popover-open";
const ANCHOR_ATTRIBUTE: &str = "data-popover-anchor";
const FOLDED_ATTRIBUTE: &str = "data-folded";
const OPENS_ABOVE_ATTRIBUTE: &str = "data-opens-above";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PanelAlignment {
    Start,
    Center,
    End,
}

impl PanelAlignment {
    pub(crate) const fn attribute(self) -> &'static str {
        match self {
            Self::Start => "below-start",
            Self::Center => "below-center",
            Self::End => "below-end",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LightDismiss {
    ClosesAndBlocksThePage,
    Off,
}

impl LightDismiss {
    pub(crate) const fn popover_attribute(self) -> &'static str {
        match self {
            Self::ClosesAndBlocksThePage => "auto",
            Self::Off => "manual",
        }
    }

    pub(crate) fn blocks_page_attribute(self) -> Option<&'static str> {
        (self == Self::ClosesAndBlocksThePage).then_some("")
    }
}

#[derive(Clone, Copy)]
pub(crate) struct NativePopover {
    key: ElementKey,
    pub(crate) open: RwSignal<bool>,
    pub(crate) panel: NodeRef<Div>,
}

impl NativePopover {
    pub(crate) fn new(open: RwSignal<bool>) -> Self {
        let popover = Self {
            key: ElementKey::next(),
            open,
            panel: NodeRef::new(),
        };
        popover.keep_in_step();
        popover
    }

    fn anchor_name(self) -> String {
        format!("--popover-anchor-{}", self.key)
    }

    pub(crate) fn anchor_key(self) -> String {
        self.key.to_string()
    }

    pub(crate) fn trigger_style(self) -> String {
        format!("anchor-name: {}", self.anchor_name())
    }

    pub(crate) fn panel_style(self, gap_pixels: u32) -> String {
        format!(
            "position-anchor: {}; --popover-gap: {gap_pixels}px",
            self.anchor_name()
        )
    }

    fn keep_in_step(self) {
        Effect::new(move |_| {
            let open = self.open.get();
            let Some(panel) = self.panel.get() else {
                return;
            };
            let showing = panel.matches(OPEN_SELECTOR).unwrap_or(false);
            if open && !showing {
                self.unfold(&panel);
            } else if !open && showing {
                panel.hide_popover().unwrap_or_default();
            }
        });
    }

    fn opens_above_its_trigger(self, panel: &HtmlDivElement) -> bool {
        let trigger = document()
            .query_selector(&format!("[{ANCHOR_ATTRIBUTE}=\"{}\"]", self.key))
            .ok()
            .flatten();
        trigger.is_some_and(|trigger| {
            panel.get_bounding_client_rect().top() < trigger.get_bounding_client_rect().top()
        })
    }

    fn unfold(self, panel: &HtmlDivElement) {
        panel
            .set_attribute(FOLDED_ATTRIBUTE, "")
            .unwrap_or_default();
        panel.show_popover().unwrap_or_default();
        panel
            .toggle_attribute_with_force(OPENS_ABOVE_ATTRIBUTE, self.opens_above_its_trigger(panel))
            .unwrap_or_default();
        panel.offset_width();
        panel.remove_attribute(FOLDED_ATTRIBUTE).unwrap_or_default();
    }

    pub(crate) fn closed_by_the_browser(self) -> bool {
        let showing = self
            .panel
            .get_untracked()
            .is_some_and(|panel| panel.matches(OPEN_SELECTOR).unwrap_or(false));
        let closed = !showing && self.open.get_untracked();
        if closed {
            self.open.set(false);
        }
        closed
    }
}

#[component]
pub(crate) fn AnchoredPanel(
    popover: NativePopover,
    alignment: PanelAlignment,
    light_dismiss: LightDismiss,
    gap_pixels: u32,
    #[prop(into)] class: Signal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            node_ref=popover.panel
            popover=light_dismiss.popover_attribute()
            data-blocks-page=light_dismiss.blocks_page_attribute()
            data-popover-panel=alignment.attribute()
            style=popover.panel_style(gap_pixels)
            class=move || {
                format!(
                    "max-w-[calc(100vw-1rem)] rounded-xl border border-edge bg-surface shadow-lg focus:outline-none origin-top data-opens-above:origin-bottom [--fold-angle:-25deg] data-opens-above:[--fold-angle:25deg] opacity-0 [transform:perspective(600px)_rotateX(var(--fold-angle))] open:opacity-100 open:[transform:perspective(600px)_rotateX(0deg)] open:data-folded:opacity-0 open:data-folded:[transform:perspective(600px)_rotateX(var(--fold-angle))] open:data-folded:transition-none transition-[opacity,transform,display,overlay] transition-discrete duration-[120ms] ease-in open:duration-300 open:ease-out motion-reduce:transition-none {}",
                    class.get(),
                )
            }
        >
            {children()}
        </div>
    }
}
