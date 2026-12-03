use leptos::html::Div;
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub(super) struct ScrollEdges {
    pub(super) scrolls_sideways: RwSignal<bool>,
    pub(super) scrolled_from_start: RwSignal<bool>,
    pub(super) scrolled_to_end: RwSignal<bool>,
}

impl ScrollEdges {
    pub(super) fn track(scroller: NodeRef<Div>) -> Self {
        let edges = Self {
            scrolls_sideways: RwSignal::new(false),
            scrolled_from_start: RwSignal::new(false),
            scrolled_to_end: RwSignal::new(false),
        };
        #[cfg(feature = "hydrate")]
        browser::watch(scroller, edges);
        #[cfg(not(feature = "hydrate"))]
        let _ = scroller;
        edges
    }

    pub(super) fn attribute(signal: RwSignal<bool>) -> impl Fn() -> Option<&'static str> {
        move || signal.get().then_some("")
    }
}

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use leptos::html::Div;
    use leptos::prelude::*;
    use leptos::web_sys::{Element, ResizeObserver};
    use send_wrapper::SendWrapper;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    use super::ScrollEdges;

    const EDGE_TOLERANCE_PIXELS: f64 = 1.0;

    fn set_if_changed(signal: RwSignal<bool>, value: bool) {
        if signal.get_untracked() != value {
            signal.set(value);
        }
    }

    fn measure(edges: ScrollEdges, scroller: &Element) {
        let scroll_width = f64::from(scroller.scroll_width());
        let client_width = f64::from(scroller.client_width());
        let scroll_offset = f64::from(scroller.scroll_left()).abs();
        set_if_changed(
            edges.scrolls_sideways,
            scroll_width - client_width > EDGE_TOLERANCE_PIXELS,
        );
        set_if_changed(
            edges.scrolled_from_start,
            scroll_offset > EDGE_TOLERANCE_PIXELS,
        );
        set_if_changed(
            edges.scrolled_to_end,
            scroll_offset + client_width >= scroll_width - EDGE_TOLERANCE_PIXELS,
        );
    }

    struct Watching {
        scroller: Element,
        observer: ResizeObserver,
        on_change: Closure<dyn FnMut()>,
    }

    fn start(scroller: &Element, edges: ScrollEdges) -> Option<Watching> {
        let measured = scroller.clone();
        let on_change = Closure::<dyn FnMut()>::new(move || measure(edges, &measured));
        let callback = on_change.as_ref().unchecked_ref();
        scroller
            .add_event_listener_with_callback("scroll", callback)
            .ok()?;
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(scroller);
        if let Some(table) = scroller.first_element_child() {
            observer.observe(&table);
        }
        measure(edges, scroller);
        Some(Watching {
            scroller: scroller.clone(),
            observer,
            on_change,
        })
    }

    pub(super) fn watch(scroller: NodeRef<Div>, edges: ScrollEdges) {
        let watching: Rc<RefCell<Option<Watching>>> = Rc::new(RefCell::new(None));
        let started = Rc::clone(&watching);
        Effect::new(move |_| {
            let Some(element) = scroller.get() else {
                return;
            };
            let Ok(mut slot) = started.try_borrow_mut() else {
                return;
            };
            if slot.is_none() {
                *slot = start(&element.into(), edges);
            }
        });
        let cleanup = SendWrapper::new(watching);
        on_cleanup(move || {
            if let Some(watching) = cleanup.replace(None) {
                watching.observer.disconnect();
                watching
                    .scroller
                    .remove_event_listener_with_callback(
                        "scroll",
                        watching.on_change.as_ref().unchecked_ref(),
                    )
                    .unwrap_or_default();
            }
        });
    }
}
