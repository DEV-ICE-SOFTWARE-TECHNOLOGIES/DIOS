//! IBM 2x Grid, 0px corner radius, 1px hairline constants, SafeAreaInsets, and viewport presets.

use serde::{Deserialize, Serialize};

/// Base IBM Carbon spatial mini-unit (8px).
pub const GRID_UNIT: f32 = 8.0;

/// IBM 2x Grid standard outer margin & column gutter (16dp).
pub const GRID_GUTTER: f32 = 16.0;

/// Flush AURA grid cell gap (1px hairline divider).
pub const GRID_CELL_GAP: f32 = 1.0;

/// Left vertical semantic accent rail width (3px).
pub const ACCENT_RAIL_W: f32 = 3.0;

/// Minimum top safe-area inset on punch-hole smartphones such as the Pixel 7 Pro (>= 40dp).
pub const SAFE_TOP_PUNCH_HOLE: f32 = 44.0;

/// Strict 0px corner radius across all DIOS Carbon surfaces.
pub const CORNER_RADIUS: f32 = 0.0;

/// Strict 1px hairline border width.
pub const HAIRLINE_WIDTH: f32 = 1.0;

/// Snap an arbitrary logical coordinate or dimension to the nearest 8px grid multiple.
pub fn snap_to_grid(v: f32) -> f32 {
    (v / GRID_UNIT).round() * GRID_UNIT
}

/// Safe-area insets in logical dp for display cutouts and hardware edges.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SafeAreaInsets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

impl SafeAreaInsets {
    /// Exact Stock Pixel 7 Pro (`cheetah`) Android 17 gestural safe-area insets.
    pub const fn pixel17_gestural() -> Self {
        Self {
            top: crate::pixel17::Pixel17Display::STATUS_BAR_INSET_DP,
            bottom: crate::pixel17::Pixel17Display::NAV_BAR_HEIGHT_GESTURAL_DP,
            left: 0.0,
            right: 0.0,
        }
    }

    pub fn for_viewport(viewport: ViewportPreset) -> Self {
        match viewport {
            ViewportPreset::PhonePortrait => Self {
                top: SAFE_TOP_PUNCH_HOLE,
                bottom: 0.0,
                left: 0.0,
                right: 0.0,
            },
            ViewportPreset::PhoneLandscape => Self {
                top: 0.0,
                bottom: 0.0,
                left: 40.0,
                right: 16.0,
            },
            ViewportPreset::Tablet => Self::default(),
        }
    }
}

/// Responsive layout breakpoint (`< 600dp` vs `>= 600dp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Breakpoint {
    Compact,
    Expanded,
}

impl Breakpoint {
    pub fn from_width(width: f32) -> Self {
        if width >= 600.0 {
            Self::Expanded
        } else {
            Self::Compact
        }
    }
}

/// Responsive IBM Carbon viewport classification covering all display shapes & orientations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewportClass {
    CompactPortrait,
    CompactLandscape,
    MediumFoldable,
    ExpandedTablet,
}

/// Computed IBM 2x Grid metrics for a logical viewport size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ibm2xGrid {
    pub viewport_class: ViewportClass,
    pub columns: usize,
    pub margin: f32,
    pub gutter: f32,
    pub split_detail: bool,
}

impl Ibm2xGrid {
    /// Compute pixel-per-dp ratio from physical pixel dimensions using AURA's canonical formula.
    pub fn dp_for_resolution(phys_w: u32, phys_h: u32) -> f32 {
        let w = phys_w.max(320) as f32;
        let h = phys_h.max(320) as f32;
        let short = w.min(h);
        if short >= 1500.0 && w.max(h) / short < 1.75 {
            (short / 760.0).clamp(1.25, 3.2)
        } else {
            (short / 412.0).clamp(0.85, 4.2)
        }
    }

    /// Compute IBM 2x Grid metrics from logical dimensions in dp.
    pub fn compute(width_dp: f32, height_dp: f32) -> Self {
        let viewport_class = if width_dp >= 960.0 && height_dp >= 540.0 {
            ViewportClass::ExpandedTablet
        } else if width_dp >= 580.0 && height_dp >= 480.0 {
            ViewportClass::MediumFoldable
        } else if width_dp > height_dp {
            ViewportClass::CompactLandscape
        } else {
            ViewportClass::CompactPortrait
        };

        let columns = if width_dp >= 760.0 {
            4
        } else if width_dp >= 520.0 {
            3
        } else {
            2
        };

        Self {
            viewport_class,
            columns,
            margin: GRID_GUTTER,
            gutter: GRID_GUTTER,
            split_detail: width_dp >= 600.0,
        }
    }

    /// Compute the bounding rectangle of a flush cell inside a grid container separated by `GRID_CELL_GAP`.
    pub fn flush_cell(container: Rect, cols: usize, index: usize, row_h: f32) -> Rect {
        let cols = cols.max(1);
        let col = index % cols;
        let row = index / cols;
        let cell_w = (container.w - GRID_CELL_GAP * (cols as f32 - 1.0)) / cols as f32;
        Rect::new(
            container.x + col as f32 * (cell_w + GRID_CELL_GAP),
            container.y + row as f32 * (row_h + GRID_CELL_GAP),
            cell_w,
            row_h,
        )
    }
}

/// Standard DIOS simulator and runtime viewport presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ViewportPreset {
    #[default]
    PhonePortrait,
    PhoneLandscape,
    Tablet,
}

impl ViewportPreset {
    pub const ALL: [ViewportPreset; 3] = [
        ViewportPreset::PhonePortrait,
        ViewportPreset::PhoneLandscape,
        ViewportPreset::Tablet,
    ];

    pub fn dimensions(self) -> (u32, u32) {
        match self {
            ViewportPreset::PhonePortrait => (390, 844),
            ViewportPreset::PhoneLandscape => (844, 390),
            ViewportPreset::Tablet => (1280, 800),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ViewportPreset::PhonePortrait => "Phone Portrait 390×844",
            ViewportPreset::PhoneLandscape => "Phone Landscape 844×390",
            ViewportPreset::Tablet => "Tablet 1280×800",
        }
    }

    pub fn breakpoint(self) -> Breakpoint {
        let (w, _) = self.dimensions();
        Breakpoint::from_width(w as f32)
    }

    pub fn is_landscape(self) -> bool {
        let (w, h) = self.dimensions();
        w > h
    }
}

/// Axis-aligned rectangle in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }

    pub fn inset(self, margin: f32) -> Self {
        Self {
            x: self.x + margin,
            y: self.y + margin,
            w: (self.w - margin * 2.0).max(0.0),
            h: (self.h - margin * 2.0).max(0.0),
        }
    }

    pub fn center(self) -> (f32, f32) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_snapping_and_safe_areas() {
        assert_eq!(CORNER_RADIUS, 0.0);
        assert_eq!(HAIRLINE_WIDTH, 1.0);
        assert_eq!(snap_to_grid(15.0), 16.0);
        assert_eq!(snap_to_grid(20.0), 24.0);
        assert!(SafeAreaInsets::for_viewport(ViewportPreset::PhonePortrait).top >= 40.0);

        let dp = Ibm2xGrid::dp_for_resolution(1440, 3120);
        let w_dp = 1440.0 / dp;
        assert!((w_dp - 412.0).abs() < 0.5);
        let grid = Ibm2xGrid::compute(w_dp, 3120.0 / dp);
        assert_eq!(grid.viewport_class, ViewportClass::CompactPortrait);
        assert_eq!(grid.columns, 2);
    }

    #[test]
    fn viewport_presets_and_breakpoints() {
        assert_eq!(ViewportPreset::PhonePortrait.dimensions(), (390, 844));
        assert_eq!(
            ViewportPreset::PhonePortrait.breakpoint(),
            Breakpoint::Compact
        );
        assert_eq!(ViewportPreset::PhoneLandscape.dimensions(), (844, 390));
        assert_eq!(
            ViewportPreset::PhoneLandscape.breakpoint(),
            Breakpoint::Expanded
        );
        assert_eq!(ViewportPreset::Tablet.dimensions(), (1280, 800));
        assert_eq!(ViewportPreset::Tablet.breakpoint(), Breakpoint::Expanded);
    }
}
