//! Helpers for rendering buffers and editors

use crate::{Color, PhysicalGlyph};
#[cfg(feature = "swash")]
use crate::{FontSystem, SwashCache};

/// Custom renderer for buffers and editors
pub trait Renderer {
    /// Render a pixel at x, y with the provided [`Color`].
    fn pixel(&mut self, x: i32, y: i32, color: Color) {
        self.rectangle(x, y, 1, 1, color);
    }

    /// Render a rectangle at x, y with size w, h and the provided [`Color`].
    fn rectangle(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color);
}

pub trait GlyphRenderer: Renderer {
    /// Render a [`PhysicalGlyph`] with the provided [`Color`].
    /// For performance, consider using [`SwashCache`].
    fn glyph(&mut self, physical_glyph: PhysicalGlyph, color: Color);
}

pub trait RendererCacheFontSystem {
    type Renderer: Renderer;

    #[must_use]
    fn as_renderer(&mut self) -> &mut Self::Renderer {
        self.get_all().2
    }

    #[must_use]
    fn get_all(&mut self) -> (&mut FontSystem, &mut SwashCache, &mut Self::Renderer);
}

impl<T: RendererCacheFontSystem> Renderer for T {
    fn rectangle(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color) {
        self.as_renderer().rectangle(x, y, w, h, color);
    }
}

impl<T: RendererCacheFontSystem> GlyphRenderer for T {
    fn glyph(&mut self, physical_glyph: PhysicalGlyph, color: Color) {
        let (font_system, swash_cache, renderer) = self.get_all();

        swash_cache.with_pixels(
            font_system,
            physical_glyph.cache_key,
            color,
            |x, y, pixel_color| {
                renderer.pixel(
                    physical_glyph.x + x,
                    physical_glyph.y + y,
                    pixel_color,
                );
            },
        );
    }
}

impl<T: Renderer> RendererCacheFontSystem for (&mut FontSystem, &mut SwashCache, &mut T) {
    type Renderer = T;

    fn get_all(&mut self) -> (&mut FontSystem, &mut SwashCache, &mut Self::Renderer) {
        let (font_system, swash_cache, renderer) = self;
        (font_system, swash_cache, renderer)
    }
}

/// Helper to migrate from old renderer
//TODO: remove in future version
#[cfg(feature = "swash")]
#[derive(Debug)]
pub struct LegacyRenderer<F: FnMut(i32, i32, u32, u32, Color)> {
    pub callback: F,
}

#[cfg(feature = "swash")]
impl<F: FnMut(i32, i32, u32, u32, Color)> Renderer for LegacyRenderer<F> {
    fn rectangle(&mut self, x: i32, y: i32, w: u32, h: u32, color: Color) {
        (self.callback)(x, y, w, h, color);
    }
}
