//! DIOS Desktop Simulator (`winit` + `wgpu` + `cosmic-text`) and headless Pixel-17 PNG exporter.

mod p0_showcase;
mod png_encode;

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use dios_ipc::{CredentialType, MockBackend, SystemBackend};
use dios_render::{
    DiosRenderer, generate_warm_amber_light_wallpaper, generate_warm_amber_wallpaper,
};
use dios_shell::{
    DiosShell, ShellConfig, ShellScreen,
    settings::{SettingsCategory, SettingsDomain},
};
use dios_tokens::{
    MotionMode, Pixel17Display, Pixel17DisplayMode, Rect, Rgba, ThemeId, ViewportPreset,
};
use dios_widgets::Canvas;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--smoke-test") {
        run_smoke_test();
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--render-dir") {
        let out_dir = args
            .get(pos + 1)
            .expect("--render-dir requires an output directory path");
        let mut width = 1440u32;
        let mut height = 3120u32;
        let mut theme = ThemeId::Gray100;
        let mut only_settings = false;
        let mut only_qs = false;
        let mut monet_seed: Option<Rgba> = None;
        let mut wallpaper_rgba_spec: Option<(String, u32, u32)> = None;
        let mut i = 1usize;
        while i < args.len() {
            match args[i].as_str() {
                "--render-dir" => i += 1,
                "--only-settings" => only_settings = true,
                "--only-qs" => only_qs = true,
                "--wallpaper-rgba" => {
                    let wp_path = args
                        .get(i + 1)
                        .expect("--wallpaper-rgba requires <path> <w> <h>")
                        .clone();
                    let wp_w: u32 = args
                        .get(i + 2)
                        .expect("--wallpaper-rgba requires width")
                        .parse()
                        .expect("valid wallpaper width");
                    let wp_h: u32 = args
                        .get(i + 3)
                        .expect("--wallpaper-rgba requires height")
                        .parse()
                        .expect("valid wallpaper height");
                    wallpaper_rgba_spec = Some((wp_path, wp_w, wp_h));
                    i += 3;
                }
                "--monet-seed" => {
                    i += 1;
                    let hex_str = args
                        .get(i)
                        .expect("--monet-seed requires RRGGBB hex value")
                        .trim_start_matches('#');
                    let rgb = u32::from_str_radix(hex_str, 16)
                        .expect("valid RRGGBB hex for --monet-seed");
                    monet_seed = Some(Rgba::from_rgb_hex(rgb));
                }
                "--preset" => {
                    i += 1;
                    let slug = args.get(i).expect("--preset requires value");
                    let mode = Pixel17DisplayMode::from_slug(slug)
                        .expect("valid preset (pixel17-fhd|pixel17-qhd)");
                    let (pw, ph) = mode.dimensions_px();
                    width = pw;
                    height = ph;
                }
                "--width" | "-w" => {
                    i += 1;
                    width = args
                        .get(i)
                        .expect("--width requires value")
                        .parse()
                        .expect("valid width");
                }
                "--height" | "-h" => {
                    i += 1;
                    height = args
                        .get(i)
                        .expect("--height requires value")
                        .parse()
                        .expect("valid height");
                }
                "--theme" | "-t" => {
                    i += 1;
                    let slug = args.get(i).expect("--theme requires value");
                    theme = ThemeId::from_slug(slug).expect("valid IBM theme (g100|g90|g10|white)");
                }
                _ => {}
            }
            i += 1;
        }
        run_headless_render_dir(
            Path::new(out_dir),
            width,
            height,
            theme,
            only_settings,
            only_qs,
            monet_seed,
            wallpaper_rgba_spec,
        );
        return;
    }

    let event_loop = EventLoop::new().expect("create winit event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = DesktopApp::new();
    event_loop.run_app(&mut app).expect("run winit event loop");
}

fn create_headless_device() -> (wgpu::Device, wgpu::Queue) {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .or_else(|| {
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: true,
        }))
    })
    .expect("wgpu adapter required for headless rendering");

    pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("dios_headless_device"),
            ..Default::default()
        },
        None,
    ))
    .expect("create wgpu device")
}

#[allow(clippy::too_many_arguments)]
fn run_headless_render_dir(
    out_dir: &Path,
    width: u32,
    height: u32,
    theme: ThemeId,
    only_settings: bool,
    only_qs: bool,
    monet_seed: Option<Rgba>,
    wallpaper_rgba_spec: Option<(String, u32, u32)>,
) {
    std::fs::create_dir_all(out_dir).expect("create render output directory");
    let (device, queue) = create_headless_device();

    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = DiosRenderer::new_with_queue(&device, &queue, format);
    let scale = Pixel17Display::scale_for_resolution(width, height);
    let logical_w = width as f32 / scale;
    let logical_h = height as f32 / scale;
    renderer.set_scale_factor(scale);
    renderer.set_target_size(width, height);

    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("render_dir_target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());

    let unpadded_bytes_per_row = width * 4;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let padded_bytes_per_row = unpadded_bytes_per_row.div_ceil(align) * align;
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("render_dir_staging"),
        size: (padded_bytes_per_row as u64) * (height as u64),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let render_to_png = |filename: &str,
                         renderer: &mut DiosRenderer,
                         shell: &mut DiosShell,
                         backend: &mut MockBackend| {
        let mut canvas = Canvas::new(logical_w, logical_h);
        for _ in 0..45 {
            shell.tick(1.0 / 60.0, backend);
        }
        shell.render(&mut canvas, backend);
        let bg_u = shell.aura_bg.to_uniforms(
            logical_w,
            logical_h,
            shell.palette(),
            shell.config.theme.is_dark(),
            shell.config.motion_mode,
        );
        renderer.render_frame(&device, &queue, &view, &bg_u, &canvas);

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("copy_png_encoder"),
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(std::iter::once(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        device.poll(wgpu::Maintain::Wait);
        rx.recv().expect("map recv").expect("map buffer");

        let mapped = slice.get_mapped_range();
        let mut rgba = Vec::with_capacity((unpadded_bytes_per_row * height) as usize);
        for row in 0..height as usize {
            let start = row * (padded_bytes_per_row as usize);
            let end = start + (unpadded_bytes_per_row as usize);
            rgba.extend_from_slice(&mapped[start..end]);
        }
        drop(mapped);
        staging.unmap();

        let dest = out_dir.join(filename);
        png_encode::save_rgba_png(&dest, width, height, &rgba).expect("write png");
        println!(
            "Rendered DIOS ({}x{}, scale={:.2}, theme={}) -> {}",
            width,
            height,
            scale,
            theme.label(),
            dest.display()
        );
    };

    let monet_preset_override = monet_seed.map(|rgb| {
        dios_tokens::MonetPreset::Seed(dios_tokens::MonetSeed::new(
            rgb,
            dios_tokens::MonetStyle::TonalSpot,
        ))
    });

    if only_settings {
        for (filename, is_dark, th, cat, open_sub, myron_touch) in [
            (
                "p5_settings_main_dark.png",
                true,
                ThemeId::Gray100,
                SettingsCategory::DisplayTouch,
                false,
                false,
            ),
            (
                "p5_settings_display_dark.png",
                true,
                ThemeId::Gray100,
                SettingsCategory::DisplayTouch,
                true,
                false,
            ),
            (
                "p5_settings_main_light.png",
                false,
                ThemeId::White,
                SettingsCategory::DisplayTouch,
                false,
                false,
            ),
            (
                "p5_settings_display_light.png",
                false,
                ThemeId::White,
                SettingsCategory::DisplayTouch,
                true,
                false,
            ),
            (
                "p5_settings_myron_touch_dark.png",
                true,
                ThemeId::Gray100,
                SettingsCategory::DisplayTouch,
                true,
                true,
            ),
        ] {
            let mut backend = MockBackend::pixel17_settings_reference(is_dark);
            if myron_touch {
                let mut state = backend.state().clone();
                state.hw_caps.xiaomi_touch = true;
                state.touch_hw.dt2w = true;
                state.touch_hw.st2w = false;
                state.touch_hw.sofod = true;
                state.touch_hw.htsr = true;
                backend = MockBackend::with_state(state);
            }
            let mut shell = DiosShell::default();
            shell.config.theme = th;
            if let Some(p) = monet_preset_override {
                shell.config.monet_preset = p;
            }
            shell.set_logical_size(logical_w, logical_h);
            shell.screen = ShellScreen::Settings;
            shell.settings.select_category(cat);
            shell.settings.compact_detail_open = open_sub;
            render_to_png(filename, &mut renderer, &mut shell, &mut backend);
        }
        return;
    }

    if only_qs {
        if let Some((wp_path, wp_w, wp_h)) = wallpaper_rgba_spec {
            let bytes = std::fs::read(&wp_path).expect("read --wallpaper-rgba file");
            assert_eq!(
                bytes.len(),
                (wp_w * wp_h * 4) as usize,
                "wallpaper RGBA size mismatch"
            );
            renderer.set_wallpaper_rgba(&device, &queue, wp_w, wp_h, &bytes);
        } else {
            let wp_rgba = generate_warm_amber_wallpaper(540, 1170);
            renderer.set_wallpaper_rgba(&device, &queue, 540, 1170, &wp_rgba);
        }
        {
            let mut backend = MockBackend::pixel17_reference(true, false);
            let mut st = backend.state().clone();
            st.time_label = "11:31".to_string();
            st.date_label = "Fri, Dec 25".to_string();
            st.network.wifi_enabled = true;
            st.network.wifi_ssid = Some("MARS".to_string());
            st.network.bluetooth_enabled = false;
            st.auto_rotate = true;
            st.battery.percent = 100;
            st.battery.charging = true;
            st.brightness = 0.35;
            backend = MockBackend::with_state(st);
            let mut shell = DiosShell::default();
            shell.config.theme = ThemeId::Gray100;
            if let Some(p) = monet_preset_override {
                shell.config.monet_preset = p;
            }
            shell.set_logical_size(logical_w, logical_h);
            shell
                .panels
                .set_shade_fraction(1.0, true, MotionMode::Reduced);
            shell.panels.snap_all_springs(backend.state());
            render_to_png(
                "p1_qs_collapsed_dark.png",
                &mut renderer,
                &mut shell,
                &mut backend,
            );
        }
        {
            let mut backend = MockBackend::pixel17_reference(true, false);
            let mut st = backend.state().clone();
            st.time_label = "11:31".to_string();
            st.date_label = "Fri, Dec 25".to_string();
            st.network.wifi_enabled = true;
            st.network.wifi_ssid = Some("MARS".to_string());
            st.network.bluetooth_enabled = false;
            st.auto_rotate = true;
            st.battery.percent = 100;
            st.battery.charging = true;
            st.brightness = 0.32;
            backend = MockBackend::with_state(st);
            let mut shell = DiosShell::default();
            shell.config.theme = ThemeId::Gray100;
            if let Some(p) = monet_preset_override {
                shell.config.monet_preset = p;
            }
            shell.set_logical_size(logical_w, logical_h);
            shell
                .panels
                .set_shade_fraction(2.0, true, MotionMode::Reduced);
            shell.panels.snap_all_springs(backend.state());
            render_to_png(
                "p1_qs_expanded_dark.png",
                &mut renderer,
                &mut shell,
                &mut backend,
            );
        }
        return;
    }

    // 1. Lockscreen
    {
        let mut backend = MockBackend::new_locked();
        let mut shell = DiosShell::default();
        shell.config.theme = theme;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Lockscreen;
        render_to_png("lockscreen.png", &mut renderer, &mut shell, &mut backend);
    }

    // 2. Quick Settings (over Homescreen with opaque backdrop & panel)
    {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::default();
        shell.config.theme = theme;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        shell.toggle_quick_settings();
        render_to_png("quicksettings.png", &mut renderer, &mut shell, &mut backend);
    }

    // 3. Homescreen
    {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::default();
        shell.config.theme = theme;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        render_to_png("homescreen.png", &mut renderer, &mut shell, &mut backend);
    }

    // 4. Settings (5-Domain Mixer)
    {
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::default();
        shell.config.theme = theme;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Settings;
        render_to_png("settings.png", &mut renderer, &mut shell, &mut backend);
    }

    // 5. P0 Showcase & P1 Pixel-17 Golden-Master exports (with real Warm-Amber wallpaper + Dual-Kawase blur)
    let wp_rgba = generate_warm_amber_wallpaper(540, 1170);
    renderer.set_wallpaper_rgba(&device, &queue, 540, 1170, &wp_rgba);
    let icon_ids = [
        renderer.upload_texture_rgba(
            &device,
            &queue,
            96,
            96,
            &p0_showcase::generate_test_icon(
                96,
                Rgba::from_rgb_hex(0x3B82F6),
                Rgba::from_rgb_hex(0x1D4ED8),
                Rgba::rgb(255, 255, 255),
                0,
            ),
        ),
        renderer.upload_texture_rgba(
            &device,
            &queue,
            96,
            96,
            &p0_showcase::generate_test_icon(
                96,
                Rgba::from_rgb_hex(0xF59E0B),
                Rgba::from_rgb_hex(0xB45309),
                Rgba::rgb(255, 255, 255),
                1,
            ),
        ),
        renderer.upload_texture_rgba(
            &device,
            &queue,
            96,
            96,
            &p0_showcase::generate_test_icon(
                96,
                Rgba::from_rgb_hex(0x10B981),
                Rgba::from_rgb_hex(0x047857),
                Rgba::rgb(255, 255, 255),
                2,
            ),
        ),
        renderer.upload_texture_rgba(
            &device,
            &queue,
            96,
            96,
            &p0_showcase::generate_test_icon(
                96,
                Rgba::from_rgb_hex(0x8B5CF6),
                Rgba::from_rgb_hex(0x5B21B6),
                Rgba::rgb(255, 255, 255),
                3,
            ),
        ),
    ];

    // P1 Golden-Master Reference Renders (compare against 02/05/06/12)
    {
        // p1_statusbar_homescreen.png
        let mut backend = MockBackend::pixel17_reference(true, false);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        render_to_png(
            "p1_statusbar_homescreen.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        // p1_qs_collapsed_dark.png
        let mut backend = MockBackend::pixel17_reference(true, false);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell
            .panels
            .notif_icon_textures
            .insert("Messages".to_string(), icon_ids[0]);
        shell
            .panels
            .notif_icon_textures
            .insert("Now Playing".to_string(), icon_ids[3]);
        shell
            .panels
            .set_shade_fraction(1.0, true, MotionMode::Reduced);
        shell.panels.snap_all_springs(backend.state());
        render_to_png(
            "p1_qs_collapsed_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        // p1_qs_expanded_dark.png
        let mut backend = MockBackend::pixel17_reference(true, false);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell
            .panels
            .set_shade_fraction(2.0, true, MotionMode::Reduced);
        shell.panels.snap_all_springs(backend.state());
        render_to_png(
            "p1_qs_expanded_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        // p1_qs_expanded_light.png
        let mut backend = MockBackend::pixel17_reference(false, false);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::White;
        shell.set_logical_size(logical_w, logical_h);
        shell
            .panels
            .set_shade_fraction(2.0, true, MotionMode::Reduced);
        shell.panels.snap_all_springs(backend.state());
        render_to_png(
            "p1_qs_expanded_light.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        // p1_qs_expanded_media_dark.png (verifies active MediaSession card + active tile morph)
        let mut backend = MockBackend::new();
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell
            .panels
            .set_shade_fraction(2.0, true, MotionMode::Reduced);
        shell.panels.snap_all_springs(backend.state());
        render_to_png(
            "p1_qs_expanded_media_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }

    // P2 Golden-Master Reference Renders (AOD, Lockscreen+Shelf, FBE, Bouncer, Lockout)
    {
        let mut backend = MockBackend::pixel17_lockscreen_reference(
            true,
            false,
            false,
            CredentialType::Pin,
            false,
        );
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Aod;
        render_to_png("p2_aod_dark.png", &mut renderer, &mut shell, &mut backend);
    }
    for (filename, is_dark, th) in [
        ("p2_lockscreen_shelf_dark.png", true, ThemeId::Gray100),
        ("p2_lockscreen_shelf_light.png", false, ThemeId::White),
    ] {
        let mut backend = MockBackend::pixel17_lockscreen_reference(
            is_dark,
            false,
            false,
            CredentialType::Pin,
            false,
        );
        let mut shell = DiosShell::default();
        shell.config.theme = th;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Lockscreen;
        render_to_png(filename, &mut renderer, &mut shell, &mut backend);
    }
    {
        let mut backend = MockBackend::pixel17_lockscreen_reference(
            true,
            false,
            true,
            CredentialType::Pin,
            false,
        );
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Lockscreen;
        render_to_png(
            "p2_lockscreen_fbe_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    for (filename, is_dark, th, locked_out) in [
        ("p2_bouncer_pin_dark.png", true, ThemeId::Gray100, false),
        ("p2_bouncer_pin_light.png", false, ThemeId::White, false),
        ("p2_lockout_dark.png", true, ThemeId::Gray100, true),
        ("p2_lockout_light.png", false, ThemeId::White, true),
    ] {
        let mut backend = MockBackend::pixel17_lockscreen_reference(
            is_dark,
            locked_out,
            false,
            CredentialType::Pin,
            false,
        );
        let mut shell = DiosShell::default();
        shell.config.theme = th;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Lockscreen;
        shell.lockscreen.pin_open = true;
        if !locked_out {
            shell.lockscreen.pin_buffer = "12".to_string();
        }
        render_to_png(filename, &mut renderer, &mut shell, &mut backend);
    }

    // P3 Golden-Master Reference Renders (Homescreen dark/light, App Drawer, Open Folder, Recents)
    {
        let mut backend = MockBackend::pixel17_launcher_reference(true);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        render_to_png(
            "p3_homescreen_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        let light_wp = generate_warm_amber_light_wallpaper(540, 1170);
        renderer.set_wallpaper_rgba(&device, &queue, 540, 1170, &light_wp);
        let mut backend = MockBackend::pixel17_launcher_reference(false);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::White;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        render_to_png(
            "p3_homescreen_light.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
        // Restore dark Warm-Amber wallpaper for remaining exports
        renderer.set_wallpaper_rgba(&device, &queue, 540, 1170, &wp_rgba);
    }
    {
        let mut backend = MockBackend::pixel17_launcher_reference(true);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::AppDrawer;
        shell
            .launcher
            .set_drawer_fraction(1.0, true, MotionMode::Reduced);
        // Also exercise GPU TextureStore icon path on Play Store / one icon slot
        shell
            .launcher
            .app_icon_textures
            .insert("com.google.android.apps.sense".to_string(), icon_ids[0]);
        render_to_png(
            "p3_app_drawer_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        let mut backend = MockBackend::pixel17_launcher_reference(true);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        shell.launcher.open_folder(
            "google".to_string(),
            Rect::new(logical_w - 101.0, 573.7, 82.3, 93.7),
            "Google".to_string(),
            MotionMode::Reduced,
        );
        render_to_png(
            "p3_folder_open.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        let mut backend = MockBackend::pixel17_launcher_reference(true);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Recents;
        shell.recents.focus_index(0, MotionMode::Reduced);
        render_to_png("p3_recents.png", &mut renderer, &mut shell, &mut backend);
    }

    // P4 Golden-Master Reference Renders (Volume HUD, Mixer, Power Menu Dark/Light, Screenshot HUD)
    {
        let mut backend = MockBackend::pixel17_overlays_reference(true);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        shell.volume_overlay.show(MotionMode::Reduced, true);
        render_to_png(
            "p4_volume_hud_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        let mut backend = MockBackend::pixel17_overlays_reference(true);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        shell.volume_overlay.open_mixer(MotionMode::Reduced, true);
        render_to_png(
            "p4_volume_mixer_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        let mut backend = MockBackend::pixel17_overlays_reference(true);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        shell
            .panels
            .set_shade_fraction(2.0, true, MotionMode::Reduced);
        shell.power_menu.show(MotionMode::Reduced, true);
        render_to_png(
            "p4_power_menu_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }
    {
        let light_wp = generate_warm_amber_light_wallpaper(540, 1170);
        renderer.set_wallpaper_rgba(&device, &queue, 540, 1170, &light_wp);
        let mut backend = MockBackend::pixel17_overlays_reference(false);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::White;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        shell
            .panels
            .set_shade_fraction(2.0, true, MotionMode::Reduced);
        shell.power_menu.show(MotionMode::Reduced, true);
        render_to_png(
            "p4_power_menu_light.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
        renderer.set_wallpaper_rgba(&device, &queue, 540, 1170, &wp_rgba);
    }
    {
        let mut backend = MockBackend::pixel17_overlays_reference(true);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Homescreen;
        shell.screenshot_hud.show(
            "/sdcard/Pictures/Screenshots/DIOS_0001.png".to_string(),
            "11:38".to_string(),
            MotionMode::Reduced,
            true,
        );
        render_to_png(
            "p4_screenshot_hud_dark.png",
            &mut renderer,
            &mut shell,
            &mut backend,
        );
    }

    // P5 Golden-Master Reference Renders (Stock Android 17 Settings Homepage, Display & touch, Battery HW)
    for (filename, is_dark, th, cat, open_sub) in [
        (
            "p5_settings_main_dark.png",
            true,
            ThemeId::Gray100,
            SettingsCategory::DisplayTouch,
            false,
        ),
        (
            "p5_settings_main_light.png",
            false,
            ThemeId::White,
            SettingsCategory::DisplayTouch,
            false,
        ),
        (
            "p5_settings_display_dark.png",
            true,
            ThemeId::Gray100,
            SettingsCategory::DisplayTouch,
            true,
        ),
        (
            "p5_settings_display_light.png",
            false,
            ThemeId::White,
            SettingsCategory::DisplayTouch,
            true,
        ),
        (
            "p5_settings_battery_hw_dark.png",
            true,
            ThemeId::Gray100,
            SettingsCategory::Battery,
            true,
        ),
    ] {
        let mut backend = MockBackend::pixel17_settings_reference(is_dark);
        let mut shell = DiosShell::default();
        shell.config.theme = th;
        if let Some(p) = monet_preset_override {
            shell.config.monet_preset = p;
        }
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Settings;
        shell.settings.select_category(cat);
        shell.settings.compact_detail_open = open_sub;
        render_to_png(filename, &mut renderer, &mut shell, &mut backend);
    }
    // P7.3 `myron` Touch UI renders (gated on `hw_caps.xiaomi_touch = true`)
    for (filename, cat) in [
        (
            "p5_settings_myron_touch_dark.png",
            SettingsCategory::DisplayTouch,
        ),
        (
            "p5_settings_security_myron_dark.png",
            SettingsCategory::SecurityPrivacy,
        ),
    ] {
        let mut backend = MockBackend::pixel17_settings_reference(true);
        backend.send(dios_ipc::BridgeCommand::RequestStateSync);
        let mut state = backend.state().clone();
        state.hw_caps.xiaomi_touch = true;
        state.touch_hw.dt2w = true;
        state.touch_hw.st2w = false;
        state.touch_hw.sofod = true;
        state.touch_hw.htsr = true;
        let mut myron_backend = MockBackend::with_state(state);
        let mut shell = DiosShell::default();
        shell.config.theme = ThemeId::Gray100;
        shell.set_logical_size(logical_w, logical_h);
        shell.screen = ShellScreen::Settings;
        shell.settings.select_category(cat);
        shell.settings.compact_detail_open = true;
        render_to_png(filename, &mut renderer, &mut shell, &mut myron_backend);
    }

    for (filename, is_dark) in [
        ("p0_showcase_dark.png", true),
        ("p0_showcase_light.png", false),
    ] {
        let canvas =
            p0_showcase::build_p0_showcase_canvas(logical_w, logical_h, is_dark, &icon_ids);
        let dummy_bg = DiosShell::default().aura_bg.to_uniforms(
            logical_w,
            logical_h,
            ThemeId::Gray100.palette(),
            is_dark,
            MotionMode::Expressive,
        );
        renderer.render_frame(&device, &queue, &view, &dummy_bg, &canvas);

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("copy_p0_png_encoder"),
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(std::iter::once(encoder.finish()));

        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        device.poll(wgpu::Maintain::Wait);
        rx.recv().expect("map recv").expect("map buffer");

        let mapped = slice.get_mapped_range();
        let mut rgba = Vec::with_capacity((unpadded_bytes_per_row * height) as usize);
        for row in 0..height as usize {
            let start = row * (padded_bytes_per_row as usize);
            let end = start + (unpadded_bytes_per_row as usize);
            rgba.extend_from_slice(&mapped[start..end]);
        }
        drop(mapped);
        staging.unmap();

        let dest = out_dir.join(filename);
        png_encode::save_rgba_png(&dest, width, height, &rgba).expect("write p0 png");
        println!(
            "Rendered P0 Showcase ({}x{}, scale={:.3}, dark={}) -> {}",
            width,
            height,
            scale,
            is_dark,
            dest.display()
        );
    }
    renderer.clear_wallpaper();
}

fn run_smoke_test() {
    let (device, queue) = create_headless_device();

    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = DiosRenderer::new(&device, format);
    let mut backend = MockBackend::new();
    let mut shell = DiosShell::default();
    let mut canvas = Canvas::new(390.0, 844.0);

    for vp in ViewportPreset::ALL {
        shell.config.viewport = vp;
        let (w, h) = vp.dimensions();
        renderer.set_scale_factor(1.0);
        renderer.set_target_size(w, h);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("smoke_target"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());

        for screen in [
            ShellScreen::Aod,
            ShellScreen::Lockscreen,
            ShellScreen::Homescreen,
            ShellScreen::AppDrawer,
            ShellScreen::Recents,
            ShellScreen::Dialer,
            ShellScreen::Settings,
            ShellScreen::AppViewport,
        ] {
            shell.navigate_to(screen);
            for theme in ThemeId::ALL {
                shell.config.theme = theme;
                for _ in 0..3 {
                    shell.tick(1.0 / 60.0, &mut backend);
                    shell.render(&mut canvas, &backend);
                    let bg_u = shell.aura_bg.to_uniforms(
                        w as f32,
                        h as f32,
                        shell.palette(),
                        shell.config.theme.is_dark(),
                        shell.config.motion_mode,
                    );
                    renderer.render_frame(&device, &queue, &view, &bg_u, &canvas);
                }
            }
        }
        shell.config.theme = ThemeId::Gray100;
        shell.ime.visible = true;
        shell.xray.toggle(MotionMode::Reduced);
        shell.carbon_pie.open = true;
        shell.magnetic_edge.expanded = true;
        shell.touch_pointer.on_down(120.0, 200.0);
        shell.tick(1.0 / 60.0, &mut backend);
        shell.render(&mut canvas, &backend);
        shell.touch_pointer.on_up(120.0, 200.0);
        shell.xray.close(MotionMode::Reduced);
        shell.carbon_pie.open = false;
        shell.magnetic_edge.expanded = false;
        shell.ime.visible = false;

        shell.toggle_notifications();
        shell.tick(1.0 / 60.0, &mut backend);
        shell.render(&mut canvas, &backend);
        shell.toggle_notifications();

        shell.toggle_quick_settings();
        shell.tick(1.0 / 60.0, &mut backend);
        shell.render(&mut canvas, &backend);
        shell.toggle_quick_settings();

        // Exercise P3 folder open & drawer scroll in smoke test
        shell.screen = ShellScreen::Homescreen;
        shell.launcher.open_folder(
            "tools".to_string(),
            Rect::new(280.0, 560.0, 80.0, 90.0),
            "Tools".to_string(),
            MotionMode::Reduced,
        );
        shell.render(&mut canvas, &backend);
        shell.launcher.close_folder(MotionMode::Reduced);
        shell.screen = ShellScreen::AppDrawer;
        shell
            .launcher
            .set_drawer_fraction(1.0, true, MotionMode::Reduced);
        shell.handle_scroll_delta(-120.0);
        shell.render(&mut canvas, &backend);
        shell
            .launcher
            .set_drawer_fraction(0.0, true, MotionMode::Reduced);

        // Exercise P4 overlays in smoke test
        shell.volume_overlay.show(MotionMode::Reduced, true);
        shell.render(&mut canvas, &backend);
        shell.volume_overlay.open_mixer(MotionMode::Reduced, true);
        shell.render(&mut canvas, &backend);
        shell.volume_overlay.close(MotionMode::Reduced);
        shell.power_menu.show(MotionMode::Reduced, true);
        shell.render(&mut canvas, &backend);
        shell.power_menu.close(MotionMode::Reduced);
        shell.screenshot_hud.show(
            "/tmp/smoke.png".to_string(),
            "11:38".to_string(),
            MotionMode::Reduced,
            true,
        );
        shell.render(&mut canvas, &backend);
        shell.screenshot_hud.close(MotionMode::Reduced);

        shell.navigate_to(ShellScreen::Settings);
        for dom in SettingsDomain::ALL {
            shell.settings.select_domain(dom);
            shell.settings.extended_mode = true;
            shell.tick(1.0 / 60.0, &mut backend);
            shell.render(&mut canvas, &backend);
        }
        for cat in SettingsCategory::ALL {
            shell.settings.select_category(cat);
            shell.settings.compact_detail_open = true;
            shell.render(&mut canvas, &backend);
        }
        shell.settings.compact_detail_open = false;
        shell.settings.search_query = "display geht zu schnell aus".to_string();
        shell.render(&mut canvas, &backend);
        shell.settings.search_query.clear();
        shell.settings.modified_only = true;
        shell.render(&mut canvas, &backend);
        shell.settings.modified_only = false;
    }

    // Verify P0 Showcase (Dual-Kawase blur + SDF morph + cosmic-text + RGBA textures)
    // across both Pixel 7 Pro presets (1080x2340 @ 2.625x and 1440x3120 @ 3.5x).
    let wp_rgba = generate_warm_amber_wallpaper(270, 585);
    renderer.set_wallpaper_rgba(&device, &queue, 270, 585, &wp_rgba);
    let icon_ids = [
        renderer.upload_texture_rgba(
            &device,
            &queue,
            48,
            48,
            &p0_showcase::generate_test_icon(
                48,
                Rgba::from_rgb_hex(0x3B82F6),
                Rgba::from_rgb_hex(0x1D4ED8),
                Rgba::rgb(255, 255, 255),
                0,
            ),
        ),
        renderer.upload_texture_rgba(
            &device,
            &queue,
            48,
            48,
            &p0_showcase::generate_test_icon(
                48,
                Rgba::from_rgb_hex(0xF59E0B),
                Rgba::from_rgb_hex(0xB45309),
                Rgba::rgb(255, 255, 255),
                1,
            ),
        ),
        renderer.upload_texture_rgba(
            &device,
            &queue,
            48,
            48,
            &p0_showcase::generate_test_icon(
                48,
                Rgba::from_rgb_hex(0x10B981),
                Rgba::from_rgb_hex(0x047857),
                Rgba::rgb(255, 255, 255),
                2,
            ),
        ),
        renderer.upload_texture_rgba(
            &device,
            &queue,
            48,
            48,
            &p0_showcase::generate_test_icon(
                48,
                Rgba::from_rgb_hex(0x8B5CF6),
                Rgba::from_rgb_hex(0x5B21B6),
                Rgba::rgb(255, 255, 255),
                3,
            ),
        ),
    ];
    for mode in [Pixel17DisplayMode::Fhd420, Pixel17DisplayMode::Qhd560] {
        let (pw, ph) = mode.dimensions_px();
        let scale = mode.density_scale();
        let (lw, lh) = mode.logical_viewport_dp();
        renderer.set_scale_factor(scale);
        renderer.set_target_size(pw, ph);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("smoke_p0_target"),
            size: wgpu::Extent3d {
                width: pw,
                height: ph,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        for is_dark in [true, false] {
            let p0_canvas = p0_showcase::build_p0_showcase_canvas(lw, lh, is_dark, &icon_ids);
            let bg_u =
                shell
                    .aura_bg
                    .to_uniforms(lw, lh, shell.palette(), is_dark, MotionMode::Expressive);
            renderer.render_frame(&device, &queue, &view, &bg_u, &p0_canvas);
        }
    }
    renderer.clear_wallpaper();

    println!(
        "DIOS-DESKTOP SMOKE TEST OK (3 viewports + 4 IBM palettes + 5-domain settings + Pixel-17 P0 showcase Dual-Kawase/SDF/cosmic-text/RGBA)"
    );
}

struct GpuState {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: DiosRenderer,
}

struct DesktopApp {
    window: Option<Arc<Window>>,
    gpu: Option<GpuState>,
    shell: DiosShell,
    backend: MockBackend,
    canvas: Canvas,
    last_frame: Instant,
    pointer_pos: (f32, f32),
}

impl DesktopApp {
    fn new() -> Self {
        Self {
            window: None,
            gpu: None,
            shell: DiosShell::new(ShellConfig::default()),
            backend: MockBackend::new(),
            canvas: Canvas::new(390.0, 844.0),
            last_frame: Instant::now(),
            pointer_pos: (0.0, 0.0),
        }
    }

    fn set_viewport(&mut self, vp: ViewportPreset) {
        self.shell.config.viewport = vp;
        let (w, h) = vp.dimensions();
        if let Some(win) = &self.window {
            let _ = win.request_inner_size(LogicalSize::new(w, h));
            win.set_title(&format!("DIOS Simulator — {}", vp.label()));
        }
    }
}

impl ApplicationHandler for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (w, h) = self.shell.config.viewport.dimensions();
        let attrs = Window::default_attributes()
            .with_title(format!(
                "DIOS Simulator — {}",
                self.shell.config.viewport.label()
            ))
            .with_inner_size(LogicalSize::new(w, h));
        let window = Arc::new(event_loop.create_window(attrs).expect("create window"));

        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(Arc::clone(&window))
            .expect("create wgpu surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("find wgpu adapter");

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("dios_desktop_device"),
                ..Default::default()
            },
            None,
        ))
        .expect("create wgpu device");

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let mut renderer = DiosRenderer::new(&device, format);
        let wp_rgba = generate_warm_amber_wallpaper(540, 1170);
        renderer.set_wallpaper_rgba(&device, &queue, 540, 1170, &wp_rgba);
        renderer.set_scale_factor(window.scale_factor() as f32);
        renderer.set_target_size(config.width, config.height);
        self.window = Some(window);
        self.gpu = Some(GpuState {
            surface,
            device,
            queue,
            config,
            renderer,
        });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                if let Some(gpu) = &mut self.gpu
                    && new_size.width > 0
                    && new_size.height > 0
                {
                    gpu.config.width = new_size.width;
                    gpu.config.height = new_size.height;
                    gpu.surface.configure(&gpu.device, &gpu.config);
                    if let Some(win) = &self.window {
                        gpu.renderer.set_scale_factor(win.scale_factor() as f32);
                    }
                    gpu.renderer
                        .set_target_size(new_size.width, new_size.height);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(win) = &self.window {
                    let scale = win.scale_factor() as f32;
                    self.pointer_pos = (position.x as f32 / scale, position.y as f32 / scale);
                    self.shell.handle_pointer_move(
                        self.pointer_pos.0,
                        self.pointer_pos.1,
                        &mut self.backend,
                    );
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                self.shell
                    .handle_pointer_down(self.pointer_pos.0, self.pointer_pos.1);
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                self.shell.handle_pointer_up(
                    self.pointer_pos.0,
                    self.pointer_pos.1,
                    &mut self.backend,
                );
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 48.0,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32,
                };
                self.shell.handle_scroll_delta(dy);
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.logical_key {
                    Key::Named(NamedKey::Escape) => event_loop.exit(),
                    Key::Named(NamedKey::Space) | Key::Named(NamedKey::Tab) => {
                        self.shell.trigger_screen_switch();
                    }
                    Key::Named(NamedKey::Backspace) => self.shell.handle_backspace(),
                    Key::Named(NamedKey::Enter) => self.shell.handle_enter(&mut self.backend),
                    Key::Character(ref ch) => {
                        let s = ch.as_str();
                        if self.shell.screen == ShellScreen::AppDrawer
                            || self.shell.launcher.folder_editing_title
                            || self.shell.panels.replying_notif_id.is_some()
                            || (self.shell.screen == ShellScreen::Lockscreen
                                && self.shell.lockscreen.pin_open
                                && s.chars().all(|c| c.is_ascii_digit()))
                        {
                            for c in s.chars() {
                                self.shell.handle_text_input(c);
                            }
                            return;
                        }
                        match s {
                            "1" => self.set_viewport(ViewportPreset::PhonePortrait),
                            "2" => self.set_viewport(ViewportPreset::PhoneLandscape),
                            "3" => self.set_viewport(ViewportPreset::Tablet),
                            "k" | "K" => {
                                if self.shell.screenshot_hud.is_visible() {
                                    self.shell
                                        .screenshot_hud
                                        .close(self.shell.config.motion_mode);
                                } else {
                                    self.shell.trigger_screenshot(&mut self.backend);
                                }
                            }
                            "d" | "D" => self.shell.navigate_to(ShellScreen::Dialer),
                            "p" | "P" => self.shell.navigate_to(ShellScreen::Settings),
                            "l" | "L" => self.shell.lock(&mut self.backend),
                            "r" | "R" => self.shell.navigate_to(ShellScreen::Recents),
                            "a" | "A" => self.shell.navigate_to(ShellScreen::AppDrawer),
                            "h" | "H" => {
                                self.shell.config.honeycomb_portrait_bottom =
                                    !self.shell.config.honeycomb_portrait_bottom;
                            }
                            "n" | "N" => self.shell.toggle_notifications(),
                            "q" | "Q" => self.shell.toggle_quick_settings(),
                            "g" | "G" => {
                                self.shell.config.nav_mode = self.shell.config.nav_mode.toggle();
                            }
                            "s" | "S" => self.shell.cycle_sound_profile(),
                            "m" | "M" => {
                                self.shell.config.motion_mode =
                                    self.shell.config.motion_mode.toggle();
                            }
                            "t" | "T" => {
                                self.shell.config.theme = self.shell.config.theme.next();
                            }
                            "c" | "C" => {
                                self.shell.aura_bg.next_chapter();
                            }
                            "o" | "O" => {
                                if self.shell.power_menu.is_visible() {
                                    self.shell.power_menu.close(self.shell.config.motion_mode);
                                } else {
                                    self.shell.open_power_menu();
                                }
                            }
                            "v" | "V" => {
                                if self.shell.volume_overlay.is_visible() {
                                    self.shell
                                        .volume_overlay
                                        .close(self.shell.config.motion_mode);
                                } else {
                                    self.shell.open_volume_hud();
                                }
                            }
                            "x" | "X" => {
                                self.shell.carbon_pie.open = !self.shell.carbon_pie.open;
                            }
                            "e" | "E" => {
                                self.shell.xray.toggle(self.shell.config.motion_mode);
                            }
                            "b" | "B" => {
                                self.shell.magnetic_edge.expanded =
                                    !self.shell.magnetic_edge.expanded;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
                self.last_frame = now;
                self.shell.fps = self.shell.fps * 0.9 + (1.0 / dt) * 0.1;
                self.shell.tick(dt, &mut self.backend);
                self.shell.render(&mut self.canvas, &self.backend);

                if let Some(gpu) = &mut self.gpu {
                    let frame = match gpu.surface.get_current_texture() {
                        Ok(f) => f,
                        Err(_) => return,
                    };
                    let view = frame
                        .texture
                        .create_view(&wgpu::TextureViewDescriptor::default());
                    let bg_u = self.shell.aura_bg.to_uniforms(
                        self.canvas.width,
                        self.canvas.height,
                        self.shell.palette(),
                        self.shell.config.theme.is_dark(),
                        self.shell.config.motion_mode,
                    );
                    gpu.renderer
                        .render_frame(&gpu.device, &gpu.queue, &view, &bg_u, &self.canvas);
                    frame.present();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(win) = &self.window {
            win.request_redraw();
        }
    }
}
