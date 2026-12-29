//! Design tokens for DIOS: Pixel-17 Material 3 / Monet (Stufe 1), legacy IBM Carbon v11,
//! display/safe-area geometry, typography (`cosmic-text`), and motion presets.

pub mod color;
pub mod grid;
pub mod hct;
pub mod m3;
pub mod motion;
pub mod pixel17;
pub mod typography;

pub use color::{Palette, Rgba, ThemeId, ibm};
pub use grid::{
    ACCENT_RAIL_W, Breakpoint, CORNER_RADIUS, GRID_CELL_GAP, GRID_GUTTER, GRID_UNIT,
    HAIRLINE_WIDTH, Ibm2xGrid, Rect, SAFE_TOP_PUNCH_HOLE, SafeAreaInsets, ViewportClass,
    ViewportPreset, snap_to_grid,
};
pub use m3::{
    M3ColorScheme, MonetPreset, MonetSeed, MonetStyle, ScrimTokens, SurfaceEffects, WarmAmberSample,
};
pub use motion::{
    DURATION_DECONSTRUCT, DURATION_EXPRESSIVE, DURATION_FAST, DURATION_MODERATE,
    DURATION_PRODUCTIVE, MotionIntent, MotionMode,
};
pub use pixel17::{
    BlurTokens, CornerRadii, LauncherGeometry, M3ERadii, M3ESpace, NotificationGeometry,
    OverlayGeometry, Pixel17Display, Pixel17DisplayMode, QsGeometry, SettingsGeometry,
};
pub use typography::{
    FontFace, M3TypeScale, TypeScale, embedded_font_bytes, line_height, load_default_system_fonts,
    measure_text, truncate_to_width,
};
