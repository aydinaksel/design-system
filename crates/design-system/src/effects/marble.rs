use leptos::html::Canvas;
use leptos::prelude::*;

use super::tone::Rgb;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarblePalette {
    #[default]
    Carrara,
    Calacatta,
    NeroMarquina,
    VerdeAlpi,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Veining {
    frequency: f32,
    sharpness: f32,
    seed: f32,
    drift_rate: f32,
}

const FLOWING_VEINS: Veining = Veining {
    frequency: 3.0,
    sharpness: 16.0,
    seed: 0.0,
    drift_rate: 0.03,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stone {
    base: Rgb,
    vein: Rgb,
    accent: Rgb,
    accent_amount: f32,
    veining: Veining,
}

const COOL_BASE: Rgb = Rgb::new(238, 238, 236);
const WARM_BASE: Rgb = Rgb::new(243, 233, 214);
const COOL_VEIN: Rgb = Rgb::new(108, 118, 132);
const WARM_VEIN: Rgb = Rgb::new(140, 110, 76);
const DEEP_VEIN: Rgb = Rgb::new(40, 38, 36);
const GOLD: Rgb = Rgb::new(196, 160, 88);
const PERCENT: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlabRecipe {
    veins_percent: u8,
    sharpness_percent: u8,
    warmth_percent: u8,
    contrast_percent: u8,
    seed: u16,
}

impl SlabRecipe {
    #[must_use]
    pub fn new(
        veins_percent: u8,
        sharpness_percent: u8,
        warmth_percent: u8,
        contrast_percent: u8,
        seed: u16,
    ) -> Self {
        Self {
            veins_percent: veins_percent.min(100),
            sharpness_percent: sharpness_percent.min(100),
            warmth_percent: warmth_percent.min(100),
            contrast_percent: contrast_percent.min(100),
            seed,
        }
    }

    fn share(percent: u8) -> f32 {
        f32::from(percent) / PERCENT
    }

    fn stone(self) -> Stone {
        let warmth = Self::share(self.warmth_percent);
        let contrast = Self::share(self.contrast_percent);
        let base = COOL_BASE.mix(WARM_BASE, warmth);
        let tinted_vein = COOL_VEIN.mix(WARM_VEIN, warmth);
        let vein = base
            .mix(tinted_vein, 0.35 + 0.65 * contrast)
            .mix(DEEP_VEIN, 0.45 * contrast * contrast);
        Stone {
            base,
            vein,
            accent: GOLD,
            accent_amount: warmth * 0.7,
            veining: Veining {
                frequency: 1.5 + Self::share(self.veins_percent) * 5.0,
                sharpness: 4.0 + Self::share(self.sharpness_percent) * 36.0,
                seed: f32::from(self.seed) * 0.618,
                drift_rate: 0.0,
            },
        }
    }

    #[must_use]
    pub fn base(self) -> Rgb {
        self.stone().base
    }
}

impl MarblePalette {
    const fn stone(self) -> Stone {
        match self {
            Self::Carrara => Stone {
                base: Rgb::new(236, 234, 230),
                vein: Rgb::new(128, 134, 142),
                accent: Rgb::new(176, 182, 190),
                accent_amount: 0.0,
                veining: FLOWING_VEINS,
            },
            Self::Calacatta => Stone {
                base: Rgb::new(244, 240, 232),
                vein: Rgb::new(150, 132, 104),
                accent: Rgb::new(196, 160, 88),
                accent_amount: 0.65,
                veining: FLOWING_VEINS,
            },
            Self::NeroMarquina => Stone {
                base: Rgb::new(22, 23, 26),
                vein: Rgb::new(226, 222, 214),
                accent: Rgb::new(196, 162, 92),
                accent_amount: 0.45,
                veining: FLOWING_VEINS,
            },
            Self::VerdeAlpi => Stone {
                base: Rgb::new(16, 52, 43),
                vein: Rgb::new(200, 224, 210),
                accent: Rgb::new(70, 150, 112),
                accent_amount: 0.35,
                veining: FLOWING_VEINS,
            },
        }
    }

    #[must_use]
    pub const fn base(self) -> Rgb {
        self.stone().base
    }
}

#[component]
pub fn FlowingMarble(#[prop(optional)] palette: MarblePalette) -> impl IntoView {
    let canvas: NodeRef<Canvas> = NodeRef::new();
    #[cfg(feature = "hydrate")]
    scene::start(canvas, palette);
    view! {
        <canvas
            node_ref=canvas
            aria-hidden="true"
            class="block absolute inset-0 size-full"
            style=format!("background: {}", palette.base().css())
        ></canvas>
    }
}

#[component]
pub fn MarbleSlab(#[prop(into)] recipe: Signal<SlabRecipe>) -> impl IntoView {
    let shown = move || {
        let chosen = recipe.get();
        let canvas: NodeRef<Canvas> = NodeRef::new();
        #[cfg(feature = "hydrate")]
        scene::start_with(canvas, chosen.stone());
        view! {
            <canvas
                node_ref=canvas
                aria-hidden="true"
                class="block absolute inset-0 size-full"
                style=format!("background: {}", chosen.base().css())
            ></canvas>
        }
        .into_any()
    };
    shown.into_any()
}

#[cfg(feature = "hydrate")]
mod scene {
    use std::rc::Rc;

    use leptos::html::Canvas;
    use leptos::prelude::NodeRef;
    use leptos::web_sys::{WebGl2RenderingContext as Gl, WebGlUniformLocation};

    use super::super::gpu::{draw_full_screen, GpuProblem, Program};
    use super::super::pointer::SmoothedPointer;
    use super::super::surface::{boxed, run, Frame, Scene};
    use super::{MarblePalette, Stone};

    // Domain warping after Inigo Quilez: https://iquilezles.org/articles/warp/
    const MARBLE_SHADER: &str = r"#version 300 es
precision highp float;
in vec2 surface;
out vec4 color;
uniform vec2 resolution;
uniform float time;
uniform vec2 pointer;
uniform float pointer_presence;
uniform vec3 base_tone;
uniform vec3 vein_tone;
uniform vec3 accent_tone;
uniform float accent_amount;
uniform float vein_frequency;
uniform float vein_sharpness;
uniform float seed;
uniform float drift_rate;

float hash(vec2 cell) {
    cell = fract(cell * vec2(123.34, 456.21));
    cell += dot(cell, cell + 45.32);
    return fract(cell.x * cell.y);
}

float noise(vec2 place) {
    vec2 cell = floor(place);
    vec2 inside = fract(place);
    vec2 blend = inside * inside * (3.0 - 2.0 * inside);
    return mix(
        mix(hash(cell), hash(cell + vec2(1.0, 0.0)), blend.x),
        mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), blend.x),
        blend.y
    );
}

float layered(vec2 place) {
    float sum = 0.0;
    float weight = 0.5;
    mat2 turn = mat2(0.8, 0.6, -0.6, 0.8);
    for (int octave = 0; octave < 6; octave++) {
        sum += weight * noise(place);
        place = turn * place * 2.03;
        weight *= 0.5;
    }
    return sum;
}

void main() {
    float aspect = resolution.x / max(resolution.y, 1.0);
    vec2 offset = vec2(seed * 7.31, seed * 3.17);
    vec2 place = (surface - 0.5) * vec2(aspect, 1.0) * 2.6 + offset;
    vec2 held = (vec2(pointer.x, 1.0 - pointer.y) - 0.5) * vec2(aspect, 1.0) * 2.6 + offset;
    vec2 from_pointer = place - held;
    float nearness = exp(-dot(from_pointer, from_pointer) * 1.4) * pointer_presence;
    place += vec2(-from_pointer.y, from_pointer.x) * nearness * 0.32;

    float drift = time * drift_rate;
    vec2 first = vec2(layered(place + vec2(0.0, drift)), layered(place + vec2(5.2, 1.3) - drift));
    vec2 second = vec2(
        layered(place + 3.5 * first + vec2(1.7, 9.2) + drift * 0.6),
        layered(place + 3.5 * first + vec2(8.3, 2.8))
    );
    float field = layered(place + 3.0 * second);

    float main_wave = sin((place.x * 0.9 + place.y * 0.45) * vein_frequency + field * 9.0);
    float vein = pow(1.0 - abs(main_wave), vein_sharpness);
    float hairline = pow(1.0 - abs(sin((place.y - place.x * 0.4) * 7.0 + second.x * 14.0)), 42.0) * 0.45;
    float cloud = smoothstep(0.25, 0.85, field);

    vec3 stone = mix(base_tone, mix(base_tone, vein_tone, 0.16), cloud);
    stone = mix(stone, vein_tone, clamp(vein * 0.85 + hairline, 0.0, 1.0));
    stone = mix(stone, accent_tone, accent_amount * pow(vein, 3.0) * smoothstep(0.45, 0.7, second.y));
    stone += exp(-dot(from_pointer, from_pointer) * 0.8) * 0.07 * pointer_presence;
    stone += (hash(gl_FragCoord.xy + fract(time)) - 0.5) * 0.02;
    color = vec4(stone, 1.0);
}
";

    struct Uniforms {
        resolution: Option<WebGlUniformLocation>,
        time: Option<WebGlUniformLocation>,
        pointer: Option<WebGlUniformLocation>,
        pointer_presence: Option<WebGlUniformLocation>,
        base_tone: Option<WebGlUniformLocation>,
        vein_tone: Option<WebGlUniformLocation>,
        accent_tone: Option<WebGlUniformLocation>,
        accent_amount: Option<WebGlUniformLocation>,
        vein_frequency: Option<WebGlUniformLocation>,
        vein_sharpness: Option<WebGlUniformLocation>,
        seed: Option<WebGlUniformLocation>,
        drift_rate: Option<WebGlUniformLocation>,
    }

    struct MarbleScene {
        program: Program,
        uniforms: Uniforms,
        stone: Stone,
        pointer: SmoothedPointer,
    }

    impl MarbleScene {
        fn new(gl: &Gl, stone: Stone) -> Result<Self, GpuProblem> {
            let program = Program::full_screen(gl, MARBLE_SHADER)?;
            let uniforms = Uniforms {
                resolution: program.uniform(gl, "resolution"),
                time: program.uniform(gl, "time"),
                pointer: program.uniform(gl, "pointer"),
                pointer_presence: program.uniform(gl, "pointer_presence"),
                base_tone: program.uniform(gl, "base_tone"),
                vein_tone: program.uniform(gl, "vein_tone"),
                accent_tone: program.uniform(gl, "accent_tone"),
                accent_amount: program.uniform(gl, "accent_amount"),
                vein_frequency: program.uniform(gl, "vein_frequency"),
                vein_sharpness: program.uniform(gl, "vein_sharpness"),
                seed: program.uniform(gl, "seed"),
                drift_rate: program.uniform(gl, "drift_rate"),
            };
            Ok(Self {
                program,
                uniforms,
                stone,
                pointer: SmoothedPointer::centred(),
            })
        }
    }

    impl Scene for MarbleScene {
        fn draw(&mut self, gl: &Gl, frame: &Frame) -> Result<(), GpuProblem> {
            self.pointer.follow(frame);
            let uniforms = &self.uniforms;
            self.program.activate(gl);
            gl.bind_vertex_array(None);
            gl.uniform2f(
                uniforms.resolution.as_ref(),
                f32::from(u16::try_from(frame.width_pixels).unwrap_or(u16::MAX)),
                f32::from(u16::try_from(frame.height_pixels).unwrap_or(u16::MAX)),
            );
            gl.uniform1f(uniforms.time.as_ref(), frame.seconds);
            gl.uniform2f(
                uniforms.pointer.as_ref(),
                self.pointer.across,
                self.pointer.down,
            );
            gl.uniform1f(uniforms.pointer_presence.as_ref(), self.pointer.presence);
            gl.uniform3fv_with_f32_array(uniforms.base_tone.as_ref(), &self.stone.base.unit());
            gl.uniform3fv_with_f32_array(uniforms.vein_tone.as_ref(), &self.stone.vein.unit());
            gl.uniform3fv_with_f32_array(uniforms.accent_tone.as_ref(), &self.stone.accent.unit());
            gl.uniform1f(uniforms.accent_amount.as_ref(), self.stone.accent_amount);
            let veining = self.stone.veining;
            gl.uniform1f(uniforms.vein_frequency.as_ref(), veining.frequency);
            gl.uniform1f(uniforms.vein_sharpness.as_ref(), veining.sharpness);
            gl.uniform1f(uniforms.seed.as_ref(), veining.seed);
            gl.uniform1f(uniforms.drift_rate.as_ref(), veining.drift_rate);
            draw_full_screen(gl);
            Ok(())
        }

        fn release(&mut self, gl: &Gl) {
            self.program.release(gl);
        }
    }

    pub(super) fn start(canvas: NodeRef<Canvas>, palette: MarblePalette) {
        start_with(canvas, palette.stone());
    }

    pub(super) fn start_with(canvas: NodeRef<Canvas>, stone: Stone) {
        run(
            canvas,
            Rc::new(move |gl: &Gl| MarbleScene::new(gl, stone).map(boxed)),
        );
    }
}
