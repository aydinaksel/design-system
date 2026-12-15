use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::Array;
use leptos::html::Canvas;
use leptos::prelude::*;
use leptos::web_sys::{
    Event, HtmlCanvasElement, IntersectionObserver, IntersectionObserverEntry, PointerEvent,
    WebGl2RenderingContext as Gl, WebGlContextAttributes, WebGlPowerPreference, WebglLoseContext,
};
use send_wrapper::SendWrapper;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use super::gpu::GpuProblem;
use crate::layout_motion::prefers_reduced_motion;

const MAXIMUM_PIXEL_RATIO: f64 = 2.0;
const LONGEST_FRAME_SECONDS: f64 = 0.1;
const STILL_FRAME_SECONDS: f32 = 12.0;
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pointer {
    pub across: f32,
    pub down: f32,
}

pub(crate) struct Frame {
    pub width_pixels: i32,
    pub height_pixels: i32,
    pub seconds: f32,
    pub delta_seconds: f32,
    pub pointer: Option<Pointer>,
    pub still: bool,
}

impl Frame {
    pub(crate) fn aspect(&self) -> f32 {
        single_precision(f64::from(self.width_pixels) / f64::from(self.height_pixels.max(1)))
    }
}

pub(crate) trait Scene {
    fn draw(&mut self, gl: &Gl, frame: &Frame) -> Result<(), GpuProblem>;
    fn release(&mut self, gl: &Gl);

    fn complete(&self) -> bool {
        true
    }
}

pub(crate) type SceneBuilder = Rc<dyn Fn(&Gl) -> Result<Box<dyn Scene>, GpuProblem>>;

pub(crate) fn boxed(scene: impl Scene + 'static) -> Box<dyn Scene> {
    Box::new(scene)
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "shader inputs are single precision, and these values are small and finite"
)]
pub(crate) fn single_precision(value: f64) -> f32 {
    value as f32
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "the value is rounded and clamped to the canvas size range first"
)]
fn whole_pixels(value: f64) -> i32 {
    value.round().clamp(1.0, 16_384.0) as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Health {
    Drawing,
    ContextLost,
    Failed,
}

struct Surface {
    gl: Gl,
    canvas: HtmlCanvasElement,
    build: SceneBuilder,
    scene: Option<Box<dyn Scene>>,
    health: Health,
    visible: bool,
    still: bool,
    drawn_size: Option<(i32, i32)>,
    started_at: Option<f64>,
    previous_timestamp: Option<f64>,
    pointer: Option<Pointer>,
}

impl Surface {
    fn fit_to_layout(&self) -> (i32, i32) {
        let pixel_ratio = window().device_pixel_ratio().min(MAXIMUM_PIXEL_RATIO);
        let width = whole_pixels(f64::from(self.canvas.client_width()) * pixel_ratio);
        let height = whole_pixels(f64::from(self.canvas.client_height()) * pixel_ratio);
        let (Ok(width_unsigned), Ok(height_unsigned)) =
            (u32::try_from(width), u32::try_from(height))
        else {
            return (width, height);
        };
        if self.canvas.width() != width_unsigned || self.canvas.height() != height_unsigned {
            self.canvas.set_width(width_unsigned);
            self.canvas.set_height(height_unsigned);
        }
        (width, height)
    }

    fn ensure_scene(&mut self) {
        if self.scene.is_some() || self.health != Health::Drawing {
            return;
        }
        match (self.build)(&self.gl) {
            Ok(scene) => {
                self.scene = Some(scene);
                self.drawn_size = None;
            }
            Err(problem) => self.fail(&problem),
        }
    }

    fn fail(&mut self, problem: &GpuProblem) {
        leptos::logging::warn!("an effect stopped drawing: {problem}");
        self.health = Health::Failed;
        self.scene = None;
    }

    fn timing(&mut self, timestamp: f64) -> (f32, f32) {
        let started_at = *self.started_at.get_or_insert(timestamp);
        let previous = self
            .previous_timestamp
            .replace(timestamp)
            .unwrap_or(timestamp);
        let delta =
            ((timestamp - previous) / MILLISECONDS_PER_SECOND).clamp(0.0, LONGEST_FRAME_SECONDS);
        let seconds = (timestamp - started_at) / MILLISECONDS_PER_SECOND;
        (single_precision(seconds), single_precision(delta))
    }

    fn tick(&mut self, timestamp: f64) {
        let (seconds, delta_seconds) = self.timing(timestamp);
        if !self.visible {
            return;
        }
        self.ensure_scene();
        let size = self.fit_to_layout();
        if self.still && self.drawn_size == Some(size) {
            return;
        }
        let frame = Frame {
            width_pixels: size.0,
            height_pixels: size.1,
            seconds: if self.still {
                STILL_FRAME_SECONDS
            } else {
                seconds
            },
            delta_seconds: if self.still { 0.0 } else { delta_seconds },
            pointer: if self.still { None } else { self.pointer },
            still: self.still,
        };
        let Some(scene) = self.scene.as_mut() else {
            return;
        };
        self.gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        self.gl.viewport(0, 0, size.0, size.1);
        match scene.draw(&self.gl, &frame) {
            Ok(()) if scene.complete() => self.drawn_size = Some(size),
            Ok(()) => self.drawn_size = None,
            Err(problem) => self.fail(&problem),
        }
    }

    fn follow_pointer(&mut self, event: &PointerEvent) {
        let bounds = self.canvas.get_bounding_client_rect();
        if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
            return;
        }
        self.pointer = Some(Pointer {
            across: single_precision(
                (f64::from(event.client_x()) - bounds.left()) / bounds.width(),
            ),
            down: single_precision((f64::from(event.client_y()) - bounds.top()) / bounds.height()),
        });
    }

    fn lose(&mut self) {
        if self.health == Health::Drawing {
            self.health = Health::ContextLost;
        }
        self.scene = None;
    }

    fn restore(&mut self) {
        if self.health == Health::ContextLost {
            self.health = Health::Drawing;
        }
        self.drawn_size = None;
    }

    fn release(&mut self) {
        if let Some(mut scene) = self.scene.take() {
            scene.release(&self.gl);
        }
        let losing = self
            .gl
            .get_extension("WEBGL_lose_context")
            .ok()
            .flatten()
            .and_then(|extension| extension.dyn_into::<WebglLoseContext>().ok());
        if let Some(extension) = losing {
            extension.lose_context();
        }
    }
}

type AnimationTick = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

struct Running {
    surface: Rc<RefCell<Surface>>,
    tick: AnimationTick,
    request: Rc<Cell<Option<i32>>>,
    observer: Option<IntersectionObserver>,
    _on_visibility: Closure<dyn FnMut(Array)>,
    on_pointer: Closure<dyn FnMut(PointerEvent)>,
    on_lost: Closure<dyn FnMut(Event)>,
    on_restored: Closure<dyn FnMut(Event)>,
}

impl Running {
    fn stop(self) {
        if let Some(request) = self.request.take() {
            window().cancel_animation_frame(request).unwrap_or_default();
        }
        self.tick.replace(None);
        if let Some(observer) = &self.observer {
            observer.disconnect();
        }
        window()
            .remove_event_listener_with_callback(
                "pointermove",
                self.on_pointer.as_ref().unchecked_ref(),
            )
            .unwrap_or_default();
        let Ok(mut surface) = self.surface.try_borrow_mut() else {
            return;
        };
        surface
            .canvas
            .remove_event_listener_with_callback(
                "webglcontextlost",
                self.on_lost.as_ref().unchecked_ref(),
            )
            .unwrap_or_default();
        surface
            .canvas
            .remove_event_listener_with_callback(
                "webglcontextrestored",
                self.on_restored.as_ref().unchecked_ref(),
            )
            .unwrap_or_default();
        surface.release();
    }
}

fn webgl2_context(canvas: &HtmlCanvasElement) -> Result<Gl, GpuProblem> {
    let attributes = WebGlContextAttributes::new();
    attributes.set_antialias(true);
    attributes.set_premultiplied_alpha(true);
    attributes.set_power_preference(WebGlPowerPreference::LowPower);
    canvas
        .get_context_with_context_options("webgl2", &attributes)
        .ok()
        .flatten()
        .and_then(|context| context.dyn_into::<Gl>().ok())
        .ok_or(GpuProblem::NoContext)
}

fn schedule(tick: &AnimationTick, request: &Cell<Option<i32>>) {
    let Ok(slot) = tick.try_borrow() else {
        return;
    };
    let Some(callback) = slot.as_ref() else {
        return;
    };
    request.set(
        window()
            .request_animation_frame(callback.as_ref().unchecked_ref())
            .ok(),
    );
}

fn animation_tick(
    surface: &Rc<RefCell<Surface>>,
    request: &Rc<Cell<Option<i32>>>,
) -> AnimationTick {
    let tick: AnimationTick = Rc::new(RefCell::new(None));
    let next_tick = Rc::clone(&tick);
    let drawing = Rc::clone(surface);
    let next_request = Rc::clone(request);
    let callback = Closure::<dyn FnMut(f64)>::new(move |timestamp: f64| {
        if let Ok(mut surface) = drawing.try_borrow_mut() {
            surface.tick(timestamp);
        }
        schedule(&next_tick, &next_request);
    });
    tick.replace(Some(callback));
    tick
}

fn visibility_observer(
    surface: &Rc<RefCell<Surface>>,
    canvas: &HtmlCanvasElement,
) -> (Option<IntersectionObserver>, Closure<dyn FnMut(Array)>) {
    let watched = Rc::clone(surface);
    let on_visibility = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
        let visible = entries.iter().any(|entry| {
            entry
                .dyn_into::<IntersectionObserverEntry>()
                .is_ok_and(|entry| entry.is_intersecting())
        });
        if let Ok(mut surface) = watched.try_borrow_mut() {
            surface.visible = visible;
        }
    });
    let observer = IntersectionObserver::new(on_visibility.as_ref().unchecked_ref()).ok();
    if let Some(observer) = &observer {
        observer.observe(canvas);
    }
    (observer, on_visibility)
}

fn context_listener(
    surface: &Rc<RefCell<Surface>>,
    change: fn(&mut Surface),
) -> Closure<dyn FnMut(Event)> {
    let changed = Rc::clone(surface);
    Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        event.prevent_default();
        if let Ok(mut surface) = changed.try_borrow_mut() {
            change(&mut surface);
        }
    })
}

fn start(canvas: &HtmlCanvasElement, build: SceneBuilder) -> Result<Running, GpuProblem> {
    let gl = webgl2_context(canvas)?;
    let surface = Rc::new(RefCell::new(Surface {
        gl,
        canvas: canvas.clone(),
        build,
        scene: None,
        health: Health::Drawing,
        visible: true,
        still: prefers_reduced_motion(),
        drawn_size: None,
        started_at: None,
        previous_timestamp: None,
        pointer: None,
    }));
    let request = Rc::new(Cell::new(None));
    let tick = animation_tick(&surface, &request);
    let (observer, on_visibility) = visibility_observer(&surface, canvas);
    let pointing = Rc::clone(&surface);
    let on_pointer = Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
        if let Ok(mut surface) = pointing.try_borrow_mut() {
            surface.follow_pointer(&event);
        }
    });
    window()
        .add_event_listener_with_callback("pointermove", on_pointer.as_ref().unchecked_ref())
        .unwrap_or_default();
    let on_lost = context_listener(&surface, Surface::lose);
    let on_restored = context_listener(&surface, Surface::restore);
    canvas
        .add_event_listener_with_callback("webglcontextlost", on_lost.as_ref().unchecked_ref())
        .unwrap_or_default();
    canvas
        .add_event_listener_with_callback(
            "webglcontextrestored",
            on_restored.as_ref().unchecked_ref(),
        )
        .unwrap_or_default();
    schedule(&tick, &request);
    Ok(Running {
        surface,
        tick,
        request,
        observer,
        _on_visibility: on_visibility,
        on_pointer,
        on_lost,
        on_restored,
    })
}

pub(crate) fn run(canvas: NodeRef<Canvas>, build: SceneBuilder) {
    let running: Rc<RefCell<Option<Running>>> = Rc::new(RefCell::new(None));
    let started = Rc::clone(&running);
    Effect::new(move |_| {
        let Some(element) = canvas.get() else {
            return;
        };
        let Ok(mut slot) = started.try_borrow_mut() else {
            return;
        };
        if slot.is_some() {
            return;
        }
        match start(&element, Rc::clone(&build)) {
            Ok(surface) => *slot = Some(surface),
            Err(problem) => leptos::logging::warn!("an effect could not start: {problem}"),
        }
    });
    let cleanup = SendWrapper::new(running);
    on_cleanup(move || {
        if let Some(surface) = cleanup.replace(None) {
            surface.stop();
        }
    });
}
