//! Android `NativeActivity` lifecycle, `wgpu` surface management, and input dispatch.

use std::ptr::NonNull;
use std::time::Instant;

use android_activity::input::{InputEvent, KeyAction, Keycode, MotionAction};
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use dios_ipc::{SocketBackend, SystemBackend};
use dios_render::DiosRenderer;
use dios_tokens::Ibm2xGrid;
use log::{error, info, warn};
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle,
};

use crate::AndroidShellRuntime;
use crate::texture_loader::android_sync::AndroidAssetSync;

struct GpuState {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: DiosRenderer,
    asset_sync: AndroidAssetSync,
}

#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("DIOSShell"),
    );
    info!("DIOSShell android_main starting");

    let mut runtime = AndroidShellRuntime::<SocketBackend>::connect_default();
    runtime.shell.set_delegate_volume_hud(true);
    let mut gpu: Option<GpuState> = None;
    let mut resumed = false;
    let mut running = true;
    let mut needs_frame = true;
    let mut last_frame = Instant::now();

    while running {
        let timeout = if resumed && gpu.is_some() && needs_frame {
            Some(std::time::Duration::from_millis(0))
        } else if resumed && gpu.is_some() {
            Some(std::time::Duration::from_millis(25))
        } else {
            Some(std::time::Duration::from_millis(50))
        };

        let mut woke_for_event = false;
        app.poll_events(timeout, |event| match event {
            PollEvent::Main(main_ev) => {
                woke_for_event = true;
                match main_ev {
                    MainEvent::Resume { .. } => {
                        resumed = true;
                        last_frame = Instant::now();
                        runtime
                            .backend
                            .send(dios_ipc::BridgeCommand::SetShellForeground(true));
                    }
                    MainEvent::Pause => {
                        resumed = false;
                        runtime
                            .backend
                            .send(dios_ipc::BridgeCommand::SetShellForeground(false));
                    }
                    MainEvent::InitWindow { .. } => {
                        if let Some(window) = app.native_window() {
                            let width = window.width().max(1) as u32;
                            let height = window.height().max(1) as u32;
                            let fallback_dpi = (Ibm2xGrid::dp_for_resolution(width, height) * 160.0)
                                .round() as u32;
                            let density = app.config().density().unwrap_or(fallback_dpi);
                            runtime.update_surface_metrics(width, height, density);

                            match init_gpu(window.ptr().cast(), width, height) {
                                Ok(mut state) => {
                                    state.renderer.set_scale_factor(runtime.density_scale);
                                    state.renderer.set_target_size(width, height);
                                    state.asset_sync.sync(
                                        &state.device,
                                        &state.queue,
                                        &mut state.renderer,
                                        &mut runtime.shell,
                                        runtime.backend.state(),
                                    );
                                    gpu = Some(state);
                                    last_frame = Instant::now();
                                    info!(
                                        "wgpu surface initialized ({width}x{height} @ {density}dpi)"
                                    );
                                }
                                Err(err) => {
                                    error!("Failed to initialize wgpu surface: {err}");
                                    gpu = None;
                                }
                            }
                        }
                    }
                    MainEvent::TerminateWindow { .. } => {
                        // Drop Surface BEFORE NativeWindow is released by Android.
                        gpu = None;
                    }
                    MainEvent::WindowResized { .. } | MainEvent::ConfigChanged { .. } => {
                        if let Some(window) = app.native_window() {
                            let width = window.width().max(1) as u32;
                            let height = window.height().max(1) as u32;
                            let fallback_dpi = (Ibm2xGrid::dp_for_resolution(width, height) * 160.0)
                                .round() as u32;
                            let density = app.config().density().unwrap_or(fallback_dpi);
                            runtime.update_surface_metrics(width, height, density);
                            if let Some(g) = &mut gpu {
                                g.config.width = width;
                                g.config.height = height;
                                g.surface.configure(&g.device, &g.config);
                                g.renderer.set_scale_factor(runtime.density_scale);
                                g.renderer.set_target_size(width, height);
                            }
                        }
                    }
                    MainEvent::Destroy => {
                        runtime
                            .backend
                            .send(dios_ipc::BridgeCommand::SetShellForeground(false));
                        gpu = None;
                        running = false;
                    }
                    _ => {}
                }
            }
            PollEvent::Wake => {
                woke_for_event = true;
            }
            _ => {}
        });

        // Drain Android touch and key events
        if let Ok(mut iter) = app.input_events_iter() {
            while iter.next(|event| {
                woke_for_event = true;
                handle_input_event(event, &mut runtime)
            }) {}
        }

        // Render frame when active, animating, or woken by input/IPC events
        if resumed && let Some(g) = &mut gpu {
            let had_ipc_events = runtime.backend.had_events_last_tick();
            if woke_for_event && !needs_frame {
                // Reset frame clock on wake from idle so `dt` never jumps to 50ms.
                last_frame = Instant::now();
            }
            if !needs_frame && !woke_for_event && !runtime.shell.has_active_animations() {
                runtime.backend.tick(0.025);
                if !runtime.backend.had_events_last_tick() && !had_ipc_events {
                    continue;
                }
                last_frame = Instant::now();
            }
            let now = Instant::now();
            let raw_dt = (now - last_frame).as_secs_f32();
            let dt = if !needs_frame {
                (1.0 / 120.0_f32).clamp(0.001, 0.05)
            } else {
                raw_dt.clamp(0.001, 0.05)
            };
            last_frame = now;
            runtime.shell.fps = runtime.shell.fps * 0.9 + (1.0 / dt) * 0.1;
            runtime.tick_socket_and_render(dt);
            g.asset_sync.sync(
                &g.device,
                &g.queue,
                &mut g.renderer,
                &mut runtime.shell,
                runtime.backend.state(),
            );

            match g.surface.get_current_texture() {
                Ok(frame) => {
                    let view = frame
                        .texture
                        .create_view(&wgpu::TextureViewDescriptor::default());
                    let bg_u = runtime.shell.aura_bg.to_uniforms(
                        runtime.canvas.width,
                        runtime.canvas.height,
                        runtime.shell.palette(),
                        runtime.shell.config.theme.is_dark(),
                        runtime.shell.config.motion_mode,
                    );
                    g.renderer
                        .render_frame(&g.device, &g.queue, &view, &bg_u, &runtime.canvas);
                    frame.present();
                }
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    g.surface.configure(&g.device, &g.config);
                }
                Err(wgpu::SurfaceError::Timeout) => {
                    warn!("wgpu surface acquire timeout");
                }
                Err(wgpu::SurfaceError::OutOfMemory) => {
                    error!("wgpu surface out of memory; dropping GPU state");
                    gpu = None;
                }
                Err(wgpu::SurfaceError::Other) => {
                    warn!("wgpu surface acquire returned Other");
                }
            }
            needs_frame =
                runtime.shell.has_active_animations() || runtime.backend.had_events_last_tick();
        }
    }
}

fn handle_input_event(
    event: &InputEvent,
    runtime: &mut AndroidShellRuntime<SocketBackend>,
) -> InputStatus {
    match event {
        InputEvent::MotionEvent(motion) => {
            let Some(pointer) = motion.pointers().next() else {
                return InputStatus::Unhandled;
            };
            let x = pointer.axis_value(android_activity::input::Axis::X);
            let y = pointer.axis_value(android_activity::input::Axis::Y);
            match motion.action() {
                MotionAction::Down | MotionAction::PointerDown => {
                    runtime.on_touch_down(x, y);
                    InputStatus::Handled
                }
                MotionAction::Move => {
                    runtime.on_touch_move(x, y);
                    InputStatus::Handled
                }
                MotionAction::Up | MotionAction::PointerUp | MotionAction::Cancel => {
                    runtime.on_touch_up(x, y);
                    InputStatus::Handled
                }
                _ => InputStatus::Unhandled,
            }
        }
        InputEvent::KeyEvent(key) => {
            if key.action() != KeyAction::Down {
                return InputStatus::Unhandled;
            }
            match key.key_code() {
                Keycode::Back => {
                    runtime.on_back_pressed();
                    InputStatus::Handled
                }
                Keycode::Del => {
                    runtime.on_backspace();
                    InputStatus::Handled
                }
                Keycode::Enter => {
                    runtime.on_enter();
                    InputStatus::Handled
                }
                Keycode::VolumeUp | Keycode::VolumeDown | Keycode::Power => InputStatus::Unhandled,
                _ => InputStatus::Unhandled,
            }
        }
        _ => InputStatus::Unhandled,
    }
}

fn init_gpu(
    window_ptr: NonNull<std::ffi::c_void>,
    width: u32,
    height: u32,
) -> Result<GpuState, String> {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
        ..Default::default()
    });

    let raw_display_handle = RawDisplayHandle::Android(AndroidDisplayHandle::new());
    let raw_window_handle = RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window_ptr));

    let surface = unsafe {
        instance
            .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle,
                raw_window_handle,
            })
            .map_err(|e| format!("create_surface_unsafe: {e}"))?
    };

    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: Some(&surface),
        force_fallback_adapter: false,
    }))
    .ok_or_else(|| "no compatible Vulkan/GLES wgpu adapter found".to_string())?;

    let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("dios_android_device"),
            required_features: wgpu::Features::empty(),
            required_limits: limits,
            memory_hints: wgpu::MemoryHints::Performance,
        },
        None,
    ))
    .map_err(|e| format!("request_device: {e}"))?;

    let caps = surface.get_capabilities(&adapter);
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| f.is_srgb())
        .or_else(|| caps.formats.first().copied())
        .ok_or_else(|| "surface reported zero texture formats".to_string())?;
    let alpha_mode = caps
        .alpha_modes
        .first()
        .copied()
        .ok_or_else(|| "surface reported zero alpha modes".to_string())?;

    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: width.max(1),
        height: height.max(1),
        present_mode: wgpu::PresentMode::AutoVsync,
        alpha_mode,
        view_formats: vec![],
        desired_maximum_frame_latency: 1,
    };
    surface.configure(&device, &config);

    let renderer = DiosRenderer::new(&device, format);
    Ok(GpuState {
        surface,
        device,
        queue,
        config,
        renderer,
        asset_sync: AndroidAssetSync::new(),
    })
}
