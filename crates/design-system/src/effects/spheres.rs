use leptos::html::Canvas;
use leptos::prelude::*;

use super::tone::Rgb;

pub const NIGHT_BACKGROUND: Rgb = Rgb::new(20, 20, 24);
pub const ELECTRIC_BLUE: Rgb = Rgb::new(46, 112, 255);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Glow {
    #[default]
    Bloom,
    Flat,
}

#[component]
pub fn GlowingSpheres(
    #[prop(default = NIGHT_BACKGROUND)] background: Rgb,
    #[prop(default = ELECTRIC_BLUE)] light: Rgb,
    #[prop(optional)] glow: Glow,
) -> impl IntoView {
    let canvas: NodeRef<Canvas> = NodeRef::new();
    #[cfg(feature = "hydrate")]
    scene::start(canvas, background, light, glow);
    #[cfg(not(feature = "hydrate"))]
    let _ = (light, glow);
    view! {
        <canvas
            node_ref=canvas
            aria-hidden="true"
            class="block absolute inset-0 size-full"
            style=format!("background: {}", background.css())
        ></canvas>
    }
}

#[cfg(feature = "hydrate")]
mod scene {
    use std::rc::Rc;

    use js_sys::{Float32Array, Uint16Array};
    use leptos::html::Canvas;
    use leptos::prelude::NodeRef;
    use leptos::web_sys::{
        WebGl2RenderingContext as Gl, WebGlBuffer, WebGlUniformLocation, WebGlVertexArrayObject,
    };

    use super::super::bloom::{Bloom, BloomSettings};
    use super::super::cluster::{Body, Cluster};
    use super::super::gpu::{float_buffer, GpuProblem, Program};
    use super::super::mesh::unit_sphere;
    use super::super::space::Camera;
    use super::super::surface::{boxed, run, Frame, Scene};
    use super::super::tone::Rgb;
    use super::Glow;

    const SPHERE_RINGS: u16 = 24;
    const SPHERE_SEGMENTS: u16 = 36;
    const FLOATS_PER_INSTANCE: usize = 5;
    const BYTES_PER_FLOAT: i32 = 4;
    const INSTANCE_STRIDE_BYTES: i32 = 20;
    const RADIUS_OFFSET_BYTES: i32 = 12;
    const EMISSION_OFFSET_BYTES: i32 = 16;
    const POSITION_LOCATION: u32 = 0;
    const OFFSET_LOCATION: u32 = 1;
    const RADIUS_LOCATION: u32 = 2;
    const EMISSION_LOCATION: u32 = 3;
    const CAMERA_DISTANCE: f32 = 32.0;
    const FIELD_OF_VIEW_RADIANS: f32 = 0.8;
    const WARM_UP_FRAMES: u16 = 240;
    const WARM_UP_FRAME_SECONDS: f32 = 1.0 / 60.0;
    const BLOOM: BloomSettings = BloomSettings {
        threshold: 0.5,
        strength: 1.25,
    };

    const SPHERE_VERTEX_SHADER: &str = r"#version 300 es
layout(location = 0) in vec3 position;
layout(location = 1) in vec3 offset;
layout(location = 2) in float radius;
layout(location = 3) in float emission;
uniform mat4 view_projection;
out vec3 surface_normal;
out vec3 world;
out float glowing;
void main() {
    world = offset + position * radius;
    surface_normal = position;
    glowing = emission;
    gl_Position = view_projection * vec4(world, 1.0);
}
";

    const SPHERE_FRAGMENT_SHADER: &str = r"#version 300 es
precision highp float;
in vec3 surface_normal;
in vec3 world;
in float glowing;
out vec4 color;
uniform vec3 light_position;
uniform vec3 light_tone;
uniform vec3 background;
uniform vec3 camera;
void main() {
    vec3 normal = normalize(surface_normal);
    vec3 toward_camera = normalize(camera - world);
    vec3 to_light = light_position - world;
    float light_distance = length(to_light);
    vec3 toward_light = to_light / max(light_distance, 0.0001);
    float falloff = 9.0 / (1.0 + light_distance * light_distance * 0.35);
    float wrapped = clamp(dot(normal, toward_light) * 0.5 + 0.5, 0.0, 1.0);
    float facing = clamp(dot(normal, toward_camera), 0.0, 1.0);
    float rim = pow(1.0 - facing, 2.5);
    float glint = pow(clamp(dot(reflect(-toward_light, normal), toward_camera), 0.0, 1.0), 48.0);
    vec3 lit = light_tone * falloff * (wrapped * wrapped * 0.9 + rim * 0.6) + vec3(glint * falloff * 0.5);
    vec3 core = mix(light_tone, vec3(1.0), 0.55) * (1.6 + 1.4 * facing);
    lit = mix(lit, core, glowing);
    vec3 exposed = 1.0 - exp(-lit);
    color = vec4(background + exposed * (1.0 - background), 1.0);
}
";

    struct Uniforms {
        view_projection: Option<WebGlUniformLocation>,
        light_position: Option<WebGlUniformLocation>,
        light_tone: Option<WebGlUniformLocation>,
        background: Option<WebGlUniformLocation>,
        camera: Option<WebGlUniformLocation>,
    }

    struct Buffers {
        vertex_array: WebGlVertexArrayObject,
        positions: WebGlBuffer,
        instances: WebGlBuffer,
        indices: WebGlBuffer,
        index_count: i32,
    }

    struct SpheresScene {
        program: Program,
        uniforms: Uniforms,
        buffers: Buffers,
        instance_data: Vec<f32>,
        instance_upload: Float32Array,
        cluster: Cluster,
        camera: Camera,
        background: Rgb,
        light: Rgb,
        bloom: Option<Bloom>,
    }

    fn instance_attribute(gl: &Gl, location: u32, size: i32, offset_bytes: i32) {
        gl.enable_vertex_attrib_array(location);
        gl.vertex_attrib_pointer_with_i32(
            location,
            size,
            Gl::FLOAT,
            false,
            INSTANCE_STRIDE_BYTES,
            offset_bytes,
        );
        gl.vertex_attrib_divisor(location, 1);
    }

    fn buffers(gl: &Gl, instance_count: usize) -> Result<Buffers, GpuProblem> {
        let mesh = unit_sphere(SPHERE_RINGS, SPHERE_SEGMENTS);
        let vertex_array = gl
            .create_vertex_array()
            .ok_or(GpuProblem::Resource("a vertex array"))?;
        gl.bind_vertex_array(Some(&vertex_array));

        let positions = float_buffer(gl, &mesh.positions, Gl::STATIC_DRAW)?;
        gl.enable_vertex_attrib_array(POSITION_LOCATION);
        gl.vertex_attrib_pointer_with_i32(POSITION_LOCATION, 3, Gl::FLOAT, false, 0, 0);

        let instances = gl
            .create_buffer()
            .ok_or(GpuProblem::Resource("an instance buffer"))?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&instances));
        let instance_bytes = i32::try_from(instance_count.saturating_mul(FLOATS_PER_INSTANCE))
            .unwrap_or_default()
            .saturating_mul(BYTES_PER_FLOAT);
        gl.buffer_data_with_i32(Gl::ARRAY_BUFFER, instance_bytes, Gl::DYNAMIC_DRAW);
        instance_attribute(gl, OFFSET_LOCATION, 3, 0);
        instance_attribute(gl, RADIUS_LOCATION, 1, RADIUS_OFFSET_BYTES);
        instance_attribute(gl, EMISSION_LOCATION, 1, EMISSION_OFFSET_BYTES);

        let indices = gl
            .create_buffer()
            .ok_or(GpuProblem::Resource("an index buffer"))?;
        gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&indices));
        gl.buffer_data_with_array_buffer_view(
            Gl::ELEMENT_ARRAY_BUFFER,
            &Uint16Array::from(mesh.indices.as_slice()),
            Gl::STATIC_DRAW,
        );
        gl.bind_vertex_array(None);
        Ok(Buffers {
            vertex_array,
            positions,
            instances,
            indices,
            index_count: i32::try_from(mesh.indices.len()).unwrap_or_default(),
        })
    }

    fn idle_target(seconds: f32, half_width: f32, half_height: f32) -> [f32; 3] {
        [
            (seconds * 0.37).sin() * half_width * 0.35,
            (seconds * 0.53).sin() * half_height * 0.3,
            0.0,
        ]
    }

    impl SpheresScene {
        fn new(gl: &Gl, background: Rgb, light: Rgb, glow: Glow) -> Result<Self, GpuProblem> {
            let program = Program::new(gl, SPHERE_VERTEX_SHADER, SPHERE_FRAGMENT_SHADER)?;
            let uniforms = Uniforms {
                view_projection: program.uniform(gl, "view_projection"),
                light_position: program.uniform(gl, "light_position"),
                light_tone: program.uniform(gl, "light_tone"),
                background: program.uniform(gl, "background"),
                camera: program.uniform(gl, "camera"),
            };
            let mut cluster = Cluster::new();
            for frame in 0..WARM_UP_FRAMES {
                cluster.step(
                    [0.0; 3],
                    f32::from(frame) * WARM_UP_FRAME_SECONDS,
                    WARM_UP_FRAME_SECONDS,
                );
            }
            let instance_count = cluster.members().count().saturating_add(1);
            let instance_floats = instance_count.saturating_mul(FLOATS_PER_INSTANCE);
            let bloom = match glow {
                Glow::Bloom => Some(Bloom::new(gl, BLOOM)?),
                Glow::Flat => None,
            };
            Ok(Self {
                buffers: buffers(gl, instance_count)?,
                program,
                uniforms,
                instance_data: Vec::with_capacity(instance_floats),
                instance_upload: Float32Array::new_with_length(
                    u32::try_from(instance_floats).unwrap_or_default(),
                ),
                cluster,
                camera: Camera {
                    field_of_view_radians: FIELD_OF_VIEW_RADIANS,
                    distance: CAMERA_DISTANCE,
                },
                background,
                light,
                bloom,
            })
        }

        fn advance(&mut self, frame: &Frame) {
            if frame.still {
                return;
            }
            let (half_width, half_height) = self.camera.half_extent(frame.aspect());
            let target = frame.pointer.map_or_else(
                || idle_target(frame.seconds, half_width, half_height),
                |pointer| {
                    [
                        (pointer.across * 2.0 - 1.0) * half_width,
                        (1.0 - pointer.down * 2.0) * half_height,
                        0.0,
                    ]
                },
            );
            self.cluster
                .step(target, frame.seconds, frame.delta_seconds);
        }

        fn upload_instances(&mut self, gl: &Gl) -> i32 {
            let mut bodies: Vec<(Body, f32)> = self
                .cluster
                .members()
                .map(|body| (body, 0.0))
                .chain(std::iter::once((self.cluster.leader(), 1.0)))
                .collect();
            bodies.sort_by(|left, right| left.0.position[2].total_cmp(&right.0.position[2]));
            self.instance_data.clear();
            for (body, emission) in &bodies {
                self.instance_data.extend_from_slice(&[
                    body.position[0],
                    body.position[1],
                    body.position[2],
                    body.radius,
                    *emission,
                ]);
            }
            self.instance_upload.copy_from(&self.instance_data);
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.buffers.instances));
            gl.buffer_sub_data_with_i32_and_array_buffer_view(
                Gl::ARRAY_BUFFER,
                0,
                &self.instance_upload,
            );
            i32::try_from(bodies.len()).unwrap_or_default()
        }

        fn draw_spheres(&self, gl: &Gl, frame: &Frame, instance_count: i32) {
            let [red, green, blue] = self.background.unit();
            gl.clear_color(red, green, blue, 1.0);
            gl.clear(Gl::COLOR_BUFFER_BIT);
            gl.disable(Gl::DEPTH_TEST);
            gl.enable(Gl::CULL_FACE);
            gl.cull_face(Gl::BACK);
            self.program.activate(gl);
            let uniforms = &self.uniforms;
            gl.uniform_matrix4fv_with_f32_array(
                uniforms.view_projection.as_ref(),
                false,
                &self.camera.view_projection(frame.aspect()),
            );
            gl.uniform3fv_with_f32_array(
                uniforms.light_position.as_ref(),
                &self.cluster.leader().position,
            );
            gl.uniform3fv_with_f32_array(uniforms.light_tone.as_ref(), &self.light.unit());
            gl.uniform3fv_with_f32_array(uniforms.background.as_ref(), &self.background.unit());
            gl.uniform3fv_with_f32_array(uniforms.camera.as_ref(), &self.camera.position());
            gl.bind_vertex_array(Some(&self.buffers.vertex_array));
            gl.draw_elements_instanced_with_i32(
                Gl::TRIANGLES,
                self.buffers.index_count,
                Gl::UNSIGNED_SHORT,
                0,
                instance_count,
            );
            gl.bind_vertex_array(None);
            gl.disable(Gl::CULL_FACE);
        }
    }

    impl Scene for SpheresScene {
        fn draw(&mut self, gl: &Gl, frame: &Frame) -> Result<(), GpuProblem> {
            self.advance(frame);
            let instance_count = self.upload_instances(gl);
            if let Some(bloom) = self.bloom.as_mut() {
                bloom.begin(gl, frame)?;
            }
            self.draw_spheres(gl, frame, instance_count);
            if let Some(bloom) = &self.bloom {
                bloom.finish(gl, frame);
            }
            Ok(())
        }

        fn release(&mut self, gl: &Gl) {
            if let Some(bloom) = self.bloom.as_mut() {
                bloom.release(gl);
            }
            gl.delete_vertex_array(Some(&self.buffers.vertex_array));
            gl.delete_buffer(Some(&self.buffers.positions));
            gl.delete_buffer(Some(&self.buffers.instances));
            gl.delete_buffer(Some(&self.buffers.indices));
            self.program.release(gl);
        }
    }

    pub(super) fn start(canvas: NodeRef<Canvas>, background: Rgb, light: Rgb, glow: Glow) {
        run(
            canvas,
            Rc::new(move |gl: &Gl| SpheresScene::new(gl, background, light, glow).map(boxed)),
        );
    }
}
