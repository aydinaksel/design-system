use leptos::html::ElementType;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[cfg(any(feature = "hydrate", test))]
mod matching {
    pub(crate) struct MatchSpan {
        pub(crate) start_utf16: u32,
        pub(crate) end_utf16: u32,
    }

    struct LoweredCharacter {
        lowered_end_byte: usize,
        start_utf16: u32,
        end_utf16: u32,
    }

    fn lowered_with_positions(text: &str) -> (String, Vec<LoweredCharacter>) {
        let mut lowered = String::with_capacity(text.len());
        let mut positions = Vec::with_capacity(text.len());
        let mut offset_utf16: u32 = 0;
        for character in text.chars() {
            lowered.extend(character.to_lowercase());
            let width_utf16 = u32::try_from(character.len_utf16()).unwrap_or(1);
            let end_utf16 = offset_utf16.saturating_add(width_utf16);
            positions.push(LoweredCharacter {
                lowered_end_byte: lowered.len(),
                start_utf16: offset_utf16,
                end_utf16,
            });
            offset_utf16 = end_utf16;
        }
        (lowered, positions)
    }

    fn character_containing(
        positions: &[LoweredCharacter],
        lowered_byte: usize,
    ) -> Option<&LoweredCharacter> {
        positions
            .iter()
            .find(|position| position.lowered_end_byte > lowered_byte)
    }

    #[must_use]
    pub(crate) fn match_spans(text: &str, lowered_term: &str) -> Vec<MatchSpan> {
        if lowered_term.is_empty() {
            return Vec::new();
        }
        let (lowered, positions) = lowered_with_positions(text);
        let mut spans = Vec::new();
        let mut search_from = 0;
        while let Some(found) = lowered
            .get(search_from..)
            .and_then(|rest| rest.find(lowered_term))
        {
            let start_byte = search_from.saturating_add(found);
            let end_byte = start_byte.saturating_add(lowered_term.len());
            let first = character_containing(&positions, start_byte);
            let last = character_containing(&positions, end_byte.saturating_sub(1));
            if let Some((first, last)) = first.zip(last) {
                spans.push(MatchSpan {
                    start_utf16: first.start_utf16,
                    end_utf16: last.end_utf16,
                });
            }
            search_from = end_byte;
        }
        spans
    }
}

#[cfg_attr(
    not(feature = "hydrate"),
    expect(
        unused_variables,
        reason = "the server sends no highlights, only the browser marks matches"
    )
)]
pub(crate) fn highlight_search_matches<Container>(
    container: NodeRef<Container>,
    search: Signal<String>,
) where
    Container: ElementType + 'static,
    Container::Output: JsCast + Clone + 'static,
{
    #[cfg(feature = "hydrate")]
    browser::highlight_while_mounted(container, search);
}

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use leptos::html::ElementType;
    use leptos::prelude::*;
    use leptos::web_sys::{MutationObserver, MutationObserverInit, Node, Range};
    use send_wrapper::SendWrapper;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;

    use super::matching::match_spans;

    const HIGHLIGHT_NAME: &str = "search-match";
    const SHOW_TEXT: u32 = 0x4;

    #[wasm_bindgen]
    extern "C" {
        type Highlight;

        #[wasm_bindgen(constructor, catch)]
        fn new() -> Result<Highlight, JsValue>;

        #[wasm_bindgen(method)]
        fn add(this: &Highlight, range: &Range);

        #[wasm_bindgen(method)]
        fn delete(this: &Highlight, range: &Range) -> bool;

        type HighlightRegistry;

        #[wasm_bindgen(method)]
        fn get(this: &HighlightRegistry, name: &str) -> JsValue;

        #[wasm_bindgen(method)]
        fn set(this: &HighlightRegistry, name: &str, highlight: &Highlight);
    }

    fn highlight_registry() -> Option<HighlightRegistry> {
        let css = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("CSS")).ok()?;
        js_sys::Reflect::get(&css, &JsValue::from_str("highlights"))
            .ok()
            .filter(JsValue::is_object)
            .map(JsCast::unchecked_into)
    }

    fn shared_highlight() -> Option<Highlight> {
        let registry = highlight_registry()?;
        let existing = registry.get(HIGHLIGHT_NAME);
        if existing.is_object() {
            return Some(existing.unchecked_into());
        }
        let highlight = Highlight::new().ok()?;
        registry.set(HIGHLIGHT_NAME, &highlight);
        Some(highlight)
    }

    fn range_over(text_node: &Node, start_utf16: u32, end_utf16: u32) -> Option<Range> {
        let range = document().create_range().ok()?;
        range.set_start(text_node, start_utf16).ok()?;
        range.set_end(text_node, end_utf16).ok()?;
        Some(range)
    }

    fn matching_ranges(root: &Node, lowered_term: &str) -> Vec<Range> {
        let Ok(walker) = document().create_tree_walker_with_what_to_show(root, SHOW_TEXT) else {
            return Vec::new();
        };
        let mut ranges = Vec::new();
        while let Ok(Some(text_node)) = walker.next_node() {
            let text = text_node.node_value().unwrap_or_default();
            ranges.extend(
                match_spans(&text, lowered_term)
                    .into_iter()
                    .filter_map(|span| range_over(&text_node, span.start_utf16, span.end_utf16)),
            );
        }
        ranges
    }

    struct Highlighting {
        highlight: Highlight,
        ranges: Vec<Range>,
        observer: Option<(MutationObserver, Closure<dyn FnMut()>)>,
    }

    impl Highlighting {
        fn clear(&mut self) {
            for range in self.ranges.drain(..) {
                self.highlight.delete(&range);
            }
        }

        fn mark(&mut self, root: &Node, lowered_term: &str) {
            self.clear();
            self.ranges = matching_ranges(root, lowered_term);
            for range in &self.ranges {
                self.highlight.add(range);
            }
        }

        fn stop(&mut self) {
            self.clear();
            if let Some((observer, _)) = self.observer.take() {
                observer.disconnect();
            }
        }
    }

    fn lowered(search: Signal<String>, tracked: bool) -> String {
        let term = if tracked {
            search.try_get()
        } else {
            search.try_get_untracked()
        };
        term.unwrap_or_default().to_lowercase()
    }

    fn watch_changes(
        highlighting: &Rc<RefCell<Highlighting>>,
        root: &Node,
        search: Signal<String>,
    ) {
        let watched = Rc::clone(highlighting);
        let watched_root = root.clone();
        let on_change = Closure::<dyn FnMut()>::new(move || {
            if let Ok(mut highlighting) = watched.try_borrow_mut() {
                highlighting.mark(&watched_root, &lowered(search, false));
            }
        });
        let Ok(observer) = MutationObserver::new(on_change.as_ref().unchecked_ref()) else {
            return;
        };
        let options = MutationObserverInit::new();
        options.set_child_list(true);
        options.set_character_data(true);
        options.set_subtree(true);
        if observer.observe_with_options(root, &options).is_ok() {
            if let Ok(mut highlighting) = highlighting.try_borrow_mut() {
                highlighting.observer = Some((observer, on_change));
            }
        }
    }

    pub(super) fn highlight_while_mounted<Container>(
        container: NodeRef<Container>,
        search: Signal<String>,
    ) where
        Container: ElementType + 'static,
        Container::Output: JsCast + Clone + 'static,
    {
        let Some(highlight) = shared_highlight() else {
            return;
        };
        let highlighting = Rc::new(RefCell::new(Highlighting {
            highlight,
            ranges: Vec::new(),
            observer: None,
        }));
        let effect_highlighting = Rc::clone(&highlighting);
        Effect::new(move |_| {
            let lowered_term = lowered(search, true);
            let Some(root) = container.get() else {
                return;
            };
            let root: Node = root.unchecked_into();
            let needs_observer = effect_highlighting
                .try_borrow()
                .is_ok_and(|highlighting| highlighting.observer.is_none());
            if needs_observer {
                watch_changes(&effect_highlighting, &root, search);
            }
            if let Ok(mut highlighting) = effect_highlighting.try_borrow_mut() {
                highlighting.mark(&root, &lowered_term);
            }
        });
        let cleanup_highlighting = SendWrapper::new(highlighting);
        on_cleanup(move || {
            if let Ok(mut highlighting) = cleanup_highlighting.try_borrow_mut() {
                highlighting.stop();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::matching::match_spans;

    fn spans(text: &str, term: &str) -> Vec<(u32, u32)> {
        match_spans(text, term)
            .into_iter()
            .map(|span| (span.start_utf16, span.end_utf16))
            .collect()
    }

    #[test]
    fn finds_every_match_without_regard_to_case() {
        assert_eq!(
            spans("Marble MARBLE marble", "marble"),
            [(0, 6), (7, 13), (14, 20)]
        );
    }

    #[test]
    fn an_empty_term_matches_nothing() {
        assert_eq!(spans("Marble", ""), Vec::<(u32, u32)>::new());
    }

    #[test]
    fn counts_offsets_in_utf16_units() {
        assert_eq!(spans("😀 Café", "café"), [(3, 7)]);
    }

    #[test]
    fn maps_characters_whose_lowercase_is_longer_back_to_one_character() {
        assert_eq!(spans("İstanbul", "stan"), [(1, 5)]);
        assert_eq!(spans("İstanbul", "i"), [(0, 1)]);
    }
}
