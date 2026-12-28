//! Strict IBM Carbon v11 UI widgets (0px corners, 1px hairlines, 8px grid)
//! and backend-agnostic GPU-ready 2D Canvas display list.

pub mod aosp_icons;
pub mod canvas;
pub mod icons;
pub mod precision;
pub mod widgets;

pub use canvas::{Canvas, DrawCmd, TextAlign, TextureId};
pub use icons::{CarbonIcon, draw_icon};
pub use precision::{CarbonPieWidget, InlineQuickTile, NoniusScale};
pub use widgets::{
    ButtonVariant, CarbonButton, CarbonListRow, CarbonSlider, CarbonTag, CarbonTile, CarbonToggle,
    DotRadialMenu, DotRadialTarget, TagVariant,
};
