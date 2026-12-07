use leptos::prelude::*;
use leptos::web_sys::HtmlElement;

const SLIDE_TRANSITION: &str = "transform 250ms cubic-bezier(0.4, 0, 0.2, 1)";
const REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";

pub(crate) fn prefers_reduced_motion() -> bool {
    window()
        .match_media(REDUCED_MOTION_QUERY)
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
}

fn set_style(element: &HtmlElement, property: &str, value: &str) {
    element
        .style()
        .set_property(property, value)
        .unwrap_or_default();
}

fn commit_styles_before_transition(element: &HtmlElement) {
    element.offset_width();
}

#[derive(Clone, Copy)]
pub struct HorizontalExtent {
    left_pixels: f64,
    width_pixels: f64,
}

#[must_use]
pub fn horizontal_extent(element: &HtmlElement) -> HorizontalExtent {
    let rectangle = element.get_bounding_client_rect();
    HorizontalExtent {
        left_pixels: rectangle.left(),
        width_pixels: rectangle.width(),
    }
}

/// FLIP: <https://aerotwist.com/blog/flip-your-animations/>
pub fn slide_from(first: HorizontalExtent, next: &HtmlElement) {
    if prefers_reduced_motion() {
        return;
    }
    let last = horizontal_extent(next);
    if last.width_pixels <= 0.0 {
        return;
    }
    let offset_pixels = first.left_pixels - last.left_pixels;
    let width_ratio = first.width_pixels / last.width_pixels;
    set_style(next, "transition", "none");
    set_style(next, "transform-origin", "left");
    set_style(
        next,
        "transform",
        &format!("translateX({offset_pixels}px) scaleX({width_ratio})"),
    );
    commit_styles_before_transition(next);
    set_style(next, "transition", SLIDE_TRANSITION);
    set_style(next, "transform", "none");
}

pub fn slide_between(previous: &HtmlElement, next: &HtmlElement) {
    slide_from(horizontal_extent(previous), next);
}

pub fn animate_height_changes(container: NodeRef<leptos::html::Div>) {
    #[cfg(feature = "hydrate")]
    height_watch::watch(container);
    #[cfg(not(feature = "hydrate"))]
    let _ = container;
}

#[expect(
    clippy::must_use_candidate,
    reason = "the component macro drops attributes on the function it emits"
)]
#[component]
pub fn SlidingHeight(children: Children) -> impl IntoView {
    let frame: NodeRef<leptos::html::Div> = NodeRef::new();
    animate_height_changes(frame);
    view! { <div node_ref=frame>{children()}</div> }
}

/// FLIP for height: <https://aerotwist.com/blog/flip-your-animations/>. A
/// `ResizeObserver` reports the new height after layout and before paint,
/// so pinning the old height there shows no frame at the new size first.
#[cfg(feature = "hydrate")]
mod height_watch {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use js_sys::Array;
    use leptos::html::Div;
    use leptos::prelude::*;
    use leptos::web_sys::{HtmlElement, ResizeObserver, ResizeObserverEntry, ResizeObserverSize};
    use send_wrapper::SendWrapper;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    use super::{commit_styles_before_transition, prefers_reduced_motion, set_style};

    const HEIGHT_TRANSITION: &str = "height 300ms cubic-bezier(0.2, 0, 0, 1)";
    const HEIGHT_TRANSITION_MILLISECONDS: u64 = 320;
    const UNCHANGED_PIXELS: f64 = 0.5;

    #[derive(Clone, Copy)]
    struct Size {
        width_pixels: f64,
        height_pixels: f64,
    }

    impl Size {
        fn reported_in(entries: &Array) -> Option<Self> {
            let entry: ResizeObserverEntry = entries.get(0).dyn_into().ok()?;
            let border_box: ResizeObserverSize = entry.border_box_size().get(0).dyn_into().ok()?;
            Some(Self {
                width_pixels: border_box.inline_size(),
                height_pixels: border_box.block_size(),
            })
        }

        fn only_height_changed_from(self, previous: Self) -> bool {
            (self.width_pixels - previous.width_pixels).abs() < UNCHANGED_PIXELS
                && (self.height_pixels - previous.height_pixels).abs() >= UNCHANGED_PIXELS
        }

        fn is_empty(self) -> bool {
            self.height_pixels < UNCHANGED_PIXELS
        }

        fn slides_from(self, previous: Self) -> bool {
            !self.is_empty() && !previous.is_empty() && self.only_height_changed_from(previous)
        }
    }

    struct Watching {
        observer: ResizeObserver,
        _on_resize: Closure<dyn FnMut(Array)>,
    }

    fn release(element: &HtmlElement) {
        for property in ["height", "overflow", "transition"] {
            element
                .style()
                .remove_property(property)
                .unwrap_or_default();
        }
    }

    fn animate_from(element: &HtmlElement, from: Size, to: Size, animating: &Rc<Cell<bool>>) {
        animating.set(true);
        set_style(element, "transition", "none");
        set_style(element, "overflow", "hidden");
        set_style(element, "height", &format!("{}px", from.height_pixels));
        commit_styles_before_transition(element);
        set_style(element, "transition", HEIGHT_TRANSITION);
        set_style(element, "height", &format!("{}px", to.height_pixels));
        let finished = SendWrapper::new((element.clone(), Rc::clone(animating)));
        set_timeout(
            move || {
                let (element, animating) = &*finished;
                release(element);
                animating.set(false);
            },
            std::time::Duration::from_millis(HEIGHT_TRANSITION_MILLISECONDS),
        );
    }

    fn start(element: &HtmlElement) -> Option<Watching> {
        let last_size: Rc<Cell<Option<Size>>> = Rc::new(Cell::new(None));
        let animating = Rc::new(Cell::new(false));
        let watched = element.clone();
        let on_resize = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
            if animating.get() {
                return;
            }
            let Some(size) = Size::reported_in(&entries) else {
                return;
            };
            let Some(previous) = last_size.replace(Some(size)) else {
                return;
            };
            if size.slides_from(previous) && !prefers_reduced_motion() {
                animate_from(&watched, previous, size, &animating);
            }
        });
        let observer = ResizeObserver::new(on_resize.as_ref().unchecked_ref()).ok()?;
        observer.observe(element);
        Some(Watching {
            observer,
            _on_resize: on_resize,
        })
    }

    pub(super) fn watch(container: NodeRef<Div>) {
        let watching: Rc<RefCell<Option<Watching>>> = Rc::new(RefCell::new(None));
        let started = Rc::clone(&watching);
        Effect::new(move |_| {
            let Some(element) = container.get() else {
                return;
            };
            let Ok(mut slot) = started.try_borrow_mut() else {
                return;
            };
            if slot.is_none() {
                *slot = start(&element.into());
            }
        });
        let cleanup = SendWrapper::new(watching);
        on_cleanup(move || {
            if let Some(watching) = cleanup.replace(None) {
                watching.observer.disconnect();
            }
        });
    }
}
