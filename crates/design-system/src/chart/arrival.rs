use leptos::html::Figure;
use leptos::prelude::*;

const DRAWN_MILLISECONDS: u64 = 1600;
const STAGGERED_SPAN_FRACTION: f64 = 0.4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartArrival {
    #[default]
    Instant,
    Drawn,
}

impl ChartArrival {
    const fn attribute(self) -> Option<&'static str> {
        match self {
            Self::Instant => None,
            Self::Drawn => Some("drawn"),
        }
    }

    const fn duration_milliseconds(self) -> u64 {
        match self {
            Self::Instant => 0,
            Self::Drawn => DRAWN_MILLISECONDS,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Arrival {
    chosen: ChartArrival,
    pub figure: NodeRef<Figure>,
    progress: Signal<ArrivalState>,
}

impl Arrival {
    pub(crate) fn new(arrival: ChartArrival) -> Self {
        let figure = NodeRef::new();
        Self {
            chosen: arrival,
            figure,
            progress: arrival_state(arrival, figure),
        }
    }

    pub(crate) const fn kind(self) -> Option<&'static str> {
        self.chosen.attribute()
    }

    pub(crate) fn state(self) -> impl Fn() -> &'static str + Send + Sync + Copy + 'static {
        let progress = self.progress;
        move || progress.get().attribute()
    }

    pub(crate) fn style(self) -> String {
        format!(
            "--arrival-duration: {}ms",
            self.chosen.duration_milliseconds()
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArrivalState {
    Waiting,
    #[cfg_attr(
        not(feature = "hydrate"),
        expect(dead_code, reason = "only the browser plays an arrival")
    )]
    Playing,
    Arrived,
}

impl ArrivalState {
    pub(crate) const fn attribute(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Playing => "playing",
            Self::Arrived => "arrived",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TimelineSpan {
    pub start_fraction: f64,
    pub span_fraction: f64,
}

impl TimelineSpan {
    pub(crate) fn between(first_percent: f64, last_percent: f64) -> Self {
        Self {
            start_fraction: (first_percent / 100.0).clamp(0.0, 1.0),
            span_fraction: ((last_percent - first_percent) / 100.0).clamp(0.0, 1.0),
        }
    }

    pub(crate) fn staggered(position: usize, count: usize) -> Self {
        let as_fraction = |value: usize| f64::from(u32::try_from(value).unwrap_or(u32::MAX));
        let order = if count > 1 {
            as_fraction(position) / as_fraction(count.saturating_sub(1))
        } else {
            0.0
        };
        Self {
            start_fraction: order.clamp(0.0, 1.0) * (1.0 - STAGGERED_SPAN_FRACTION),
            span_fraction: STAGGERED_SPAN_FRACTION,
        }
    }

    pub(crate) fn within(self, position: usize, count: usize) -> Self {
        let as_fraction = |value: usize| f64::from(u32::try_from(value).unwrap_or(u32::MAX));
        let share = self.span_fraction / as_fraction(count.max(1));
        Self {
            start_fraction: self.start_fraction + share * as_fraction(position),
            span_fraction: share,
        }
    }

    pub(crate) fn style(self) -> String {
        format!(
            "--arrival-start: {:.4}; --arrival-span: {:.4}",
            self.start_fraction, self.span_fraction
        )
    }
}

fn arrival_state(arrival: ChartArrival, figure: NodeRef<Figure>) -> Signal<ArrivalState> {
    let state = RwSignal::new(if arrival == ChartArrival::Instant {
        ArrivalState::Arrived
    } else {
        ArrivalState::Waiting
    });
    #[cfg(feature = "hydrate")]
    if arrival != ChartArrival::Instant {
        on_screen::play_when_seen(arrival, figure, state);
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = figure;
    state.into()
}

#[cfg(feature = "hydrate")]
mod on_screen {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;

    use js_sys::Array;
    use leptos::html::Figure;
    use leptos::prelude::*;
    use leptos::web_sys::{
        Element, HtmlElement, IntersectionObserver, IntersectionObserverEntry,
        IntersectionObserverInit, SvgElement, SvgGeometryElement,
    };
    use send_wrapper::SendWrapper;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    use super::{ArrivalState, ChartArrival};
    use crate::layout_motion::prefers_reduced_motion;

    const VISIBLE_FRACTION_TO_PLAY: f64 = 0.35;
    const LENGTH_SAMPLES: u16 = 96;
    const SETTLE_MARGIN_MILLISECONDS: u64 = 150;
    const LINE_SELECTOR: &str = "[data-chart-line]";
    const PLOT_SELECTOR: &str = "[data-chart-plot]";

    struct Watching {
        observer: IntersectionObserver,
        _on_change: Closure<dyn FnMut(Array, IntersectionObserver)>,
    }

    fn scaled_length(line: &SvgGeometryElement, width_pixels: f64, height_pixels: f64) -> f64 {
        let total = line.get_total_length();
        let horizontal_scale = width_pixels / 100.0;
        let vertical_scale = height_pixels / 100.0;
        let screen_point = |step: u16| {
            line.get_point_at_length(total * f32::from(step) / f32::from(LENGTH_SAMPLES))
                .ok()
                .map(|point| {
                    (
                        f64::from(point.x()) * horizontal_scale,
                        f64::from(point.y()) * vertical_scale,
                    )
                })
        };
        let points: Vec<(f64, f64)> = (0..=LENGTH_SAMPLES).filter_map(screen_point).collect();
        points
            .windows(2)
            .filter_map(|pair| match pair {
                [from, to] => Some((to.0 - from.0).hypot(to.1 - from.1)),
                _ => None,
            })
            .sum()
    }

    fn measure_lines(figure: &Element) {
        let Some(plot) = figure.query_selector(PLOT_SELECTOR).ok().flatten() else {
            return;
        };
        let bounds = plot.get_bounding_client_rect();
        let Ok(lines) = figure.query_selector_all(LINE_SELECTOR) else {
            return;
        };
        for index in 0..lines.length() {
            let Some(line) = lines.item(index) else {
                continue;
            };
            let (Ok(geometry), Ok(styled)) = (
                line.clone().dyn_into::<SvgGeometryElement>(),
                line.dyn_into::<SvgElement>(),
            ) else {
                continue;
            };
            let length = scaled_length(&geometry, bounds.width(), bounds.height());
            styled
                .style()
                .set_property("--trace-length", &format!("{length:.1}px"))
                .unwrap_or_default();
        }
    }

    fn play(arrival: ChartArrival, figure: &Element, state: RwSignal<ArrivalState>) {
        measure_lines(figure);
        state.set(ArrivalState::Playing);
        set_timeout(
            move || state.set(ArrivalState::Arrived),
            Duration::from_millis(
                arrival
                    .duration_milliseconds()
                    .saturating_add(SETTLE_MARGIN_MILLISECONDS),
            ),
        );
    }

    fn seen(entries: &Array) -> bool {
        entries.iter().any(|entry| {
            entry
                .dyn_into::<IntersectionObserverEntry>()
                .is_ok_and(|entry| entry.is_intersecting())
        })
    }

    fn watch(
        arrival: ChartArrival,
        figure: &HtmlElement,
        state: RwSignal<ArrivalState>,
    ) -> Option<Watching> {
        let watched: Element = figure.clone().into();
        let on_change = Closure::<dyn FnMut(Array, IntersectionObserver)>::new(
            move |entries: Array, observer: IntersectionObserver| {
                if state.get_untracked() != ArrivalState::Waiting || !seen(&entries) {
                    return;
                }
                observer.disconnect();
                play(arrival, &watched, state);
            },
        );
        let options = IntersectionObserverInit::new();
        options.set_threshold(&VISIBLE_FRACTION_TO_PLAY.into());
        let observer =
            IntersectionObserver::new_with_options(on_change.as_ref().unchecked_ref(), &options)
                .ok()?;
        observer.observe(figure);
        Some(Watching {
            observer,
            _on_change: on_change,
        })
    }

    pub(super) fn play_when_seen(
        arrival: ChartArrival,
        figure: NodeRef<Figure>,
        state: RwSignal<ArrivalState>,
    ) {
        let watching: Rc<RefCell<Option<Watching>>> = Rc::new(RefCell::new(None));
        let started = Rc::clone(&watching);
        Effect::new(move |_| {
            let Some(element) = figure.get() else {
                return;
            };
            if prefers_reduced_motion() {
                state.set(ArrivalState::Arrived);
                return;
            }
            let Ok(mut slot) = started.try_borrow_mut() else {
                return;
            };
            if slot.is_none() {
                *slot = watch(arrival, &element, state);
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
