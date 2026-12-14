use leptos::web_sys::{WebGl2RenderingContext as Gl, WebGlUniformLocation};

use super::gpu::{bind_texture_unit, draw_full_screen, GpuProblem, Program, RenderTarget};
use super::surface::Frame;

const BRIGHT_PASS_SHADER: &str = r"#version 300 es
precision mediump float;
in vec2 surface;
out vec4 color;
uniform sampler2D scene;
uniform float threshold;
void main() {
    vec3 lit = texture(scene, surface).rgb;
    float brightest = max(lit.r, max(lit.g, lit.b));
    float kept = max(brightest - threshold, 0.0) / max(brightest, 0.0001);
    color = vec4(lit * kept, 1.0);
}
";

// Separable Gaussian with linear sampling, nine taps in five reads:
// https://www.rastergrid.com/blog/2010/09/efficient-gaussian-blur-with-linear-sampling/
const BLUR_SHADER: &str = r"#version 300 es
precision mediump float;
in vec2 surface;
out vec4 color;
uniform sampler2D source;
uniform vec2 reach;
const float offsets[3] = float[](0.0, 1.3846153846, 3.2307692308);
const float weights[3] = float[](0.2270270270, 0.3162162162, 0.0702702703);
void main() {
    vec3 sum = texture(source, surface).rgb * weights[0];
    for (int tap = 1; tap < 3; tap++) {
        sum += texture(source, surface + reach * offsets[tap]).rgb * weights[tap];
        sum += texture(source, surface - reach * offsets[tap]).rgb * weights[tap];
    }
    color = vec4(sum, 1.0);
}
";

const COMPOSITE_SHADER: &str = r"#version 300 es
precision mediump float;
in vec2 surface;
out vec4 color;
uniform sampler2D scene;
uniform sampler2D glow;
uniform float strength;
float dither(vec2 pixel) {
    return fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715)))) / 255.0;
}
void main() {
    vec3 lit = texture(scene, surface).rgb + texture(glow, surface).rgb * strength;
    color = vec4(lit + dither(gl_FragCoord.xy), 1.0);
}
";

const BLUR_ROUNDS: [f32; 3] = [1.0, 2.0, 3.5];
const SCENE_UNIT: u32 = 0;
const GLOW_UNIT: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BloomSettings {
    pub threshold: f32,
    pub strength: f32,
}

struct Targets {
    scene: RenderTarget,
    glow: RenderTarget,
    blurred: RenderTarget,
}

impl Targets {
    fn new(gl: &Gl, frame: &Frame) -> Result<Self, GpuProblem> {
        let half_width = frame.width_pixels / 2;
        let half_height = frame.height_pixels / 2;
        Ok(Self {
            scene: RenderTarget::new(gl, frame.width_pixels, frame.height_pixels)?,
            glow: RenderTarget::new(gl, half_width, half_height)?,
            blurred: RenderTarget::new(gl, half_width, half_height)?,
        })
    }

    fn fits(&self, frame: &Frame) -> bool {
        self.scene.width_pixels == frame.width_pixels.max(1)
            && self.scene.height_pixels == frame.height_pixels.max(1)
    }

    fn release(&self, gl: &Gl) {
        self.scene.release(gl);
        self.glow.release(gl);
        self.blurred.release(gl);
    }
}

pub(crate) struct Bloom {
    settings: BloomSettings,
    bright: Program,
    blur: Program,
    composite: Program,
    bright_scene: Option<WebGlUniformLocation>,
    bright_threshold: Option<WebGlUniformLocation>,
    blur_source: Option<WebGlUniformLocation>,
    blur_reach: Option<WebGlUniformLocation>,
    composite_scene: Option<WebGlUniformLocation>,
    composite_glow: Option<WebGlUniformLocation>,
    composite_strength: Option<WebGlUniformLocation>,
    targets: Option<Targets>,
}

impl Bloom {
    pub(crate) fn new(gl: &Gl, settings: BloomSettings) -> Result<Self, GpuProblem> {
        let bright = Program::full_screen(gl, BRIGHT_PASS_SHADER)?;
        let blur = Program::full_screen(gl, BLUR_SHADER)?;
        let composite = Program::full_screen(gl, COMPOSITE_SHADER)?;
        Ok(Self {
            settings,
            bright_scene: bright.uniform(gl, "scene"),
            bright_threshold: bright.uniform(gl, "threshold"),
            blur_source: blur.uniform(gl, "source"),
            blur_reach: blur.uniform(gl, "reach"),
            composite_scene: composite.uniform(gl, "scene"),
            composite_glow: composite.uniform(gl, "glow"),
            composite_strength: composite.uniform(gl, "strength"),
            bright,
            blur,
            composite,
            targets: None,
        })
    }

    pub(crate) fn begin(&mut self, gl: &Gl, frame: &Frame) -> Result<(), GpuProblem> {
        if !self
            .targets
            .as_ref()
            .is_some_and(|targets| targets.fits(frame))
        {
            if let Some(stale) = self.targets.take() {
                stale.release(gl);
            }
            self.targets = Some(Targets::new(gl, frame)?);
        }
        if let Some(targets) = &self.targets {
            targets.scene.bind(gl);
        }
        Ok(())
    }

    fn blur_pass(&self, gl: &Gl, from: &RenderTarget, to: &RenderTarget, reach: (f32, f32)) {
        to.bind(gl);
        bind_texture_unit(gl, SCENE_UNIT, &from.texture);
        gl.uniform2f(self.blur_reach.as_ref(), reach.0, reach.1);
        draw_full_screen(gl);
    }

    pub(crate) fn finish(&self, gl: &Gl, frame: &Frame) {
        let Some(targets) = &self.targets else {
            return;
        };
        gl.bind_vertex_array(None);
        gl.disable(Gl::DEPTH_TEST);
        gl.disable(Gl::BLEND);

        targets.glow.bind(gl);
        self.bright.activate(gl);
        bind_texture_unit(gl, SCENE_UNIT, &targets.scene.texture);
        gl.uniform1i(self.bright_scene.as_ref(), 0);
        gl.uniform1f(self.bright_threshold.as_ref(), self.settings.threshold);
        draw_full_screen(gl);

        self.blur.activate(gl);
        gl.uniform1i(self.blur_source.as_ref(), 0);
        let texel_across =
            1.0 / f32::from(u16::try_from(targets.glow.width_pixels).unwrap_or(u16::MAX));
        let texel_down =
            1.0 / f32::from(u16::try_from(targets.glow.height_pixels).unwrap_or(u16::MAX));
        for spread in BLUR_ROUNDS {
            self.blur_pass(
                gl,
                &targets.glow,
                &targets.blurred,
                (texel_across * spread, 0.0),
            );
            self.blur_pass(
                gl,
                &targets.blurred,
                &targets.glow,
                (0.0, texel_down * spread),
            );
        }

        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, frame.width_pixels, frame.height_pixels);
        self.composite.activate(gl);
        bind_texture_unit(gl, SCENE_UNIT, &targets.scene.texture);
        bind_texture_unit(gl, GLOW_UNIT, &targets.glow.texture);
        gl.uniform1i(self.composite_scene.as_ref(), 0);
        gl.uniform1i(self.composite_glow.as_ref(), 1);
        gl.uniform1f(self.composite_strength.as_ref(), self.settings.strength);
        draw_full_screen(gl);
    }

    pub(crate) fn release(&mut self, gl: &Gl) {
        if let Some(targets) = self.targets.take() {
            targets.release(gl);
        }
        self.bright.release(gl);
        self.blur.release(gl);
        self.composite.release(gl);
    }
}
