use leptos::ev::MouseEvent;
use leptos::prelude::*;

use crate::native_popover::{AnchoredPanel, LightDismiss, NativePopover, PanelAlignment};

const GAP_PIXELS: u32 = 4;

#[component]
pub(crate) fn ListboxPanel(
    popover: NativePopover,
    light_dismiss: LightDismiss,
    highlighted: RwSignal<Option<usize>>,
    children: Children,
) -> impl IntoView {
    view! {
        <AnchoredPanel
            popover=popover
            alignment=PanelAlignment::Start
            light_dismiss=light_dismiss
            gap_pixels=GAP_PIXELS
            class="overflow-y-auto p-1 w-max max-h-60 text-sm/6"
            attr:role="listbox"
            attr:data-matches-trigger-width=""
            on:mousedown=|event: MouseEvent| event.prevent_default()
            on:mouseleave=move |_| highlighted.set(None)
        >
            {children()}
        </AnchoredPanel>
    }
}
