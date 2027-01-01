use macroquad::prelude::*;

pub use iso::scene_order::{ground_key, scene_key};
pub use iso_engine::presentation::Focus;
pub use iso_engine::sprites::*;

/// The largest side, in pixels, of a texture the GPU in use accepts.
pub fn max_texture_size() -> u32 {
    let mut size = 0;
    unsafe { miniquad::gl::glGetIntegerv(miniquad::gl::GL_MAX_TEXTURE_SIZE, &mut size) };
    size.max(0) as u32
}

/// An empty texture `width` by `height` pixels, filtered like every sprite texture, to upload pages into.
pub fn empty_texture(width: u32, height: u32) -> Texture2D {
    let texture = Texture2D::from_rgba8(1, 1, &[0; 4]);
    let context = unsafe { get_internal_gl() }.quad_context;
    context.texture_resize(texture.raw_miniquad_id(), width, height, None);
    texture
}

/// The asset that is nothing but opaque white, for drawing flat colour out of the shared atlas.
pub const WHITE_PATCH: &str = SpriteConfig::DEFAULT.white_patch;

#[cfg(test)]
#[path = "sprites.test.rs"]
mod tests;
