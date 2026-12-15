use leptos::html::Canvas;
use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct MaterialMaps {
    pub colour: String,
    pub normal: String,
    pub roughness: String,
    pub repeats_down: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Finish {
    #[default]
    Polished,
    Honed,
    Leathered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceEffect {
    RakingLight(Finish),
    WetLook,
    Polishing,
    Bookmatch,
}

#[component]
pub fn MaterialSurface(maps: MaterialMaps, effect: SurfaceEffect) -> impl IntoView {
    let canvas: NodeRef<Canvas> = NodeRef::new();
    #[cfg(feature = "hydrate")]
    scene::start(canvas, maps, effect);
    #[cfg(not(feature = "hydrate"))]
    let _ = (maps, effect);
    view! {
        <canvas
            node_ref=canvas
            aria-hidden="true"
            class="block absolute inset-0 bg-gray-300 size-full"
        ></canvas>
    }
}

#[cfg(feature = "hydrate")]
mod scene {
    use std::rc::Rc;

    use leptos::html::Canvas;
    use leptos::prelude::NodeRef;
    use leptos::web_sys::{WebGl2RenderingContext as Gl, WebGlUniformLocation};

    use super::super::gpu::{
        bind_texture_unit, draw_full_screen, GpuProblem, Program, RenderTarget,
    };
    use super::super::pointer::SmoothedPointer;
    use super::super::surface::{boxed, run, Frame, Scene};
    use super::super::texture::{Encoding, ImageTexture};
    use super::{Finish, MaterialMaps, SurfaceEffect};

    const TRACE_SIZE_PIXELS: i32 = 512;
    const BRUSH_RADIUS: f32 = 0.09;
    const DRYING_PER_SECOND: f32 = 0.22;
    const COLOUR_UNIT: u32 = 0;
    const NORMAL_UNIT: u32 = 1;
    const ROUGHNESS_UNIT: u32 = 2;
    const TRACE_UNIT: u32 = 3;

    const TRACE_SHADER: &str = r"#version 300 es
precision highp float;
in vec2 surface;
out vec4 color;
uniform sampler2D previous;
uniform vec2 brush_from;
uniform vec2 brush_to;
uniform float brush_radius;
uniform float brush_strength;
uniform float aspect;
uniform float fading;

float distance_to_stroke(vec2 place, vec2 from, vec2 to) {
    vec2 along = to - from;
    float reach = clamp(dot(place - from, along) / max(dot(along, along), 0.000001), 0.0, 1.0);
    return length(place - from - along * reach);
}

void main() {
    vec2 stretch = vec2(aspect, 1.0);
    float distance = distance_to_stroke(surface * stretch, brush_from * stretch, brush_to * stretch);
    float touched = smoothstep(brush_radius, brush_radius * 0.35, distance) * brush_strength;
    float kept = texture(previous, surface).r - fading;
    color = vec4(clamp(max(kept, touched), 0.0, 1.0), 0.0, 0.0, 1.0);
}
";

    // Cook-Torrance with the GGX distribution and Schlick's Fresnel:
    // https://learnopengl.com/PBR/Theory
    const MATERIAL_SHADER: &str = r"#version 300 es
precision highp float;
in vec2 surface;
out vec4 color;
uniform sampler2D colour_map;
uniform sampler2D normal_map;
uniform sampler2D roughness_map;
uniform sampler2D trace_map;
uniform vec2 resolution;
uniform float repeats_down;
uniform int effect;
uniform int finish;
uniform vec2 pointer;
uniform float pointer_presence;
uniform float time;

const float PI = 3.14159265;

float distribution(float facing, float roughness) {
    float alpha = roughness * roughness;
    float alpha_squared = alpha * alpha;
    float denominator = facing * facing * (alpha_squared - 1.0) + 1.0;
    return alpha_squared / (PI * denominator * denominator);
}

float shadowing(float facing, float roughness) {
    float remap = (roughness + 1.0) * (roughness + 1.0) / 8.0;
    return facing / (facing * (1.0 - remap) + remap);
}

vec3 shade(vec3 albedo, vec3 normal, float roughness, vec3 place, vec3 light, float power) {
    vec3 toward_light = light - place;
    float light_distance = length(toward_light);
    toward_light /= light_distance;
    vec3 toward_eye = normalize(vec3(0.0, 0.0, 2.2) - place);
    vec3 halfway = normalize(toward_light + toward_eye);
    float lit = max(dot(normal, toward_light), 0.0);
    float seen = max(dot(normal, toward_eye), 0.0001);
    vec3 fresnel = vec3(0.04) + (1.0 - 0.04) * pow(1.0 - max(dot(halfway, toward_eye), 0.0), 5.0);
    float specular = distribution(max(dot(normal, halfway), 0.0), roughness)
        * shadowing(lit, roughness) * shadowing(seen, roughness) / max(4.0 * lit * seen, 0.0001);
    vec3 diffuse = (1.0 - fresnel) * albedo / PI;
    float falloff = power / (1.0 + light_distance * light_distance * 0.6);
    return (diffuse + fresnel * specular) * lit * falloff;
}

void main() {
    float aspect = resolution.x / max(resolution.y, 1.0);
    vec2 place = (surface - 0.5) * vec2(aspect, 1.0);
    vec2 held = (vec2(pointer.x, 1.0 - pointer.y) - 0.5) * vec2(aspect, 1.0);
    vec2 wander = vec2(sin(time * 0.4) * aspect * 0.4, cos(time * 0.29) * 0.35);
    vec2 light_place = mix(wander, held, pointer_presence);

    vec2 texture_place = place * repeats_down;
    if (effect == 3) {
        texture_place = vec2(abs(place.x) + 0.35 + light_place.x * 0.6, place.y) * repeats_down;
        light_place = vec2(aspect * 0.3, 0.35);
    }
    vec3 albedo = texture(colour_map, texture_place).rgb;
    vec3 tangent_normal = texture(normal_map, texture_place).xyz * 2.0 - 1.0;
    if (effect == 3 && place.x < 0.0) {
        tangent_normal.x = -tangent_normal.x;
    }
    float roughness = texture(roughness_map, texture_place).r;
    float trace = texture(trace_map, surface).r;

    float relief = 0.4;
    float light_height = 0.6;
    float power = 7.0;
    if (effect == 0) {
        light_height = 0.18;
        power = 5.0;
        if (finish == 0) {
            roughness = mix(roughness, 0.06, 0.85);
            relief = 0.25;
        } else if (finish == 1) {
            roughness = 0.55 + roughness * 0.3;
            relief = 0.55;
            albedo = mix(albedo, vec3(dot(albedo, vec3(0.333))), 0.15) * 1.06;
        } else {
            roughness = 0.5 + roughness * 0.2;
            relief = 1.8;
        }
    } else if (effect == 1) {
        roughness = mix(0.6 + roughness * 0.25, 0.04, trace);
        albedo = mix(albedo, pow(albedo, vec3(1.35)) * 0.72, trace);
        relief = mix(0.55, 0.3, trace);
        light_place = vec2(aspect * 0.25, 0.3);
        light_height = 0.9;
        power = 9.0;
    } else if (effect == 2) {
        roughness = mix(0.62 + roughness * 0.25, 0.05, trace);
        albedo = mix(mix(albedo, vec3(dot(albedo, vec3(0.333))), 0.2) * 1.08, albedo * 0.94, trace);
        relief = mix(0.6, 0.25, trace);
        light_height = 0.7;
    } else {
        roughness = mix(roughness, 0.08, 0.8);
        relief = 0.3;
        light_height = 1.1;
        power = 9.0;
    }

    vec3 normal = normalize(vec3(tangent_normal.xy * relief, 1.0));
    vec3 position = vec3(place, 0.0);
    vec3 lit = shade(albedo, normal, max(roughness, 0.03), position, vec3(light_place, light_height), power);
    vec3 ambient = albedo * 0.18;
    vec3 exposed = vec3(1.0) - exp(-(lit + ambient) * 1.6);
    color = vec4(pow(exposed, vec3(1.0 / 2.2)), 1.0);
}
";

    struct Trace {
        program: Program,
        targets: [RenderTarget; 2],
        current: usize,
        previous_brush: Option<(f32, f32)>,
        previous: Option<WebGlUniformLocation>,
        brush_from: Option<WebGlUniformLocation>,
        brush_to: Option<WebGlUniformLocation>,
        brush_radius: Option<WebGlUniformLocation>,
        brush_strength: Option<WebGlUniformLocation>,
        aspect: Option<WebGlUniformLocation>,
        fading: Option<WebGlUniformLocation>,
        fading_per_second: f32,
    }

    impl Trace {
        fn new(gl: &Gl, fading_per_second: f32) -> Result<Self, GpuProblem> {
            let program = Program::full_screen(gl, TRACE_SHADER)?;
            let targets = [
                RenderTarget::new(gl, TRACE_SIZE_PIXELS, TRACE_SIZE_PIXELS)?,
                RenderTarget::new(gl, TRACE_SIZE_PIXELS, TRACE_SIZE_PIXELS)?,
            ];
            for target in &targets {
                target.bind(gl);
                gl.clear_color(0.0, 0.0, 0.0, 1.0);
                gl.clear(Gl::COLOR_BUFFER_BIT);
            }
            Ok(Self {
                previous: program.uniform(gl, "previous"),
                brush_from: program.uniform(gl, "brush_from"),
                brush_to: program.uniform(gl, "brush_to"),
                brush_radius: program.uniform(gl, "brush_radius"),
                brush_strength: program.uniform(gl, "brush_strength"),
                aspect: program.uniform(gl, "aspect"),
                fading: program.uniform(gl, "fading"),
                program,
                targets,
                current: 0,
                previous_brush: None,
                fading_per_second,
            })
        }

        fn current_target(&self) -> Option<&RenderTarget> {
            self.targets.get(self.current)
        }

        fn advance(&mut self, gl: &Gl, frame: &Frame) {
            let next = usize::from(self.current == 0);
            let (Some(from), Some(to)) = (self.targets.get(self.current), self.targets.get(next))
            else {
                return;
            };
            let brush = frame
                .pointer
                .map(|pointer| (pointer.across, 1.0 - pointer.down));
            let start = self.previous_brush.or(brush);
            to.bind(gl);
            self.program.activate(gl);
            bind_texture_unit(gl, 0, &from.texture);
            gl.uniform1i(self.previous.as_ref(), 0);
            let (from_place, to_place, strength) = match (start, brush) {
                (Some(start), Some(end)) => (start, end, 1.0),
                _ => ((-1.0, -1.0), (-1.0, -1.0), 0.0),
            };
            gl.uniform2f(self.brush_from.as_ref(), from_place.0, from_place.1);
            gl.uniform2f(self.brush_to.as_ref(), to_place.0, to_place.1);
            gl.uniform1f(self.brush_radius.as_ref(), BRUSH_RADIUS);
            gl.uniform1f(self.brush_strength.as_ref(), strength);
            gl.uniform1f(self.aspect.as_ref(), frame.aspect());
            gl.uniform1f(
                self.fading.as_ref(),
                self.fading_per_second * frame.delta_seconds,
            );
            draw_full_screen(gl);
            self.previous_brush = brush;
            self.current = next;
        }

        fn release(&self, gl: &Gl) {
            self.program.release(gl);
            for target in &self.targets {
                target.release(gl);
            }
        }
    }

    struct Uniforms {
        maps: [Option<WebGlUniformLocation>; 4],
        resolution: Option<WebGlUniformLocation>,
        repeats_down: Option<WebGlUniformLocation>,
        effect: Option<WebGlUniformLocation>,
        finish: Option<WebGlUniformLocation>,
        pointer: Option<WebGlUniformLocation>,
        pointer_presence: Option<WebGlUniformLocation>,
        time: Option<WebGlUniformLocation>,
    }

    struct MaterialScene {
        program: Program,
        uniforms: Uniforms,
        colour: ImageTexture,
        normal: ImageTexture,
        roughness: ImageTexture,
        trace: Trace,
        effect: SurfaceEffect,
        repeats_down: f32,
        pointer: SmoothedPointer,
    }

    const fn effect_index(effect: SurfaceEffect) -> i32 {
        match effect {
            SurfaceEffect::RakingLight(_) => 0,
            SurfaceEffect::WetLook => 1,
            SurfaceEffect::Polishing => 2,
            SurfaceEffect::Bookmatch => 3,
        }
    }

    const fn finish_index(effect: SurfaceEffect) -> i32 {
        match effect {
            SurfaceEffect::RakingLight(Finish::Polished)
            | SurfaceEffect::WetLook
            | SurfaceEffect::Polishing
            | SurfaceEffect::Bookmatch => 0,
            SurfaceEffect::RakingLight(Finish::Honed) => 1,
            SurfaceEffect::RakingLight(Finish::Leathered) => 2,
        }
    }

    impl MaterialScene {
        fn new(gl: &Gl, maps: &MaterialMaps, effect: SurfaceEffect) -> Result<Self, GpuProblem> {
            let program = Program::full_screen(gl, MATERIAL_SHADER)?;
            let uniforms = Uniforms {
                maps: ["colour_map", "normal_map", "roughness_map", "trace_map"]
                    .map(|name| program.uniform(gl, name)),
                resolution: program.uniform(gl, "resolution"),
                repeats_down: program.uniform(gl, "repeats_down"),
                effect: program.uniform(gl, "effect"),
                finish: program.uniform(gl, "finish"),
                pointer: program.uniform(gl, "pointer"),
                pointer_presence: program.uniform(gl, "pointer_presence"),
                time: program.uniform(gl, "time"),
            };
            let fading_per_second = match effect {
                SurfaceEffect::WetLook => DRYING_PER_SECOND,
                SurfaceEffect::RakingLight(_)
                | SurfaceEffect::Polishing
                | SurfaceEffect::Bookmatch => 0.0,
            };
            Ok(Self {
                colour: ImageTexture::load(gl, &maps.colour, Encoding::Colour)?,
                normal: ImageTexture::load(gl, &maps.normal, Encoding::Data)?,
                roughness: ImageTexture::load(gl, &maps.roughness, Encoding::Data)?,
                trace: Trace::new(gl, fading_per_second)?,
                program,
                uniforms,
                effect,
                repeats_down: maps.repeats_down,
                pointer: SmoothedPointer::centred(),
            })
        }

        fn traces(&self) -> bool {
            matches!(
                self.effect,
                SurfaceEffect::WetLook | SurfaceEffect::Polishing
            )
        }
    }

    impl Scene for MaterialScene {
        fn draw(&mut self, gl: &Gl, frame: &Frame) -> Result<(), GpuProblem> {
            if !self.complete() {
                return Ok(());
            }
            self.pointer.follow(frame);
            if self.traces() && !frame.still {
                self.trace.advance(gl, frame);
            }
            gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
            gl.viewport(0, 0, frame.width_pixels, frame.height_pixels);
            self.program.activate(gl);
            gl.bind_vertex_array(None);
            let units = [COLOUR_UNIT, NORMAL_UNIT, ROUGHNESS_UNIT, TRACE_UNIT];
            let textures = [
                Some(&self.colour.texture),
                Some(&self.normal.texture),
                Some(&self.roughness.texture),
                self.trace.current_target().map(|target| &target.texture),
            ];
            for ((unit, texture), location) in units.iter().zip(textures).zip(&self.uniforms.maps) {
                if let Some(texture) = texture {
                    bind_texture_unit(gl, *unit, texture);
                }
                gl.uniform1i(location.as_ref(), i32::try_from(*unit).unwrap_or_default());
            }
            let uniforms = &self.uniforms;
            gl.uniform2f(
                uniforms.resolution.as_ref(),
                f32::from(u16::try_from(frame.width_pixels).unwrap_or(u16::MAX)),
                f32::from(u16::try_from(frame.height_pixels).unwrap_or(u16::MAX)),
            );
            gl.uniform1f(uniforms.repeats_down.as_ref(), self.repeats_down);
            gl.uniform1i(uniforms.effect.as_ref(), effect_index(self.effect));
            gl.uniform1i(uniforms.finish.as_ref(), finish_index(self.effect));
            gl.uniform2f(
                uniforms.pointer.as_ref(),
                self.pointer.across,
                self.pointer.down,
            );
            gl.uniform1f(uniforms.pointer_presence.as_ref(), self.pointer.presence);
            gl.uniform1f(uniforms.time.as_ref(), frame.seconds);
            draw_full_screen(gl);
            Ok(())
        }

        fn release(&mut self, gl: &Gl) {
            self.program.release(gl);
            self.colour.release(gl);
            self.normal.release(gl);
            self.roughness.release(gl);
            self.trace.release(gl);
        }

        fn complete(&self) -> bool {
            self.colour.loaded() && self.normal.loaded() && self.roughness.loaded()
        }
    }

    pub(super) fn start(canvas: NodeRef<Canvas>, maps: MaterialMaps, effect: SurfaceEffect) {
        run(
            canvas,
            Rc::new(move |gl: &Gl| MaterialScene::new(gl, &maps, effect).map(boxed)),
        );
    }
}
