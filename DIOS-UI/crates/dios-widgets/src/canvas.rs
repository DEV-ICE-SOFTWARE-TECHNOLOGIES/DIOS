//! Backend-agnostic 2D Canvas display list with TileTransform support.

use dios_motion::TileTransform;
use dios_tokens::{FontFace, Rect, Rgba};

/// Opaque handle referencing a GPU-resident RGBA8 texture (wallpaper, app icon, task snapshot).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);

/// Horizontal text alignment inside a bounding box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// Active transform context for tile-deconstruction rendering.
#[derive(Debug, Clone, Copy)]
pub struct TransformScope {
    pub pivot: (f32, f32),
    pub transform: TileTransform,
}

/// Individual 2D GPU-renderable drawing command.
#[derive(Debug, Clone)]
pub enum DrawCmd {
    FillRect {
        rect: Rect,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    StrokeRect {
        rect: Rect,
        stroke_w: f32,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    FillCircle {
        cx: f32,
        cy: f32,
        radius: f32,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    StrokeCircle {
        cx: f32,
        cy: f32,
        radius: f32,
        stroke_w: f32,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    StrokeLine {
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        stroke_w: f32,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    FillRoundedRect {
        rect: Rect,
        /// Per-corner radii `[tl, tr, br, bl]` in logical dp.
        radii: [f32; 4],
        /// `0.0` = circular SDF corner, `1.0` = superellipse / squircle.
        squircle: f32,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    StrokeRoundedRect {
        rect: Rect,
        /// Per-corner radii `[tl, tr, br, bl]` in logical dp.
        radii: [f32; 4],
        /// `0.0` = circular SDF corner, `1.0` = superellipse / squircle.
        squircle: f32,
        stroke_w: f32,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    DrawImage {
        rect: Rect,
        texture: TextureId,
        uv_min: [f32; 2],
        uv_max: [f32; 2],
        radii: [f32; 4],
        tint: Rgba,
        scope: Option<TransformScope>,
    },
    DrawVectorIcon {
        rect: Rect,
        icon: crate::CarbonIcon,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    BackdropBlurRegion {
        rect: Rect,
        radii: [f32; 4],
        blur_radius_dp: f32,
        tint: Rgba,
        secondary_tint: Rgba,
        scope: Option<TransformScope>,
    },
    DrawText {
        rect: Rect,
        text: String,
        face: FontFace,
        size: f32,
        color: Rgba,
        align: TextAlign,
        scope: Option<TransformScope>,
    },
    FillRipple {
        rect: Rect,
        radii: [f32; 4],
        origin_local: [f32; 2],
        ripple_radius: f32,
        state_alpha: f32,
        color: Rgba,
        scope: Option<TransformScope>,
    },
    PushClip(Rect),
    PopClip,
}

/// Frame display list collected by `dios-widgets` and `dios-shell` and rendered by `dios-desktop` / Android.
#[derive(Debug, Clone, Default)]
pub struct Canvas {
    pub width: f32,
    pub height: f32,
    cmds: Vec<DrawCmd>,
    active_scope: Option<TransformScope>,
}

impl Canvas {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            cmds: Vec::with_capacity(256),
            active_scope: None,
        }
    }

    pub fn reset(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
        self.cmds.clear();
        self.active_scope = None;
    }

    pub fn commands(&self) -> &[DrawCmd] {
        &self.cmds
    }

    pub fn set_tile_transform(&mut self, pivot: (f32, f32), transform: TileTransform) {
        if transform == TileTransform::IDENTITY {
            self.active_scope = None;
        } else {
            self.active_scope = Some(TransformScope { pivot, transform });
        }
    }

    pub fn clear_tile_transform(&mut self) {
        self.active_scope = None;
    }

    fn apply_alpha(&self, color: Rgba) -> Rgba {
        if let Some(scope) = self.active_scope {
            color.with_alpha_f32(scope.transform.alpha)
        } else {
            color
        }
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Rgba) {
        let color = self.apply_alpha(color);
        if color.a == 0 || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::FillRect {
            rect,
            color,
            scope: self.active_scope,
        });
    }

    pub fn stroke_rect(&mut self, rect: Rect, stroke_w: f32, color: Rgba) {
        let color = self.apply_alpha(color);
        if color.a == 0 || rect.w <= 0.0 || rect.h <= 0.0 || stroke_w <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::StrokeRect {
            rect,
            stroke_w,
            color,
            scope: self.active_scope,
        });
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, radius: f32, color: Rgba) {
        let color = self.apply_alpha(color);
        if color.a == 0 || radius <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::FillCircle {
            cx,
            cy,
            radius,
            color,
            scope: self.active_scope,
        });
    }

    pub fn stroke_circle(&mut self, cx: f32, cy: f32, radius: f32, stroke_w: f32, color: Rgba) {
        let color = self.apply_alpha(color);
        if color.a == 0 || radius <= 0.0 || stroke_w <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::StrokeCircle {
            cx,
            cy,
            radius,
            stroke_w,
            color,
            scope: self.active_scope,
        });
    }

    pub fn stroke_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, stroke_w: f32, color: Rgba) {
        let color = self.apply_alpha(color);
        if color.a == 0 || stroke_w <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::StrokeLine {
            x0,
            y0,
            x1,
            y1,
            stroke_w,
            color,
            scope: self.active_scope,
        });
    }

    pub fn stroke_polyline(
        &mut self,
        pts: &[(f32, f32)],
        closed: bool,
        stroke_w: f32,
        color: Rgba,
    ) {
        for w in pts.windows(2) {
            self.stroke_line(w[0].0, w[0].1, w[1].0, w[1].1, stroke_w, color);
        }
        if closed && pts.len() >= 2 {
            let last = pts[pts.len() - 1];
            let first = pts[0];
            self.stroke_line(last.0, last.1, first.0, first.1, stroke_w, color);
        }
    }

    pub fn fill_rounded_rect(&mut self, rect: Rect, radii: [f32; 4], color: Rgba) {
        let color = self.apply_alpha(color);
        if color.a == 0 || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::FillRoundedRect {
            rect,
            radii,
            squircle: 0.0,
            color,
            scope: self.active_scope,
        });
    }

    pub fn fill_squircle(&mut self, rect: Rect, radius: f32, squircle: f32, color: Rgba) {
        let color = self.apply_alpha(color);
        if color.a == 0 || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::FillRoundedRect {
            rect,
            radii: [radius; 4],
            squircle: squircle.clamp(0.0, 1.0),
            color,
            scope: self.active_scope,
        });
    }

    pub fn fill_pill(&mut self, rect: Rect, color: Rgba) {
        let r = rect.w.min(rect.h) * 0.5;
        self.fill_rounded_rect(rect, [r; 4], color);
    }

    pub fn stroke_rounded_rect(&mut self, rect: Rect, radii: [f32; 4], stroke_w: f32, color: Rgba) {
        self.stroke_squircle(rect, radii, 0.0, stroke_w, color);
    }

    pub fn stroke_squircle(
        &mut self,
        rect: Rect,
        radii: [f32; 4],
        squircle: f32,
        stroke_w: f32,
        color: Rgba,
    ) {
        let color = self.apply_alpha(color);
        if color.a == 0 || rect.w <= 0.0 || rect.h <= 0.0 || stroke_w <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::StrokeRoundedRect {
            rect,
            radii,
            squircle: squircle.clamp(0.0, 1.0),
            stroke_w,
            color,
            scope: self.active_scope,
        });
    }

    pub fn draw_image(&mut self, rect: Rect, texture: TextureId, radii: [f32; 4], tint: Rgba) {
        self.draw_image_uv(rect, texture, [0.0, 0.0], [1.0, 1.0], radii, tint);
    }

    pub fn draw_image_uv(
        &mut self,
        rect: Rect,
        texture: TextureId,
        uv_min: [f32; 2],
        uv_max: [f32; 2],
        radii: [f32; 4],
        tint: Rgba,
    ) {
        let tint = self.apply_alpha(tint);
        if tint.a == 0 || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::DrawImage {
            rect,
            texture,
            uv_min,
            uv_max,
            radii,
            tint,
            scope: self.active_scope,
        });
    }

    pub fn draw_vector_icon(&mut self, rect: Rect, icon: crate::CarbonIcon, color: Rgba) {
        let color = self.apply_alpha(color);
        if color.a == 0 || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::DrawVectorIcon {
            rect,
            icon,
            color,
            scope: self.active_scope,
        });
    }

    pub fn backdrop_blur(&mut self, rect: Rect, radii: [f32; 4], blur_radius_dp: f32, tint: Rgba) {
        self.backdrop_blur_layered(
            rect,
            radii,
            blur_radius_dp,
            tint,
            Rgba::from_rgba(0, 0, 0, 0),
        );
    }

    pub fn backdrop_blur_layered(
        &mut self,
        rect: Rect,
        radii: [f32; 4],
        blur_radius_dp: f32,
        tint: Rgba,
        secondary_tint: Rgba,
    ) {
        if rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        let tint = self.apply_alpha(tint);
        let secondary_tint = self.apply_alpha(secondary_tint);
        self.cmds.push(DrawCmd::BackdropBlurRegion {
            rect,
            radii,
            blur_radius_dp: blur_radius_dp.max(0.0),
            tint,
            secondary_tint,
            scope: self.active_scope,
        });
    }

    pub fn draw_text(
        &mut self,
        rect: Rect,
        text: impl Into<String>,
        face: FontFace,
        size: f32,
        color: Rgba,
        align: TextAlign,
    ) {
        let color = self.apply_alpha(color);
        let text = text.into();
        if color.a == 0 || text.is_empty() {
            return;
        }
        self.cmds.push(DrawCmd::DrawText {
            rect,
            text,
            face,
            size,
            color,
            align,
            scope: self.active_scope,
        });
    }

    pub fn fill_ripple(
        &mut self,
        rect: Rect,
        radii: [f32; 4],
        origin_local: [f32; 2],
        ripple_radius: f32,
        state_alpha: f32,
        color: Rgba,
    ) {
        let color = self.apply_alpha(color);
        if color.a == 0 || rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }
        self.cmds.push(DrawCmd::FillRipple {
            rect,
            radii,
            origin_local,
            ripple_radius: ripple_radius.max(0.0),
            state_alpha: state_alpha.clamp(0.0, 1.0),
            color,
            scope: self.active_scope,
        });
    }

    pub fn push_clip(&mut self, rect: Rect) {
        self.cmds.push(DrawCmd::PushClip(rect));
    }

    pub fn pop_clip(&mut self) {
        self.cmds.push(DrawCmd::PopClip);
    }
}
