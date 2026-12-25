//! IBM Carbon v11 design tokens, IBM 2x Grid geometry, typography, and motion presets for DIOS.

pub mod color;
pub mod grid;
pub mod motion;
pub mod typography;

pub use color::{Palette, Rgba, ThemeId, ibm};
pub use grid::{
    ACCENT_RAIL_W, Breakpoint, CORNER_RADIUS, GRID_CELL_GAP, GRID_GUTTER, GRID_UNIT,
    HAIRLINE_WIDTH, Ibm2xGrid, Rect, SAFE_TOP_PUNCH_HOLE, SafeAreaInsets, ViewportClass,
    ViewportPreset, snap_to_grid,
};
pub use motion::{
    DURATION_DECONSTRUCT, DURATION_EXPRESSIVE, DURATION_FAST, DURATION_MODERATE,
    DURATION_PRODUCTIVE, MotionIntent, MotionMode,
};
pub use typography::{
    FontFace, TypeScale, embedded_font_bytes, line_height, measure_text, truncate_to_width,
};
