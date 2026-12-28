//! Stock Pixel Android 17 Homescreen (`02_homescreen.png` / `02_homescreen.xml`).
//!
//! IMPORTANT: Never emit a `BackdropBlurRegion` here so overlays (App Drawer,
//! Open Folder, Notification Shade / QS) can cleanly blur the full Homescreen scene.

use dios_ipc::{HomescreenItemKind, SystemState};
use dios_tokens::{FontFace, LauncherGeometry, M3ColorScheme, Palette, Rect, truncate_to_width};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::icons::{draw_adaptive_app_icon, draw_folder_preview_icon, draw_qsb_pill};
use super::{LauncherPalette, LauncherState, launcher_scale};
use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

pub fn render_homescreen(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    launcher: &LauncherState,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    let vp = metrics.viewport;
    let (sx, sy) = launcher_scale(vp);
    let lp = LauncherPalette::from_scheme(scheme);

    let side_margin = 20.0 * sx;
    let cell_w = LauncherGeometry::WORKSPACE_CELL_WIDTH_DP * sx;
    let cell_h = 102.0 * sy;
    let col_step = if LauncherGeometry::WORKSPACE_COLUMNS > 1 {
        (vp.w - side_margin * 2.0 - cell_w) / (LauncherGeometry::WORKSPACE_COLUMNS - 1) as f32
    } else {
        cell_w
    };
    let base_icon = if vp.w >= 406.0 { 56.0 } else { 54.0 };
    let icon_sz = (base_icon * sx.min(sy).min(1.22)).max(44.0);
    let dock_icon_sz = icon_sz;

    if !launcher.show_legacy_homescreen_widgets {
        // Clean OS Homescreen: calm wallpaper, 41.14dp statusbar, real app grid, dock & 4dp home pill.
        let grid_top = vp.y + 72.0 * sy;
        let dock_y = vp.y + vp.h - 24.0 - 82.0 * sy;
        let has_page1 = state.launcher.workspace_items.iter().any(|i| i.page == 1);
        let page_offset_x = -launcher.page_spring.value * vp.w;

        canvas.push_clip(Rect::new(
            vp.x,
            grid_top - 8.0,
            vp.w,
            (dock_y - grid_top - 8.0).max(120.0),
        ));

        let p0_x = vp.x + page_offset_x;
        if p0_x + vp.w > -4.0 && p0_x < vp.w + 4.0 {
            if state.launcher.workspace_items.is_empty() {
                // Auto-derive a clean 4-column Page 0 grid from non-hotseat installed apps.
                let mut sorted_idx = 0usize;
                for (app_idx, app) in state.apps.iter().enumerate() {
                    if state.launcher.hotseat_apps.contains(&app.package) {
                        continue;
                    }
                    if sorted_idx >= 16 {
                        break;
                    }
                    let col = sorted_idx % 4;
                    let row = sorted_idx / 4;
                    let x = p0_x + side_margin + col as f32 * col_step;
                    let y = grid_top + row as f32 * (cell_h + 12.0 * sy);
                    let cell = Rect::new(x, y, cell_w, cell_h);
                    let icon_r =
                        Rect::new(x + (cell_w - icon_sz) * 0.5, y + 6.0 * sy, icon_sz, icon_sz);
                    let label_r =
                        Rect::new(x - 6.0, y + 6.0 * sy + icon_sz + 8.0, cell_w + 12.0, 20.0);
                    draw_adaptive_app_icon(
                        canvas,
                        icon_r,
                        app,
                        &launcher.app_icon_textures,
                        scheme,
                    );
                    let txt =
                        truncate_to_width(&app.label, FontFace::PlexSansRegular, 12.5, label_r.w);
                    draw_shadowed_label(canvas, label_r, &txt, &lp);
                    hits.push(HitRegion {
                        rect: cell,
                        action: HitAction::LaunchAppIndex(app_idx),
                    });
                    sorted_idx += 1;
                }
            } else {
                render_clean_workspace_items(
                    canvas,
                    0,
                    p0_x,
                    grid_top,
                    side_margin,
                    col_step,
                    cell_w,
                    cell_h,
                    icon_sz,
                    sy,
                    state,
                    launcher,
                    &lp,
                    scheme,
                    hits,
                );
            }
        }

        if has_page1 {
            let p1_x = vp.x + vp.w + page_offset_x;
            if p1_x + vp.w > -4.0 && p1_x < vp.w + 4.0 {
                render_clean_workspace_items(
                    canvas,
                    1,
                    p1_x,
                    grid_top,
                    side_margin,
                    col_step,
                    cell_w,
                    cell_h,
                    icon_sz,
                    sy,
                    state,
                    launcher,
                    &lp,
                    scheme,
                    hits,
                );
            }
        }
        canvas.pop_clip();

        if has_page1 {
            let indicator_cy = dock_y - 16.0;
            let active_dot_color = lp.wallpaper_fg.with_alpha(230);
            let inactive_dot_color = lp.wallpaper_fg.with_alpha(95);
            let p_t = launcher.page_spring.value.clamp(0.0, 1.0);
            let dot_gap = 12.0;
            let d0_x = vp.x + vp.w * 0.5 - dot_gap * 0.5;
            let d1_x = vp.x + vp.w * 0.5 + dot_gap * 0.5;
            canvas.fill_circle(
                d0_x,
                indicator_cy,
                3.0 + (1.0 - p_t) * 1.2,
                inactive_dot_color.lerp(active_dot_color, 1.0 - p_t),
            );
            canvas.fill_circle(
                d1_x,
                indicator_cy,
                3.0 + p_t * 1.2,
                inactive_dot_color.lerp(active_dot_color, p_t),
            );
            hits.push(HitRegion {
                rect: Rect::new(d0_x - 16.0, indicator_cy - 12.0, 28.0, 24.0),
                action: HitAction::SwitchWorkspacePage(0),
            });
            hits.push(HitRegion {
                rect: Rect::new(d1_x - 12.0, indicator_cy - 12.0, 28.0, 24.0),
                action: HitAction::SwitchWorkspacePage(1),
            });
        }

        // Clean 4-icon Hotseat dock anchored neatly above the 24dp gesture bar
        let hotseat_cell_w = cell_w;
        let hotseat_x0 = vp.x + side_margin;
        let hotseat_step = col_step;
        for (i, pkg) in state.launcher.hotseat_apps.iter().take(4).enumerate() {
            let cell_x = hotseat_x0 + i as f32 * hotseat_step;
            let icon_rect = Rect::new(
                cell_x + (hotseat_cell_w - dock_icon_sz) * 0.5,
                dock_y + (70.0 * sy - dock_icon_sz) * 0.5,
                dock_icon_sz,
                dock_icon_sz,
            );
            if let Some(app) = state.apps.iter().find(|a| &a.package == pkg) {
                draw_adaptive_app_icon(canvas, icon_rect, app, &launcher.app_icon_textures, scheme);
                hits.push(HitRegion {
                    rect: Rect::new(cell_x, dock_y, hotseat_cell_w, 72.0 * sy),
                    action: HitAction::LaunchHotseatIndex(i),
                });
            }
        }
        return;
    }

    // Legacy Pixel 17 reference widget layout (default OFF; enabled via `show_legacy_homescreen_widgets`)
    // At a Glance (Smartspace: 19.0, 52.2, 373.3×93.3dp in 02_homescreen.xml)
    let date_x = vp.x + 26.3 * sx;
    let date_y = vp.y + 84.0 * sy;
    let date_w = (vp.w - 52.0 * sx).max(120.0);
    // Drop shadow for wallpaper legibility
    canvas.draw_text(
        Rect::new(date_x + 0.5, date_y + 1.2, date_w, 28.0 * sy),
        &state.date_label,
        FontFace::PlexSansMedium,
        (20.0 * sx.min(1.25)).max(16.0),
        lp.wallpaper_shadow,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(date_x, date_y, date_w, 28.0 * sy),
        &state.date_label,
        FontFace::PlexSansMedium,
        (20.0 * sx.min(1.25)).max(16.0),
        lp.wallpaper_fg,
        TextAlign::Left,
    );
    if let Some(sub) = &state.launcher.at_a_glance_subtitle {
        canvas.draw_text(
            Rect::new(date_x, date_y + 26.0 * sy, date_w, 20.0 * sy),
            truncate_to_width(sub, FontFace::PlexSansRegular, 13.5, date_w),
            FontFace::PlexSansRegular,
            13.5,
            lp.wallpaper_fg.with_alpha(228),
            TextAlign::Left,
        );
    }

    // Horizontally paged workspace area
    let page_offset_x = -launcher.page_spring.value * vp.w;

    canvas.push_clip(Rect::new(vp.x, vp.y + 132.0 * sy, vp.w, 546.0 * sy));

    // Page 0: Weather Widget + Row 4 apps/folders (exact bounds from 02_homescreen.xml)
    let p0_x = vp.x + page_offset_x;
    if p0_x + vp.w > -4.0 && p0_x < vp.w + 4.0 {
        render_weather_widget(
            canvas,
            Rect::new(
                p0_x + side_margin,
                vp.y + 365.0 * sy,
                179.4 * sx,
                198.1 * sy,
            ),
            state,
            launcher,
            &lp,
            scheme,
            hits,
        );
        render_workspace_items_for_page(
            canvas,
            0,
            p0_x,
            vp.y,
            side_margin,
            col_step,
            cell_w,
            cell_h,
            icon_sz,
            sy,
            state,
            launcher,
            &lp,
            scheme,
            hits,
        );
    }

    // Page 1: Secondary workspace items
    let p1_x = vp.x + vp.w + page_offset_x;
    if p1_x + vp.w > -4.0 && p1_x < vp.w + 4.0 {
        render_workspace_items_for_page(
            canvas,
            1,
            p1_x,
            vp.y,
            side_margin,
            col_step,
            cell_w,
            cell_h,
            icon_sz,
            sy,
            state,
            launcher,
            &lp,
            scheme,
            hits,
        );
    }

    canvas.pop_clip();

    // Page Indicator Dots (y=678.9dp, h=24dp)
    let indicator_cy = vp.y + 690.9 * sy;
    let active_dot_color = lp.wallpaper_fg.with_alpha(230);
    let inactive_dot_color = lp.wallpaper_fg.with_alpha(95);
    let p_t = launcher.page_spring.value.clamp(0.0, 1.0);
    let dot_gap = 12.0;
    let d0_x = vp.x + vp.w * 0.5 - dot_gap * 0.5;
    let d1_x = vp.x + vp.w * 0.5 + dot_gap * 0.5;
    canvas.fill_circle(
        d0_x,
        indicator_cy,
        3.2 + (1.0 - p_t) * 1.4,
        inactive_dot_color.lerp(active_dot_color, 1.0 - p_t),
    );
    canvas.fill_circle(
        d1_x,
        indicator_cy,
        3.2 + p_t * 1.4,
        inactive_dot_color.lerp(active_dot_color, p_t),
    );
    hits.push(HitRegion {
        rect: Rect::new(d0_x - 16.0, indicator_cy - 12.0, 28.0, 24.0),
        action: HitAction::SwitchWorkspacePage(0),
    });
    hits.push(HitRegion {
        rect: Rect::new(d1_x - 12.0, indicator_cy - 12.0, 28.0, 24.0),
        action: HitAction::SwitchWorkspacePage(1),
    });

    // Hotseat dock (4 icon-only slots matching 02_homescreen.xml: y=702.9dp)
    let hotseat_y = vp.y + 706.5 * sy;
    let hotseat_cell_w = 65.9 * sx;
    let hotseat_x0 = vp.x + 27.0 * sx;
    let hotseat_step = (vp.w - 54.0 * sx - hotseat_cell_w) / 3.0;
    let dock_icon_sz = (58.0 * sx.min(sy).min(1.25)).max(44.0);

    for (i, pkg) in state.launcher.hotseat_apps.iter().take(4).enumerate() {
        let cell_x = hotseat_x0 + i as f32 * hotseat_step;
        let icon_rect = Rect::new(
            cell_x + (hotseat_cell_w - dock_icon_sz) * 0.5,
            hotseat_y + (66.0 * sy - dock_icon_sz) * 0.5,
            dock_icon_sz,
            dock_icon_sz,
        );
        if let Some(app) = state.apps.iter().find(|a| &a.package == pkg) {
            draw_adaptive_app_icon(canvas, icon_rect, app, &launcher.app_icon_textures, scheme);
            hits.push(HitRegion {
                rect: Rect::new(cell_x, hotseat_y, hotseat_cell_w, 72.0 * sy),
                action: HitAction::LaunchHotseatIndex(i),
            });
        }
    }

    // Pixel Search Pill (QSB: 352×48dp centered at y=793.9dp per 02_homescreen.xml)
    let qsb_w = (LauncherGeometry::QSB_WIDTH_DP * sx).min(vp.w - 32.0);
    let qsb_h = (LauncherGeometry::QSB_DEFAULT_HEIGHT_DP * sy).clamp(44.0, 56.0);
    let qsb_rect = Rect::new(vp.x + (vp.w - qsb_w) * 0.5, vp.y + 793.9 * sy, qsb_w, qsb_h);
    draw_qsb_pill(
        canvas,
        qsb_rect,
        "",
        "",
        true,
        lp.qsb_bg,
        &lp,
        HitAction::OpenDrawerSearch,
        None,
        hits,
    );
}

#[allow(clippy::too_many_arguments)]
fn render_clean_workspace_items(
    canvas: &mut Canvas,
    page: u8,
    origin_x: f32,
    grid_top: f32,
    side_margin: f32,
    col_step: f32,
    cell_w: f32,
    cell_h: f32,
    icon_sz: f32,
    sy: f32,
    state: &SystemState,
    launcher: &LauncherState,
    lp: &LauncherPalette,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    let items: Vec<(usize, &dios_ipc::HomescreenItem)> = state
        .launcher
        .workspace_items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.page == page)
        .collect();
    if items.is_empty() {
        return;
    }

    // Keep clean top-down Launcher3 rhythm (no empty vertical gaps left by removed widgets).
    let max_row = items.iter().map(|(_, i)| i.row).max().unwrap_or(0);
    let compact_single_row = max_row == 4 && items.iter().all(|(_, i)| i.row == 4);

    for (idx, item) in items {
        let col = (item.col as usize).min(3);
        let row = if compact_single_row {
            0
        } else {
            (item.row as usize).min(4)
        };
        let x = origin_x + side_margin + col as f32 * col_step;
        let y = grid_top + row as f32 * (cell_h + 12.0 * sy);
        let cell = Rect::new(x, y, cell_w, cell_h);
        let icon_r = Rect::new(x + (cell_w - icon_sz) * 0.5, y + 6.0 * sy, icon_sz, icon_sz);
        let label_r = Rect::new(x - 6.0, y + 6.0 * sy + icon_sz + 8.0, cell_w + 12.0, 20.0);

        match &item.kind {
            HomescreenItemKind::App(pkg) => {
                if let Some(app) = state.apps.iter().find(|a| &a.package == pkg) {
                    draw_adaptive_app_icon(
                        canvas,
                        icon_r,
                        app,
                        &launcher.app_icon_textures,
                        scheme,
                    );
                    let txt =
                        truncate_to_width(&app.label, FontFace::PlexSansRegular, 12.5, label_r.w);
                    draw_shadowed_label(canvas, label_r, &txt, lp);
                    if page as usize == launcher.page {
                        hits.push(HitRegion {
                            rect: cell,
                            action: HitAction::LaunchWorkspaceApp(idx),
                        });
                    }
                }
            }
            HomescreenItemKind::Folder(folder_id) => {
                if let Some(folder) = state.launcher.folders.iter().find(|f| &f.id == folder_id) {
                    let is_opening = launcher.open_folder_id.as_deref() == Some(folder_id.as_str())
                        && launcher.folder_open_spring.value > 0.25;
                    if !is_opening {
                        draw_folder_preview_icon(
                            canvas,
                            icon_r,
                            folder,
                            state,
                            &launcher.app_icon_textures,
                            lp,
                            scheme,
                        );
                    }
                    let txt = truncate_to_width(
                        &folder.title,
                        FontFace::PlexSansRegular,
                        12.5,
                        label_r.w,
                    );
                    draw_shadowed_label(canvas, label_r, &txt, lp);
                    if page as usize == launcher.page {
                        hits.push(HitRegion {
                            rect: cell,
                            action: HitAction::OpenFolderIndex(idx),
                        });
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_workspace_items_for_page(
    canvas: &mut Canvas,
    page: u8,
    origin_x: f32,
    vp_y: f32,
    side_margin: f32,
    col_step: f32,
    cell_w: f32,
    cell_h: f32,
    icon_sz: f32,
    sy: f32,
    state: &SystemState,
    launcher: &LauncherState,
    lp: &LauncherPalette,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    let row4_y = vp_y + 573.7 * sy;
    for (idx, item) in state.launcher.workspace_items.iter().enumerate() {
        if item.page != page {
            continue;
        }
        let col = (item.col as usize).min(3);
        let x = origin_x + side_margin + col as f32 * col_step;
        let y = if item.row == 4 {
            row4_y
        } else {
            vp_y + 168.0 * sy + item.row as f32 * (cell_h + 12.0 * sy)
        };
        let cell = Rect::new(x, y, cell_w, cell_h);
        let icon_r = Rect::new(x + (cell_w - icon_sz) * 0.5, y + 4.0 * sy, icon_sz, icon_sz);
        let label_r = Rect::new(
            x - 6.0,
            y + 4.0 * sy + icon_sz + 4.0 * sy,
            cell_w + 12.0,
            20.0,
        );

        match &item.kind {
            HomescreenItemKind::App(pkg) => {
                if let Some(app) = state.apps.iter().find(|a| &a.package == pkg) {
                    draw_adaptive_app_icon(
                        canvas,
                        icon_r,
                        app,
                        &launcher.app_icon_textures,
                        scheme,
                    );
                    let txt =
                        truncate_to_width(&app.label, FontFace::PlexSansRegular, 12.5, label_r.w);
                    draw_shadowed_label(canvas, label_r, &txt, lp);
                    if page as usize == launcher.page {
                        hits.push(HitRegion {
                            rect: cell,
                            action: HitAction::LaunchWorkspaceApp(idx),
                        });
                    }
                }
            }
            HomescreenItemKind::Folder(folder_id) => {
                if let Some(folder) = state.launcher.folders.iter().find(|f| &f.id == folder_id) {
                    // Hide closed folder preview if open folder animation is active for it
                    let is_opening = launcher.open_folder_id.as_deref() == Some(folder_id.as_str())
                        && launcher.folder_open_spring.value > 0.25;
                    if !is_opening {
                        draw_folder_preview_icon(
                            canvas,
                            icon_r,
                            folder,
                            state,
                            &launcher.app_icon_textures,
                            lp,
                            scheme,
                        );
                    }
                    let txt = truncate_to_width(
                        &folder.title,
                        FontFace::PlexSansRegular,
                        12.5,
                        label_r.w,
                    );
                    draw_shadowed_label(canvas, label_r, &txt, lp);
                    if page as usize == launcher.page {
                        hits.push(HitRegion {
                            rect: cell,
                            action: HitAction::OpenFolderIndex(idx),
                        });
                    }
                }
            }
        }
    }
}

fn draw_shadowed_label(canvas: &mut Canvas, rect: Rect, text: &str, lp: &LauncherPalette) {
    canvas.draw_text(
        Rect::new(rect.x, rect.y + 1.0, rect.w, rect.h),
        text,
        FontFace::PlexSansRegular,
        12.5,
        lp.wallpaper_shadow,
        TextAlign::Center,
    );
    canvas.draw_text(
        rect,
        text,
        FontFace::PlexSansRegular,
        12.5,
        lp.wallpaper_fg,
        TextAlign::Center,
    );
}

fn render_weather_widget(
    canvas: &mut Canvas,
    rect: Rect,
    state: &SystemState,
    launcher: &LauncherState,
    lp: &LauncherPalette,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    let rad = 28.0_f32.min(rect.w * 0.2);
    canvas.fill_rounded_rect(rect, [rad; 4], lp.weather_card_bg);

    if let Some(weather) = &state.launcher.weather_label {
        canvas.draw_text(
            Rect::new(rect.x + 18.0, rect.y + 24.0, rect.w - 36.0, 22.0),
            "Weather",
            FontFace::PlexSansMedium,
            14.0,
            lp.weather_fg.with_alpha(200),
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(rect.x + 18.0, rect.y + 56.0, rect.w - 36.0, 56.0),
            truncate_to_width(weather, FontFace::PlexSansLight, 38.0, rect.w - 36.0),
            FontFace::PlexSansLight,
            38.0,
            lp.weather_fg,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(rect.x + 18.0, rect.y + rect.h - 42.0, rect.w - 36.0, 22.0),
            "Pixel Weather",
            FontFace::PlexSansRegular,
            12.5,
            lp.weather_icon,
            TextAlign::Left,
        );
    } else {
        // Exact match to 02_homescreen.png: LocationOff icon + label + primary Reload pill
        let isz = 24.0;
        draw_icon(
            canvas,
            CarbonIcon::LocationOff,
            rect.x + (rect.w - isz) * 0.5,
            rect.y + rect.h * 0.20,
            isz,
            lp.weather_icon,
        );
        canvas.draw_text(
            Rect::new(rect.x + 12.0, rect.y + rect.h * 0.365, rect.w - 24.0, 22.0),
            "Location unavailable",
            FontFace::PlexSansRegular,
            13.2,
            lp.weather_fg,
            TextAlign::Center,
        );

        let pill_w = 122.0_f32.min(rect.w - 34.0);
        let pill_h = 48.0;
        let pill = Rect::new(
            rect.x + (rect.w - pill_w) * 0.5,
            rect.y + rect.h * 0.555,
            pill_w,
            pill_h,
        );
        canvas.fill_rounded_rect(pill, [pill_h * 0.5; 4], scheme.primary);
        let content_x = pill.x + (pill.w - 72.0) * 0.5;
        let r_cx = content_x + 7.0;
        let r_cy = pill.y + pill.h * 0.5;
        let r_rad = 6.2;
        canvas.stroke_circle(r_cx, r_cy, r_rad, 1.7, scheme.on_primary);
        // Clean open gap + arrowhead matching Material 3 Refresh icon
        canvas.fill_rect(
            Rect::new(r_cx + 1.5, r_cy - r_rad - 2.0, r_rad + 2.0, r_rad + 1.0),
            scheme.primary,
        );
        canvas.stroke_polyline(
            &[
                (r_cx + 1.5, r_cy - r_rad - 1.5),
                (r_cx + 5.2, r_cy - 1.2),
                (r_cx + 1.0, r_cy - 1.2),
            ],
            false,
            1.6,
            scheme.on_primary,
        );
        canvas.draw_text(
            Rect::new(content_x + 21.0, pill.y, 66.0, pill.h),
            if launcher.weather_reloading {
                "..."
            } else {
                "Reload"
            },
            FontFace::PlexSansMedium,
            14.0,
            scheme.on_primary,
            TextAlign::Left,
        );
        hits.push(HitRegion {
            rect: pill,
            action: HitAction::ReloadWeather,
        });
    }
}
