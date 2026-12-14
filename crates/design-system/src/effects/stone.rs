use leptos::html::Canvas;
use leptos::prelude::*;

use super::tone::Rgb;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoneKind {
    Granite,
    Travertine,
    Limestone,
    Terrazzo,
    Quartzite,
    Onyx,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StoneTones {
    first: Rgb,
    second: Rgb,
    third: Rgb,
    fourth: Rgb,
}

impl StoneKind {
    pub const ALL: [Self; 6] = [
        Self::Granite,
        Self::Travertine,
        Self::Limestone,
        Self::Terrazzo,
        Self::Quartzite,
        Self::Onyx,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Granite => "Granite",
            Self::Travertine => "Travertine",
            Self::Limestone => "Limestone",
            Self::Terrazzo => "Terrazzo",
            Self::Quartzite => "Quartzite",
            Self::Onyx => "Backlit Onyx",
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Granite => {
                "Interlocking crystals of feldspar and quartz, flecked with black mica."
            }
            Self::Travertine => "Vein-cut bands with the open pores left by escaping gas.",
            Self::Limestone => "A soft, quiet cloud with the odd fragment of shell.",
            Self::Terrazzo => "Angular chips of stone set in a pale binder.",
            Self::Quartzite => "Long, flowing veins that glitter where the light falls.",
            Self::Onyx => {
                "Translucent honey bands, lit from behind by a light that follows the pointer."
            }
        }
    }

    #[cfg(feature = "hydrate")]
    const fn shader_index(self) -> i32 {
        match self {
            Self::Granite => 0,
            Self::Travertine => 1,
            Self::Limestone => 2,
            Self::Terrazzo => 3,
            Self::Quartzite => 4,
            Self::Onyx => 5,
        }
    }

    const fn tones(self) -> StoneTones {
        match self {
            Self::Granite => StoneTones {
                first: Rgb::new(201, 198, 193),
                second: Rgb::new(142, 138, 133),
                third: Rgb::new(38, 36, 35),
                fourth: Rgb::new(230, 226, 220),
            },
            Self::Travertine => StoneTones {
                first: Rgb::new(233, 220, 197),
                second: Rgb::new(216, 195, 161),
                third: Rgb::new(196, 165, 125),
                fourth: Rgb::new(150, 124, 92),
            },
            Self::Limestone => StoneTones {
                first: Rgb::new(232, 223, 207),
                second: Rgb::new(217, 205, 184),
                third: Rgb::new(185, 169, 143),
                fourth: Rgb::new(206, 196, 178),
            },
            Self::Terrazzo => StoneTones {
                first: Rgb::new(154, 154, 150),
                second: Rgb::new(47, 47, 49),
                third: Rgb::new(197, 107, 74),
                fourth: Rgb::new(126, 143, 122),
            },
            Self::Quartzite => StoneTones {
                first: Rgb::new(236, 230, 220),
                second: Rgb::new(215, 203, 184),
                third: Rgb::new(180, 154, 120),
                fourth: Rgb::new(250, 247, 240),
            },
            Self::Onyx => StoneTones {
                first: Rgb::new(138, 74, 18),
                second: Rgb::new(217, 138, 43),
                third: Rgb::new(243, 217, 160),
                fourth: Rgb::new(255, 244, 214),
            },
        }
    }

    #[must_use]
    pub const fn base(self) -> Rgb {
        match self {
            Self::Terrazzo => Rgb::new(233, 228, 220),
            other => other.tones().first,
        }
    }
}

#[component]
pub fn StoneSurface(kind: StoneKind) -> impl IntoView {
    let canvas: NodeRef<Canvas> = NodeRef::new();
    #[cfg(feature = "hydrate")]
    scene::start(canvas, kind);
    view! {
        <canvas
            node_ref=canvas
            aria-hidden="true"
            class="block absolute inset-0 size-full"
            style=format!("background: {}", kind.base().css())
        ></canvas>
    }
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
    use super::super::tone::Rgb;
    use super::StoneKind;

    const TERRAZZO_BINDER: Rgb = Rgb::new(233, 228, 220);

    // Domain warping after Inigo Quilez: https://iquilezles.org/articles/warp/
    // Cellular noise after Steven Worley, "A Cellular Texture Basis Function" (1996).
    const STONE_SHADER: &str = r"#version 300 es
precision highp float;
in vec2 surface;
out vec4 color;
uniform vec2 resolution;
uniform float time;
uniform vec2 pointer;
uniform float pointer_presence;
uniform int kind;
uniform vec3 first_tone;
uniform vec3 second_tone;
uniform vec3 third_tone;
uniform vec3 fourth_tone;
uniform vec3 binder_tone;

float hash(vec2 cell) {
    cell = fract(cell * vec2(123.34, 456.21));
    cell += dot(cell, cell + 45.32);
    return fract(cell.x * cell.y);
}

vec2 hash_pair(vec2 cell) {
    return fract(sin(vec2(dot(cell, vec2(127.1, 311.7)), dot(cell, vec2(269.5, 183.3)))) * 43758.5453);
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
    for (int octave = 0; octave < 5; octave++) {
        sum += weight * noise(place);
        place = turn * place * 2.03;
        weight *= 0.5;
    }
    return sum;
}

vec4 crystals(vec2 place) {
    vec2 cell = floor(place);
    vec2 inside = fract(place);
    float nearest = 8.0;
    float second = 8.0;
    vec2 owner = cell;
    for (int down = -1; down <= 1; down++) {
        for (int across = -1; across <= 1; across++) {
            vec2 neighbour = vec2(float(across), float(down));
            vec2 offset = neighbour + hash_pair(cell + neighbour) - inside;
            float distance_squared = dot(offset, offset);
            if (distance_squared < nearest) {
                second = nearest;
                nearest = distance_squared;
                owner = cell + neighbour;
            } else if (distance_squared < second) {
                second = distance_squared;
            }
        }
    }
    return vec4(sqrt(nearest), sqrt(second), hash(owner), hash(owner + 17.0));
}

vec3 granite(vec2 place) {
    vec4 crystal = crystals(place * 24.0 + layered(place * 3.0) * 1.2);
    vec3 tone = mix(first_tone, second_tone, step(0.5, crystal.z));
    tone = mix(tone, fourth_tone, step(0.78, crystal.z));
    tone = mix(tone, third_tone, step(0.9, crystal.z));
    tone *= 0.88 + 0.24 * crystal.w;
    vec4 speck = crystals(place * 64.0);
    return mix(tone, third_tone, step(0.94, speck.z) * 0.85);
}

vec3 travertine(vec2 place) {
    float band = place.y * 3.2 + layered(place * vec2(0.6, 2.0)) * 1.6;
    float bands = sin(band * 6.0) * 0.5 + 0.5;
    vec3 tone = mix(first_tone, second_tone, smoothstep(0.2, 0.8, bands));
    tone = mix(tone, third_tone, smoothstep(0.62, 0.9, layered(vec2(place.x * 0.8, band * 2.0))) * 0.6);
    float pores = layered(vec2(place.x * 5.0, band * 18.0));
    return mix(tone, fourth_tone, smoothstep(0.66, 0.7, pores) * 0.85);
}

vec3 limestone(vec2 place) {
    float cloud = layered(place * 1.4);
    vec3 tone = mix(first_tone, second_tone, smoothstep(0.3, 0.75, cloud));
    tone = mix(tone, fourth_tone, smoothstep(0.55, 0.8, layered(place * 4.0 + 7.0)) * 0.4);
    vec4 fossil = crystals(place * 9.0);
    float shell = smoothstep(0.05, 0.0, abs(fossil.x - 0.2)) * step(0.86, fossil.z) * step(0.5, fossil.w);
    tone = mix(tone, third_tone, shell * 0.55);
    return tone + (noise(place * 140.0) - 0.5) * 0.025;
}

vec3 chip_tone(float pick) {
    if (pick < 0.3) return first_tone;
    if (pick < 0.55) return second_tone;
    if (pick < 0.78) return third_tone;
    return fourth_tone;
}

vec3 terrazzo(vec2 place) {
    vec3 binder = binder_tone + (noise(place * 110.0) - 0.5) * 0.035;
    vec4 large = crystals(place * 6.0 + layered(place * 2.0) * 0.5);
    float large_chip = smoothstep(0.1, 0.13, large.y - large.x) * step(0.3, large.z);
    vec4 small = crystals(place * 19.0 + 3.0);
    float small_chip = smoothstep(0.12, 0.16, small.y - small.x) * step(0.55, small.z);
    vec3 tone = mix(binder, chip_tone(small.w) * (0.9 + 0.2 * small.z), small_chip);
    return mix(tone, chip_tone(large.w) * (0.9 + 0.2 * large.z), large_chip);
}

vec3 quartzite(vec2 place, float lit) {
    vec2 stretched = place * vec2(0.45, 2.4);
    float field = layered(stretched + vec2(layered(stretched * 1.5), layered(stretched * 1.5 + 4.0)) * 1.8);
    float vein = pow(1.0 - abs(sin(field * 14.0)), 10.0);
    vec3 tone = mix(first_tone, second_tone, smoothstep(0.35, 0.7, field));
    tone = mix(tone, third_tone, vein * 0.7);
    float glint = step(0.985, hash(floor(gl_FragCoord.xy / 2.0)));
    return tone + fourth_tone * glint * (0.15 + lit * 0.9);
}

vec3 onyx(vec2 place, vec2 light) {
    vec2 warped = place + vec2(layered(place * 1.2), layered(place * 1.2 + 5.0)) * 1.4;
    float rings = sin(length(warped - vec2(0.3, -0.2)) * 9.0 + layered(warped * 2.0) * 4.0) * 0.5 + 0.5;
    vec3 tone = mix(first_tone, second_tone, rings);
    tone = mix(tone, third_tone, smoothstep(0.8, 1.0, rings) * 0.7);
    float thickness = layered(warped * 3.0);
    vec2 from_light = place - light;
    float glow = 0.35 + 1.7 * exp(-dot(from_light, from_light) * 0.9);
    vec3 lit = tone * glow * (1.3 - thickness * 0.7) + fourth_tone * pow(glow * 0.45, 3.0) * 0.4;
    return 1.0 - exp(-lit * 1.3);
}

void main() {
    float aspect = resolution.x / max(resolution.y, 1.0);
    vec2 place = (surface - 0.5) * vec2(aspect, 1.0) * 2.6;
    vec2 held = (vec2(pointer.x, 1.0 - pointer.y) - 0.5) * vec2(aspect, 1.0) * 2.6;
    vec2 wander = vec2(sin(time * 0.31) * aspect * 0.8, cos(time * 0.23) * 0.7);
    vec2 light = mix(wander, held, pointer_presence);
    vec2 from_light = place - light;
    float lit = exp(-dot(from_light, from_light) * 1.2);
    vec3 stone;
    if (kind == 0) stone = granite(place);
    else if (kind == 1) stone = travertine(place);
    else if (kind == 2) stone = limestone(place);
    else if (kind == 3) stone = terrazzo(place);
    else if (kind == 4) stone = quartzite(place, lit);
    else stone = onyx(place, light);
    if (kind != 5) {
        stone += lit * 0.06;
    }
    stone += (hash(gl_FragCoord.xy + fract(time)) - 0.5) * 0.015;
    color = vec4(stone, 1.0);
}
";

    struct Uniforms {
        resolution: Option<WebGlUniformLocation>,
        time: Option<WebGlUniformLocation>,
        pointer: Option<WebGlUniformLocation>,
        pointer_presence: Option<WebGlUniformLocation>,
        kind: Option<WebGlUniformLocation>,
        tones: [Option<WebGlUniformLocation>; 4],
        binder: Option<WebGlUniformLocation>,
    }

    struct StoneScene {
        program: Program,
        uniforms: Uniforms,
        kind: StoneKind,
        pointer: SmoothedPointer,
    }

    impl StoneScene {
        fn new(gl: &Gl, kind: StoneKind) -> Result<Self, GpuProblem> {
            let program = Program::full_screen(gl, STONE_SHADER)?;
            let uniforms = Uniforms {
                resolution: program.uniform(gl, "resolution"),
                time: program.uniform(gl, "time"),
                pointer: program.uniform(gl, "pointer"),
                pointer_presence: program.uniform(gl, "pointer_presence"),
                kind: program.uniform(gl, "kind"),
                tones: ["first_tone", "second_tone", "third_tone", "fourth_tone"]
                    .map(|name| program.uniform(gl, name)),
                binder: program.uniform(gl, "binder_tone"),
            };
            Ok(Self {
                program,
                uniforms,
                kind,
                pointer: SmoothedPointer::centred(),
            })
        }
    }

    impl Scene for StoneScene {
        fn draw(&mut self, gl: &Gl, frame: &Frame) -> Result<(), GpuProblem> {
            self.pointer.follow(frame);
            let uniforms = &self.uniforms;
            let tones = self.kind.tones();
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
            gl.uniform1i(uniforms.kind.as_ref(), self.kind.shader_index());
            for (location, tone) in
                uniforms
                    .tones
                    .iter()
                    .zip([tones.first, tones.second, tones.third, tones.fourth])
            {
                gl.uniform3fv_with_f32_array(location.as_ref(), &tone.unit());
            }
            gl.uniform3fv_with_f32_array(uniforms.binder.as_ref(), &TERRAZZO_BINDER.unit());
            draw_full_screen(gl);
            Ok(())
        }

        fn release(&mut self, gl: &Gl) {
            self.program.release(gl);
        }
    }

    pub(super) fn start(canvas: NodeRef<Canvas>, kind: StoneKind) {
        run(
            canvas,
            Rc::new(move |gl: &Gl| StoneScene::new(gl, kind).map(boxed)),
        );
    }
}
