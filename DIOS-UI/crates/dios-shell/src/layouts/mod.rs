//! Modular Shell Layout trait & adaptive Honeycomb-Systembar layout with safe-area insets.

use dios_tokens::{Breakpoint, Ibm2xGrid, Pixel17Display, Rect, SafeAreaInsets, ViewportPreset};
use serde::{Deserialize, Serialize};

use crate::ShellConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NavMode {
    TwoButtonHybrid,
    #[default]
    FullGesture,
}

impl NavMode {
    pub fn label(self) -> &'static str {
        match self {
            NavMode::TwoButtonHybrid => "2-Button Hybrid",
            NavMode::FullGesture => "Full Gestures",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            NavMode::TwoButtonHybrid => NavMode::FullGesture,
            NavMode::FullGesture => NavMode::TwoButtonHybrid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemBarKind {
    SplitTopStatusBottomNav,
    CombinedHoneycombBottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelAnchor {
    Top,
    BottomFloating,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutMetrics {
    pub viewport: Rect,
    pub safe_insets: SafeAreaInsets,
    pub grid: Ibm2xGrid,
    pub status_bar: Option<Rect>,
    pub nav_bar: Rect,
    pub content_area: Rect,
    pub panel_anchor: PanelAnchor,
    pub bar_kind: SystemBarKind,
    pub columns: usize,
    pub is_master_detail: bool,
}

pub trait ShellLayout {
    fn name(&self) -> &'static str;
    fn compute_metrics(&self, viewport: ViewportPreset, config: &ShellConfig) -> LayoutMetrics;
}

/// Adaptive Honeycomb layout with punch-hole safe-area protection (`top >= 44dp` on portrait phones).
#[derive(Debug, Clone, Copy, Default)]
pub struct HoneycombLayout;

impl ShellLayout for HoneycombLayout {
    fn name(&self) -> &'static str {
        "Honeycomb Adaptive"
    }

    fn compute_metrics(&self, viewport: ViewportPreset, config: &ShellConfig) -> LayoutMetrics {
        let (w, h) = if config.custom_logical_size.is_some() {
            config.effective_size()
        } else {
            let (vw, vh) = viewport.dimensions();
            (vw as f32, vh as f32)
        };
        let vp_rect = Rect::new(0.0, 0.0, w, h);
        let safe_insets = if config.nav_mode == NavMode::FullGesture
            && viewport == ViewportPreset::PhonePortrait
        {
            SafeAreaInsets::pixel17_gestural()
        } else {
            SafeAreaInsets::for_viewport(viewport)
        };
        let grid = Ibm2xGrid::compute(w, h);

        let is_expanded = Breakpoint::from_width(w) == Breakpoint::Expanded;
        let combined_bottom = match viewport {
            ViewportPreset::Tablet | ViewportPreset::PhoneLandscape => true,
            ViewportPreset::PhonePortrait => config.honeycomb_portrait_bottom,
        };

        if combined_bottom {
            let bar_h = match viewport {
                ViewportPreset::Tablet => 56.0,
                _ => 52.0,
            };
            let nav_bar = Rect::new(0.0, h - bar_h, w, bar_h);
            let content_area = Rect::new(
                safe_insets.left,
                safe_insets.top,
                (w - safe_insets.left - safe_insets.right).max(160.0),
                (h - safe_insets.top - bar_h).max(100.0),
            );
            LayoutMetrics {
                viewport: vp_rect,
                safe_insets,
                grid,
                status_bar: None,
                nav_bar,
                content_area,
                panel_anchor: PanelAnchor::BottomFloating,
                bar_kind: SystemBarKind::CombinedHoneycombBottom,
                columns: if is_expanded { 2 } else { 1 },
                is_master_detail: is_expanded,
            }
        } else {
            let status_h = Pixel17Display::STATUS_BAR_INSET_DP;
            let nav_h = if config.nav_mode == NavMode::FullGesture {
                Pixel17Display::NAV_BAR_HEIGHT_GESTURAL_DP
            } else {
                52.0
            };
            let status_bar = Rect::new(0.0, 0.0, w, status_h);
            let nav_bar = Rect::new(0.0, h - nav_h, w, nav_h);
            let content_area = Rect::new(0.0, status_h, w, (h - status_h - nav_h).max(100.0));
            LayoutMetrics {
                viewport: vp_rect,
                safe_insets,
                grid,
                status_bar: Some(status_bar),
                nav_bar,
                content_area,
                panel_anchor: PanelAnchor::Top,
                bar_kind: SystemBarKind::SplitTopStatusBottomNav,
                columns: 1,
                is_master_detail: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn honeycomb_layout_enforces_punch_hole_safe_area_and_adapts() {
        let layout = HoneycombLayout;

        let portrait_split = layout.compute_metrics(
            ViewportPreset::PhonePortrait,
            &ShellConfig {
                honeycomb_portrait_bottom: false,
                ..ShellConfig::default()
            },
        );
        assert_eq!(
            portrait_split.bar_kind,
            SystemBarKind::SplitTopStatusBottomNav
        );
        let sb = portrait_split.status_bar.expect("status bar");
        assert!(sb.h >= 40.0);
        assert!(portrait_split.content_area.y >= 40.0);
        assert_eq!(portrait_split.panel_anchor, PanelAnchor::Top);
        assert!(!portrait_split.is_master_detail);

        let portrait_bottom = layout.compute_metrics(
            ViewportPreset::PhonePortrait,
            &ShellConfig {
                honeycomb_portrait_bottom: true,
                ..ShellConfig::default()
            },
        );
        assert_eq!(
            portrait_bottom.bar_kind,
            SystemBarKind::CombinedHoneycombBottom
        );
        assert!(portrait_bottom.status_bar.is_none());
        assert!(portrait_bottom.content_area.y >= 40.0);
        assert_eq!(portrait_bottom.panel_anchor, PanelAnchor::BottomFloating);

        let landscape =
            layout.compute_metrics(ViewportPreset::PhoneLandscape, &ShellConfig::default());
        assert_eq!(landscape.bar_kind, SystemBarKind::CombinedHoneycombBottom);
        assert!(landscape.is_master_detail);
        assert_eq!(landscape.columns, 2);

        let tablet = layout.compute_metrics(ViewportPreset::Tablet, &ShellConfig::default());
        assert_eq!(tablet.bar_kind, SystemBarKind::CombinedHoneycombBottom);
        assert_eq!(tablet.nav_bar.h, 56.0);
        assert!(tablet.is_master_detail);
    }
}
