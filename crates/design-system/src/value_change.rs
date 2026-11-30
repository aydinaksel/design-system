use leptos::html::Div;
use leptos::prelude::*;

#[cfg(feature = "hydrate")]
pub(crate) fn mark_text_changes(container: NodeRef<Div>, quiet: Signal<bool>) {
    browser::watch(container, quiet);
}

#[cfg(not(feature = "hydrate"))]
pub(crate) fn mark_text_changes(container: NodeRef<Div>, quiet: Signal<bool>) {
    let _ = (container, quiet);
}

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use leptos::html::Div;
    use leptos::prelude::*;
    use leptos::web_sys::{Element, MutationObserver, MutationObserverInit};
    use send_wrapper::SendWrapper;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    const CHANGED_ATTRIBUTE: &str = "data-value-changed";

    fn replay_change(element: &Element) {
        if element.remove_attribute(CHANGED_ATTRIBUTE).is_err() {
            return;
        }
        drop(element.get_bounding_client_rect());
        drop(element.set_attribute(CHANGED_ATTRIBUTE, ""));
    }

    struct Watching {
        observer: MutationObserver,
        _on_change: Closure<dyn FnMut()>,
    }

    fn start(element: &Element, quiet: Signal<bool>) -> Option<Watching> {
        let shown_text = Rc::new(RefCell::new(element.text_content().unwrap_or_default()));
        let watched = element.clone();
        let on_change = Closure::<dyn FnMut()>::new(move || {
            let text = watched.text_content().unwrap_or_default();
            let Ok(mut shown) = shown_text.try_borrow_mut() else {
                return;
            };
            if *shown == text {
                return;
            }
            *shown = text;
            if !quiet.try_get_untracked().unwrap_or(true) {
                replay_change(&watched);
            }
        });
        let observer = MutationObserver::new(on_change.as_ref().unchecked_ref()).ok()?;
        let options = MutationObserverInit::new();
        options.set_child_list(true);
        options.set_character_data(true);
        options.set_subtree(true);
        observer.observe_with_options(element, &options).ok()?;
        Some(Watching {
            observer,
            _on_change: on_change,
        })
    }

    pub(super) fn watch(container: NodeRef<Div>, quiet: Signal<bool>) {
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
                *slot = start(&element, quiet);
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
