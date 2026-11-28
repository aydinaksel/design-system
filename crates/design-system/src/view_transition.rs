use leptos::html::ElementType;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[cfg_attr(
    not(feature = "hydrate"),
    expect(
        unused_variables,
        reason = "the server renders the end state, so only the browser animates the change"
    )
)]
pub(crate) fn with_view_transition<Scope>(scope: NodeRef<Scope>, change: impl FnOnce() + 'static)
where
    Scope: ElementType + 'static,
    Scope::Output: JsCast + Clone + 'static,
{
    #[cfg(feature = "hydrate")]
    browser::start(scope, change);
    #[cfg(not(feature = "hydrate"))]
    change();
}

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::Cell;
    use std::rc::Rc;

    use leptos::html::ElementType;
    use leptos::prelude::*;
    use leptos::web_sys::{Element, HtmlElement};
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};

    use crate::layout_motion::prefers_reduced_motion;

    const START_PROPERTY: &str = "startViewTransition";
    const FINISHED_PROPERTY: &str = "finished";
    const NAME_PROPERTY: &str = "view-transition-name";
    const MATCH_ELEMENT: &str = "match-element";
    const CLIP_SELECTOR: &str = "[data-view-transition-clip]";
    const STICKY_HEADER_SELECTOR: &str = "thead";

    fn start_function() -> Option<js_sys::Function> {
        js_sys::Reflect::get(&document(), &JsValue::from_str(START_PROPERTY))
            .ok()?
            .dyn_into::<js_sys::Function>()
            .ok()
    }

    fn children_of(scope: &Element) -> Vec<HtmlElement> {
        let children = scope.children();
        (0..children.length())
            .filter_map(|index| children.item(index))
            .filter_map(|child| child.dyn_into::<HtmlElement>().ok())
            .collect()
    }

    fn overflows_sideways(clip: &Element) -> bool {
        clip.scroll_width() > clip.client_width()
    }

    fn visible_top_pixels(scope: &Element, clip: &Element) -> f64 {
        let clip_top = clip.get_bounding_client_rect().top();
        scope
            .parent_element()
            .and_then(|table| table.query_selector(STICKY_HEADER_SELECTOR).ok().flatten())
            .map_or(clip_top, |header| {
                header.get_bounding_client_rect().bottom()
            })
    }

    fn fully_visible_children(scope: &Element) -> Vec<HtmlElement> {
        let Some(clip) = scope.closest(CLIP_SELECTOR).ok().flatten() else {
            return Vec::new();
        };
        if overflows_sideways(&clip) {
            return Vec::new();
        }
        let top_pixels = visible_top_pixels(scope, &clip);
        let bottom_pixels = clip.get_bounding_client_rect().bottom();
        children_of(scope)
            .into_iter()
            .filter(|child| {
                let rectangle = child.get_bounding_client_rect();
                rectangle.top() >= top_pixels && rectangle.bottom() <= bottom_pixels
            })
            .collect()
    }

    fn clear_names(scope: &Element) {
        for child in children_of(scope) {
            child
                .style()
                .remove_property(NAME_PROPERTY)
                .unwrap_or_default();
        }
    }

    fn name_visible_children(scope: &Element) {
        clear_names(scope);
        for child in fully_visible_children(scope) {
            child
                .style()
                .set_property(NAME_PROPERTY, MATCH_ELEMENT)
                .unwrap_or_default();
        }
    }

    fn after_the_next_render(scope: &Element) -> js_sys::Promise {
        js_sys::Promise::new(&mut |resolve: js_sys::Function, _reject| {
            let scope = scope.clone();
            let rename = Closure::once_into_js(move || {
                name_visible_children(&scope);
                resolve.call0(&JsValue::NULL).unwrap_or_default();
            });
            window()
                .set_timeout_with_callback(rename.unchecked_ref())
                .unwrap_or_default();
        })
    }

    pub(super) fn start<Scope>(scope: NodeRef<Scope>, change: impl FnOnce() + 'static)
    where
        Scope: ElementType + 'static,
        Scope::Output: JsCast + Clone + 'static,
    {
        let scope: Option<Element> = scope.get_untracked().map(JsCast::unchecked_into);
        let (Some(start), Some(scope), false) = (start_function(), scope, prefers_reduced_motion())
        else {
            change();
            return;
        };
        name_visible_children(&scope);
        let pending_change = Rc::new(Cell::new(Some(change)));
        let change_in_callback = Rc::clone(&pending_change);
        let scope_in_callback = scope.clone();
        let update = Closure::once_into_js(move || {
            if let Some(change) = change_in_callback.take() {
                change();
            }
            after_the_next_render(&scope_in_callback)
        });
        let Ok(transition) = start.call1(&document(), &update) else {
            clear_names(&scope);
            if let Some(change) = pending_change.take() {
                change();
            }
            return;
        };
        let finished = js_sys::Reflect::get(&transition, &JsValue::from_str(FINISHED_PROPERTY))
            .ok()
            .and_then(|finished| finished.dyn_into::<js_sys::Promise>().ok());
        if let Some(finished) = finished {
            wasm_bindgen_futures::spawn_local(async move {
                drop(wasm_bindgen_futures::JsFuture::from(finished).await);
                clear_names(&scope);
            });
        }
    }
}
