use std::fmt;

use js_sys::Float32Array;
use leptos::web_sys::{
    WebGl2RenderingContext as Gl, WebGlBuffer, WebGlFramebuffer, WebGlProgram, WebGlShader,
    WebGlTexture, WebGlUniformLocation,
};

pub(crate) const FULL_SCREEN_VERTEX_SHADER: &str = r"#version 300 es
out vec2 surface;
void main() {
    vec2 corner = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    surface = corner;
    gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}
";

const FULL_SCREEN_TRIANGLE_VERTICES: i32 = 3;

#[derive(Clone, Debug)]
pub(crate) enum GpuProblem {
    NoContext,
    Shader(String),
    Link(String),
    Resource(&'static str),
}

impl fmt::Display for GpuProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoContext => formatter.write_str("the browser offers no WebGL 2 context"),
            Self::Shader(log) => write!(formatter, "a shader did not compile: {log}"),
            Self::Link(log) => write!(formatter, "a shader program did not link: {log}"),
            Self::Resource(what) => write!(formatter, "could not create {what}"),
        }
    }
}

fn compile(gl: &Gl, kind: u32, source: &str) -> Result<WebGlShader, GpuProblem> {
    let shader = gl
        .create_shader(kind)
        .ok_or(GpuProblem::Resource("a shader"))?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    let compiled = gl
        .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false);
    if compiled {
        return Ok(shader);
    }
    let log = gl.get_shader_info_log(&shader).unwrap_or_default();
    gl.delete_shader(Some(&shader));
    Err(GpuProblem::Shader(log))
}

pub(crate) struct Program {
    program: WebGlProgram,
}

impl Program {
    pub(crate) fn new(gl: &Gl, vertex: &str, fragment: &str) -> Result<Self, GpuProblem> {
        let vertex_shader = compile(gl, Gl::VERTEX_SHADER, vertex)?;
        let fragment_shader = compile(gl, Gl::FRAGMENT_SHADER, fragment)?;
        let program = gl
            .create_program()
            .ok_or(GpuProblem::Resource("a shader program"))?;
        gl.attach_shader(&program, &vertex_shader);
        gl.attach_shader(&program, &fragment_shader);
        gl.link_program(&program);
        gl.delete_shader(Some(&vertex_shader));
        gl.delete_shader(Some(&fragment_shader));
        let linked = gl
            .get_program_parameter(&program, Gl::LINK_STATUS)
            .as_bool()
            .unwrap_or(false);
        if linked {
            return Ok(Self { program });
        }
        let log = gl.get_program_info_log(&program).unwrap_or_default();
        gl.delete_program(Some(&program));
        Err(GpuProblem::Link(log))
    }

    pub(crate) fn full_screen(gl: &Gl, fragment: &str) -> Result<Self, GpuProblem> {
        Self::new(gl, FULL_SCREEN_VERTEX_SHADER, fragment)
    }

    pub(crate) fn activate(&self, gl: &Gl) {
        gl.use_program(Some(&self.program));
    }

    pub(crate) fn release(&self, gl: &Gl) {
        gl.delete_program(Some(&self.program));
    }

    pub(crate) fn uniform(&self, gl: &Gl, name: &str) -> Option<WebGlUniformLocation> {
        gl.get_uniform_location(&self.program, name)
    }
}

pub(crate) fn draw_full_screen(gl: &Gl) {
    gl.draw_arrays(Gl::TRIANGLES, 0, FULL_SCREEN_TRIANGLE_VERTICES);
}

pub(crate) fn float_buffer(gl: &Gl, values: &[f32], usage: u32) -> Result<WebGlBuffer, GpuProblem> {
    let buffer = gl
        .create_buffer()
        .ok_or(GpuProblem::Resource("a vertex buffer"))?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &Float32Array::from(values), usage);
    Ok(buffer)
}

pub(crate) struct RenderTarget {
    pub framebuffer: WebGlFramebuffer,
    pub texture: WebGlTexture,
    pub width_pixels: i32,
    pub height_pixels: i32,
}

impl RenderTarget {
    pub(crate) fn new(gl: &Gl, width_pixels: i32, height_pixels: i32) -> Result<Self, GpuProblem> {
        let texture = gl
            .create_texture()
            .ok_or(GpuProblem::Resource("a render texture"))?;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
        gl.tex_storage_2d(
            Gl::TEXTURE_2D,
            1,
            Gl::RGBA8,
            width_pixels.max(1),
            height_pixels.max(1),
        );
        for (parameter, value) in [
            (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR),
            (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
            (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
            (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameteri(
                Gl::TEXTURE_2D,
                parameter,
                i32::try_from(value).unwrap_or_default(),
            );
        }
        let framebuffer = gl
            .create_framebuffer()
            .ok_or(GpuProblem::Resource("a framebuffer"))?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&framebuffer));
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::COLOR_ATTACHMENT0,
            Gl::TEXTURE_2D,
            Some(&texture),
            0,
        );
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        Ok(Self {
            framebuffer,
            texture,
            width_pixels: width_pixels.max(1),
            height_pixels: height_pixels.max(1),
        })
    }

    pub(crate) fn bind(&self, gl: &Gl) {
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.framebuffer));
        gl.viewport(0, 0, self.width_pixels, self.height_pixels);
    }

    pub(crate) fn release(&self, gl: &Gl) {
        gl.delete_framebuffer(Some(&self.framebuffer));
        gl.delete_texture(Some(&self.texture));
    }
}

pub(crate) fn bind_texture_unit(gl: &Gl, unit: u32, texture: &WebGlTexture) {
    gl.active_texture(Gl::TEXTURE0.saturating_add(unit));
    gl.bind_texture(Gl::TEXTURE_2D, Some(texture));
}
