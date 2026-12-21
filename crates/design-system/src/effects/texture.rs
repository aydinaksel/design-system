use std::cell::Cell;
use std::rc::Rc;

use leptos::web_sys::{Event, HtmlImageElement, WebGl2RenderingContext as Gl, WebGlTexture};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use super::gpu::GpuProblem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Encoding {
    Colour,
    Data,
}

impl Encoding {
    const fn internal_format(self) -> u32 {
        match self {
            Self::Colour => Gl::SRGB8_ALPHA8,
            Self::Data => Gl::RGBA8,
        }
    }
}

pub(crate) struct ImageTexture {
    pub texture: WebGlTexture,
    loaded: Rc<Cell<bool>>,
    image: HtmlImageElement,
    _on_load: Closure<dyn FnMut(Event)>,
}

impl ImageTexture {
    pub(crate) fn load(gl: &Gl, address: &str, encoding: Encoding) -> Result<Self, GpuProblem> {
        let texture = gl
            .create_texture()
            .ok_or(GpuProblem::Resource("an image texture"))?;
        let image = HtmlImageElement::new().map_err(|problem| {
            leptos::logging::warn!("could not create an image: {problem:?}");
            GpuProblem::Resource("an image element")
        })?;
        let loaded = Rc::new(Cell::new(false));
        let uploading = (
            gl.clone(),
            texture.clone(),
            image.clone(),
            Rc::clone(&loaded),
        );
        let on_load = Closure::<dyn FnMut(Event)>::new(move |_event: Event| {
            let (gl, texture, image, loaded) = &uploading;
            upload(gl, texture, image, encoding);
            loaded.set(true);
        });
        image.set_onload(Some(on_load.as_ref().unchecked_ref()));
        image.set_src(address);
        Ok(Self {
            texture,
            loaded,
            image,
            _on_load: on_load,
        })
    }

    pub(crate) fn loaded(&self) -> bool {
        self.loaded.get()
    }

    pub(crate) fn release(&self, gl: &Gl) {
        self.image.set_onload(None);
        gl.delete_texture(Some(&self.texture));
    }
}

fn upload(gl: &Gl, texture: &WebGlTexture, image: &HtmlImageElement, encoding: Encoding) {
    gl.bind_texture(Gl::TEXTURE_2D, Some(texture));
    let uploaded = gl.tex_image_2d_with_u32_and_u32_and_html_image_element(
        Gl::TEXTURE_2D,
        0,
        i32::try_from(encoding.internal_format()).unwrap_or_default(),
        Gl::RGBA,
        Gl::UNSIGNED_BYTE,
        image,
    );
    if let Err(problem) = uploaded {
        leptos::logging::warn!("could not upload a texture: {problem:?}");
        return;
    }
    gl.generate_mipmap(Gl::TEXTURE_2D);
    for (parameter, value) in [
        (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_LINEAR),
        (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
        (Gl::TEXTURE_WRAP_S, Gl::REPEAT),
        (Gl::TEXTURE_WRAP_T, Gl::REPEAT),
    ] {
        gl.tex_parameteri(
            Gl::TEXTURE_2D,
            parameter,
            i32::try_from(value).unwrap_or_default(),
        );
    }
}

struct PanoramaLevel {
    image: HtmlImageElement,
    loaded: Rc<Cell<bool>>,
    _on_load: Closure<dyn FnMut(Event)>,
}

pub(crate) struct PanoramaTexture {
    pub texture: WebGlTexture,
    levels: Vec<PanoramaLevel>,
}

impl PanoramaTexture {
    pub(crate) fn load(gl: &Gl, addresses: &[String]) -> Result<Self, GpuProblem> {
        let texture = gl
            .create_texture()
            .ok_or(GpuProblem::Resource("a panorama texture"))?;
        let last_level = i32::try_from(addresses.len().saturating_sub(1)).unwrap_or_default();
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
        for (parameter, value) in [
            (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_LINEAR),
            (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
            (Gl::TEXTURE_WRAP_S, Gl::REPEAT),
            (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameteri(
                Gl::TEXTURE_2D,
                parameter,
                i32::try_from(value).unwrap_or_default(),
            );
        }
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_BASE_LEVEL, 0);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAX_LEVEL, last_level);
        let levels = addresses
            .iter()
            .zip(0..)
            .map(|(address, level)| load_level(gl, &texture, address, level))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { texture, levels })
    }

    pub(crate) fn loaded(&self) -> bool {
        self.levels.iter().all(|level| level.loaded.get())
    }

    pub(crate) fn release(&self, gl: &Gl) {
        for level in &self.levels {
            level.image.set_onload(None);
        }
        gl.delete_texture(Some(&self.texture));
    }
}

fn load_level(
    gl: &Gl,
    texture: &WebGlTexture,
    address: &str,
    level: i32,
) -> Result<PanoramaLevel, GpuProblem> {
    let image = HtmlImageElement::new().map_err(|problem| {
        leptos::logging::warn!("could not create an image: {problem:?}");
        GpuProblem::Resource("an image element")
    })?;
    let loaded = Rc::new(Cell::new(false));
    let uploading = (
        gl.clone(),
        texture.clone(),
        image.clone(),
        Rc::clone(&loaded),
    );
    let on_load = Closure::<dyn FnMut(Event)>::new(move |_event: Event| {
        let (gl, texture, image, loaded) = &uploading;
        loaded.set(upload_level(gl, texture, image, level));
    });
    image.set_onload(Some(on_load.as_ref().unchecked_ref()));
    image.set_src(address);
    Ok(PanoramaLevel {
        image,
        loaded,
        _on_load: on_load,
    })
}

fn upload_level(gl: &Gl, texture: &WebGlTexture, image: &HtmlImageElement, level: i32) -> bool {
    gl.bind_texture(Gl::TEXTURE_2D, Some(texture));
    gl.pixel_storei(
        Gl::UNPACK_COLORSPACE_CONVERSION_WEBGL,
        i32::try_from(Gl::NONE).unwrap_or_default(),
    );
    let uploaded = gl.tex_image_2d_with_u32_and_u32_and_html_image_element(
        Gl::TEXTURE_2D,
        level,
        i32::try_from(Gl::RGBA8).unwrap_or_default(),
        Gl::RGBA,
        Gl::UNSIGNED_BYTE,
        image,
    );
    gl.pixel_storei(
        Gl::UNPACK_COLORSPACE_CONVERSION_WEBGL,
        i32::try_from(Gl::BROWSER_DEFAULT_WEBGL).unwrap_or_default(),
    );
    if let Err(problem) = uploaded {
        leptos::logging::warn!("could not upload a panorama level: {problem:?}");
        return false;
    }
    true
}
