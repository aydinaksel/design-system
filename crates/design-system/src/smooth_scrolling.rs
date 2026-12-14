use leptos::html::Span;
use leptos::prelude::*;

#[component]
pub fn SmoothScrolling() -> impl IntoView {
    let marker: NodeRef<Span> = NodeRef::new();
    #[cfg(feature = "hydrate")]
    browser::glide_wheel_scrolling(marker);
    view! { <span node_ref=marker hidden></span> }
}

#[cfg(any(feature = "hydrate", test))]
mod glide {
    const SMOOTHING_MILLISECONDS: f64 = 1000.0 / 6.0;
    const LINE_PIXELS: f64 = 100.0 / 6.0;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum WheelUnit {
        Pixel,
        Line,
        Page,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub(super) struct UnknownWheelUnit(pub(super) u32);

    impl TryFrom<u32> for WheelUnit {
        type Error = UnknownWheelUnit;

        fn try_from(delta_mode: u32) -> Result<Self, Self::Error> {
            match delta_mode {
                0 => Ok(Self::Pixel),
                1 => Ok(Self::Line),
                2 => Ok(Self::Page),
                other => Err(UnknownWheelUnit(other)),
            }
        }
    }

    pub(super) fn wheel_pixels(delta: f64, unit: WheelUnit, page_pixels: f64) -> f64 {
        match unit {
            WheelUnit::Pixel => delta,
            WheelUnit::Line => delta * LINE_PIXELS,
            WheelUnit::Page => delta * page_pixels,
        }
    }

    /// Exponential smoothing scaled by the frame's duration, so the glide
    /// takes the same time at 60 Hz and 120 Hz:
    /// <https://www.rorydriscoll.com/2016/03/07/frame-rate-independent-damping-using-lerp/>
    pub(super) fn step_toward(
        current_pixels: f64,
        target_pixels: f64,
        elapsed_milliseconds: f64,
    ) -> f64 {
        let blend = 1.0 - (-elapsed_milliseconds / SMOOTHING_MILLISECONDS).exp();
        current_pixels + (target_pixels - current_pixels) * blend
    }

    pub(super) fn within_scroll_range(pixels: f64, maximum_pixels: f64) -> f64 {
        pixels.clamp(0.0, maximum_pixels.max(0.0))
    }
}

#[cfg(feature = "hydrate")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use leptos::html::Span;
    use leptos::prelude::*;
    use leptos::web_sys::{Element, ScrollBehavior, ScrollToOptions, WheelEvent};
    use leptos_use_event_listener::{use_event_listener_with_options, UseEventListenerOptions};
    use leptos_use_window::use_window;
    use wasm_bindgen::JsCast;

    use super::glide::{step_toward, wheel_pixels, within_scroll_range, WheelUnit};
    use crate::layout_motion::prefers_reduced_motion;

    const OVERLAY_SELECTOR: &str = "dialog[open], :popover-open";
    const SCROLLING_OVERFLOWS: [&str; 2] = ["auto", "scroll"];
    const FIRST_FRAME_MILLISECONDS: f64 = 16.0;
    const OUTSIDE_SCROLL_TOLERANCE_PIXELS: f64 = 2.0;
    const SETTLED_PIXELS: f64 = 0.5;

    struct Glide {
        scroller: Element,
        current_pixels: f64,
        target_pixels: f64,
        last_frame_milliseconds: Option<f64>,
        moving: bool,
    }

    type SharedGlide = Rc<RefCell<Option<Glide>>>;

    fn scrolls_vertically(element: &Element) -> bool {
        window()
            .get_computed_style(element)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("overflow-y").ok())
            .is_some_and(|overflow| SCROLLING_OVERFLOWS.contains(&overflow.as_str()))
    }

    fn nearest_scroller(start: &Element) -> Option<Element> {
        let mut candidate = start.parent_element();
        while let Some(element) = candidate {
            if scrolls_vertically(&element) {
                return Some(element);
            }
            candidate = element.parent_element();
        }
        document().scrolling_element()
    }

    fn can_scroll_further(element: &Element, downward: bool) -> bool {
        let top = element.scroll_top();
        let room = element
            .scroll_height()
            .saturating_sub(element.client_height());
        if downward {
            top < room
        } else {
            top > 0
        }
    }

    fn inner_scroller_takes(target: &Element, scroller: &Element, downward: bool) -> bool {
        let mut candidate = Some(target.clone());
        while let Some(element) = candidate {
            if element == *scroller {
                return false;
            }
            if scrolls_vertically(&element) && can_scroll_further(&element, downward) {
                return true;
            }
            candidate = element.parent_element();
        }
        false
    }

    fn maximum_scroll_pixels(scroller: &Element) -> f64 {
        f64::from(
            scroller
                .scroll_height()
                .saturating_sub(scroller.client_height()),
        )
    }

    impl Glide {
        fn new(scroller: Element) -> Self {
            Self {
                scroller,
                current_pixels: 0.0,
                target_pixels: 0.0,
                last_frame_milliseconds: None,
                moving: false,
            }
        }

        fn claims(&self, event: &WheelEvent) -> bool {
            let Some(target) = event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
            else {
                return false;
            };
            let in_overlay = target.closest(OVERLAY_SELECTOR).ok().flatten().is_some();
            self.scroller.contains(Some(&target))
                && !in_overlay
                && !inner_scroller_takes(&target, &self.scroller, event.delta_y() > 0.0)
        }

        fn push(&mut self, delta_pixels: f64) -> bool {
            let starting = !self.moving;
            if starting {
                self.current_pixels = f64::from(self.scroller.scroll_top());
                self.target_pixels = self.current_pixels;
                self.last_frame_milliseconds = None;
                self.moving = true;
            }
            self.target_pixels = within_scroll_range(
                self.target_pixels + delta_pixels,
                maximum_scroll_pixels(&self.scroller),
            );
            starting
        }

        fn advance(&mut self, now_milliseconds: f64) -> bool {
            let actual_pixels = f64::from(self.scroller.scroll_top());
            if (actual_pixels - self.current_pixels).abs() > OUTSIDE_SCROLL_TOLERANCE_PIXELS {
                self.moving = false;
                return false;
            }
            let elapsed_milliseconds = self
                .last_frame_milliseconds
                .map_or(FIRST_FRAME_MILLISECONDS, |last| now_milliseconds - last);
            self.last_frame_milliseconds = Some(now_milliseconds);
            self.current_pixels = step_toward(
                self.current_pixels,
                self.target_pixels,
                elapsed_milliseconds,
            );
            if (self.target_pixels - self.current_pixels).abs() < SETTLED_PIXELS {
                self.current_pixels = self.target_pixels;
                self.moving = false;
            }
            let position = ScrollToOptions::new();
            position.set_top(self.current_pixels);
            position.set_behavior(ScrollBehavior::Instant);
            self.scroller.scroll_to_with_scroll_to_options(&position);
            self.moving
        }
    }

    fn next_frame(glide: SharedGlide) {
        request_animation_frame(move || {
            let keeps_moving = glide
                .try_borrow_mut()
                .ok()
                .and_then(|mut slot| {
                    slot.as_mut()
                        .map(|state| state.advance(js_sys::Date::now()))
                })
                .unwrap_or(false);
            if keeps_moving {
                next_frame(glide);
            }
        });
    }

    fn take_wheel(event: &WheelEvent, glide: &SharedGlide) {
        if event.ctrl_key() || event.default_prevented() {
            return;
        }
        if event.delta_x().abs() > event.delta_y().abs() {
            return;
        }
        let Ok(unit) = WheelUnit::try_from(event.delta_mode()) else {
            return;
        };
        let Ok(mut slot) = glide.try_borrow_mut() else {
            return;
        };
        let Some(state) = slot.as_mut() else {
            return;
        };
        if !state.claims(event) {
            return;
        }
        event.prevent_default();
        let page_pixels = f64::from(state.scroller.client_height());
        let starting = state.push(wheel_pixels(event.delta_y(), unit, page_pixels));
        drop(slot);
        if starting {
            next_frame(Rc::clone(glide));
        }
    }

    pub(super) fn glide_wheel_scrolling(marker: NodeRef<Span>) {
        if prefers_reduced_motion() {
            return;
        }
        let glide: SharedGlide = Rc::new(RefCell::new(None));
        let found = Rc::clone(&glide);
        Effect::new(move |_| {
            let Some(element) = marker.get() else {
                return;
            };
            let Ok(mut slot) = found.try_borrow_mut() else {
                return;
            };
            if slot.is_none() {
                *slot = nearest_scroller(&element).map(Glide::new);
            }
        });
        drop(use_event_listener_with_options(
            use_window(),
            leptos::ev::wheel,
            move |event| take_wheel(&event, &glide),
            UseEventListenerOptions::default().passive(false),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::glide::*;

    #[test]
    fn reads_the_three_wheel_units() {
        assert_eq!(WheelUnit::try_from(0), Ok(WheelUnit::Pixel));
        assert_eq!(WheelUnit::try_from(1), Ok(WheelUnit::Line));
        assert_eq!(WheelUnit::try_from(2), Ok(WheelUnit::Page));
    }

    #[test]
    fn refuses_an_unknown_wheel_unit() {
        assert_eq!(WheelUnit::try_from(3), Err(UnknownWheelUnit(3)));
    }

    #[test]
    fn turns_lines_and_pages_into_pixels() {
        assert!((wheel_pixels(3.0, WheelUnit::Line, 800.0) - 50.0).abs() < 1e-9);
        assert!((wheel_pixels(-1.0, WheelUnit::Page, 800.0) + 800.0).abs() < f64::EPSILON);
        assert!((wheel_pixels(120.0, WheelUnit::Pixel, 800.0) - 120.0).abs() < f64::EPSILON);
    }

    #[test]
    fn moves_part_of_the_way_each_frame_without_overshooting() {
        let after_one_frame = step_toward(0.0, 100.0, 16.0);

        assert!(after_one_frame > 0.0 && after_one_frame < 100.0);
    }

    #[test]
    fn covers_the_same_distance_whatever_the_frame_rate() {
        let at_sixty_hertz = step_toward(step_toward(0.0, 100.0, 16.0), 100.0, 16.0);
        let at_thirty_hertz = step_toward(0.0, 100.0, 32.0);

        assert!((at_sixty_hertz - at_thirty_hertz).abs() < 1e-9);
    }

    #[test]
    fn keeps_the_target_inside_the_scroll_range() {
        assert!((within_scroll_range(-40.0, 500.0)).abs() < f64::EPSILON);
        assert!((within_scroll_range(620.0, 500.0) - 500.0).abs() < f64::EPSILON);
        assert!((within_scroll_range(620.0, -10.0)).abs() < f64::EPSILON);
    }
}
