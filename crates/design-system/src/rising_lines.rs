use leptos::html::Div;
use leptos::prelude::*;

#[component]
pub fn RisingLines(lines: Vec<String>) -> impl IntoView {
    let block: NodeRef<Div> = NodeRef::new();
    let seen = RwSignal::new(false);
    #[cfg(feature = "hydrate")]
    browser::reveal_when_seen(block, seen);
    let rows = lines
        .into_iter()
        .enumerate()
        .map(|(order, line)| {
            view! {
                <span class="block overflow-hidden pb-[0.15em] -mb-[0.15em] perspective-[250px]">
                    <span
                        class="block translate-y-[125%] -rotate-x-20 transition-[translate,transform] duration-1800 ease-sweep delay-[calc(var(--line-order)*60ms)] group-data-seen/rise:translate-y-0 group-data-seen/rise:rotate-x-0 motion-reduce:translate-y-0 motion-reduce:rotate-x-0 motion-reduce:transition-none"
                        style=format!("--line-order: {order}")
                    >
                        {line}
                    </span>
                </span>
            }
        })
        .collect_view();
    view! {
        <div node_ref=block class="group/rise" data-seen=move || seen.get().then_some("")>
            {rows}
        </div>
    }
    .into_any()
}

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use js_sys::Array;
    use leptos::html::Div;
    use leptos::prelude::*;
    use leptos::web_sys::{
        Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    };
    use send_wrapper::SendWrapper;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    const SEEN_ROOT_MARGIN: &str = "0px 0px -10% 0px";

    struct Watching {
        observer: IntersectionObserver,
        _on_change: Closure<dyn FnMut(Array, IntersectionObserver)>,
    }

    fn any_entered(entries: &Array) -> bool {
        entries
            .iter()
            .filter_map(|entry| entry.dyn_into::<IntersectionObserverEntry>().ok())
            .any(|entry| entry.is_intersecting())
    }

    fn start(element: &Element, seen: RwSignal<bool>) -> Option<Watching> {
        let on_change = Closure::<dyn FnMut(Array, IntersectionObserver)>::new(
            move |entries: Array, observer: IntersectionObserver| {
                if any_entered(&entries) {
                    seen.set(true);
                    observer.disconnect();
                }
            },
        );
        let options = IntersectionObserverInit::new();
        options.set_root_margin(SEEN_ROOT_MARGIN);
        let observer =
            IntersectionObserver::new_with_options(on_change.as_ref().unchecked_ref(), &options)
                .ok()?;
        observer.observe(element);
        Some(Watching {
            observer,
            _on_change: on_change,
        })
    }

    pub(super) fn reveal_when_seen(block: NodeRef<Div>, seen: RwSignal<bool>) {
        let watching: Rc<RefCell<Option<Watching>>> = Rc::new(RefCell::new(None));
        let started = Rc::clone(&watching);
        Effect::new(move |_| {
            let Some(element) = block.get() else {
                return;
            };
            let Ok(mut slot) = started.try_borrow_mut() else {
                return;
            };
            if slot.is_none() {
                *slot = start(&element.into(), seen);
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
