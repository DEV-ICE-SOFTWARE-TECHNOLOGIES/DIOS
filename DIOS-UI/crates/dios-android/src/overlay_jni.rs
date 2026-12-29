//! JNI bridge for `org.dios.bridge.DIOSOverlaySurfaceHost` rendering DIOS system
//! overlays onto an `ASurfaceControl`-backed translucent `Surface` using `wgpu`.

use std::ffi::c_void;
use std::ptr::NonNull;

use dios_ipc::{SocketBackend, SystemBackend};
use dios_render::DiosRenderer;
use log::{error, info, warn};
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle,
};

use crate::AndroidShellRuntime;
use crate::asurface_control::ASurfaceOverlayHierarchy;
use crate::texture_loader::android_sync::AndroidAssetSync;

#[repr(C)]
struct ANativeWindow {
    _private: [u8; 0],
}

#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(env: *mut c_void, surface: *mut c_void) -> *mut ANativeWindow;
    fn ANativeWindow_release(window: *mut ANativeWindow);
}

struct OverlayHostState {
    runtime: AndroidShellRuntime<SocketBackend>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    renderer: DiosRenderer,
    asset_sync: AndroidAssetSync,
    hierarchy: ASurfaceOverlayHierarchy,
    window: *mut ANativeWindow,
}

impl OverlayHostState {
    fn new(
        window: *mut ANativeWindow,
        width: u32,
        height: u32,
        density_dpi: u32,
    ) -> Result<Self, String> {
        let Some(window_nn) = NonNull::new(window.cast::<c_void>()) else {
            return Err("ANativeWindow_fromSurface returned null".to_string());
        };

        let hierarchy = unsafe { ASurfaceOverlayHierarchy::from_native_window(window.cast()) }?;

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            ..Default::default()
        });

        let raw_display_handle = RawDisplayHandle::Android(AndroidDisplayHandle::new());
        let raw_window_handle = RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window_nn));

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
        .ok_or_else(|| "no compatible Vulkan/GLES wgpu adapter for overlay".to_string())?;

        let limits = wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits());
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("dios_overlay_device"),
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
            .ok_or_else(|| "overlay surface reported zero texture formats".to_string())?;

        let alpha_mode = caps
            .alpha_modes
            .iter()
            .copied()
            .find(|m| *m == wgpu::CompositeAlphaMode::PreMultiplied)
            .or_else(|| {
                caps.alpha_modes
                    .iter()
                    .copied()
                    .find(|m| *m == wgpu::CompositeAlphaMode::PostMultiplied)
            })
            .or_else(|| caps.alpha_modes.first().copied())
            .ok_or_else(|| "overlay surface reported zero alpha modes".to_string())?;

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

        let mut renderer = DiosRenderer::new_with_queue(&device, &queue, format);
        let mut runtime = AndroidShellRuntime::<SocketBackend>::connect_default();
        runtime.update_surface_metrics(width.max(1), height.max(1), density_dpi.max(120));
        renderer.set_scale_factor(runtime.density_scale);
        renderer.set_target_size(width.max(1), height.max(1));
        let mut asset_sync = AndroidAssetSync::new();
        asset_sync.sync(
            &device,
            &queue,
            &mut renderer,
            &mut runtime.shell,
            runtime.backend.state(),
        );

        Ok(Self {
            runtime,
            surface,
            device,
            queue,
            config,
            renderer,
            asset_sync,
            hierarchy,
            window,
        })
    }

    fn resize(&mut self, width: u32, height: u32, density_dpi: u32) {
        let w = width.max(1);
        let h = height.max(1);
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        self.runtime
            .update_surface_metrics(w, h, density_dpi.max(120));
        self.renderer.set_scale_factor(self.runtime.density_scale);
        self.renderer.set_target_size(w, h);
    }

    fn render_frame(&mut self, dt_sec: f32) -> i32 {
        let dt = dt_sec.clamp(0.001, 0.5);
        let fps_dt = dt.clamp(0.001, 0.05);
        self.runtime.shell.fps = self.runtime.shell.fps * 0.9 + (1.0 / fps_dt) * 0.1;
        self.runtime.shell.tick(dt, &mut self.runtime.backend);
        self.runtime.forward_sonic_events();
        if let Some(vis) = self.runtime.backend.take_ime_visibility_change() {
            self.runtime.shell.ime.visible = vis;
        }

        let composite = self
            .runtime
            .shell
            .render_overlay(&mut self.runtime.canvas, &self.runtime.backend);
        self.asset_sync.sync(
            &self.device,
            &self.queue,
            &mut self.renderer,
            &mut self.runtime.shell,
            self.runtime.backend.state(),
        );
        self.hierarchy.apply_layer_mask(composite.layers);

        match self.surface.get_current_texture() {
            Ok(frame) => {
                let view = frame
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());
                let bg_u = self.runtime.shell.aura_bg.to_uniforms(
                    self.runtime.canvas.width,
                    self.runtime.canvas.height,
                    self.runtime.shell.palette(),
                    self.runtime.shell.config.theme.is_dark(),
                    self.runtime.shell.config.motion_mode,
                );
                self.renderer.render_overlay_frame(
                    &self.device,
                    &self.queue,
                    &view,
                    &bg_u,
                    &self.runtime.canvas,
                    composite.opaque_background,
                );
                frame.present();
            }
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
            }
            Err(wgpu::SurfaceError::Timeout) => {
                warn!("overlay wgpu surface acquire timeout");
            }
            Err(wgpu::SurfaceError::OutOfMemory) => {
                error!("overlay wgpu surface out of memory");
            }
            Err(wgpu::SurfaceError::Other) => {
                warn!("overlay wgpu surface acquire returned Other");
            }
        }

        let mut flags = 0i32;
        if composite.opaque_background {
            flags |= 1;
        }
        if composite.interactive_fullscreen {
            flags |= 2;
        }
        if composite.layers.lockscreen {
            flags |= 4;
        }
        if self.runtime.shell.has_active_animations() || self.runtime.backend.had_events_last_tick()
        {
            flags |= 8;
        }
        if composite.bouncer_active {
            flags |= 16;
        }
        if composite.needs_soft_ime {
            flags |= 32;
        }
        flags
    }
}

impl Drop for OverlayHostState {
    fn drop(&mut self) {
        // Note: `surface` and `hierarchy` are dropped as fields before `Drop::drop`
        // releases `ANativeWindow`, but we ensure `ANativeWindow_release` is only
        // called after `wgpu::Surface` is no longer in use.
    }
}

unsafe fn destroy_state(handle: i64) {
    if handle == 0 {
        return;
    }
    let boxed = unsafe { Box::from_raw(handle as *mut OverlayHostState) };
    let win = boxed.window;
    // Drop wgpu::Surface, Device, Queue, Renderer, and ASurfaceOverlayHierarchy first.
    drop(boxed);
    if !win.is_null() {
        unsafe { ANativeWindow_release(win) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_org_dios_bridge_DIOSOverlaySurfaceHost_nativeCreateOverlay(
    env: *mut c_void,
    _thiz: *mut c_void,
    surface_obj: *mut c_void,
    width: i32,
    height: i32,
    density_dpi: i32,
) -> i64 {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("DIOSOverlay"),
    );

    if env.is_null() || surface_obj.is_null() {
        return 0;
    }

    let window = unsafe { ANativeWindow_fromSurface(env, surface_obj) };
    if window.is_null() {
        error!("ANativeWindow_fromSurface returned null");
        return 0;
    }

    match OverlayHostState::new(
        window,
        width.max(1) as u32,
        height.max(1) as u32,
        density_dpi.max(120) as u32,
    ) {
        Ok(state) => {
            info!(
                "DIOS ASurfaceControl overlay host initialized ({width}x{height} @ {density_dpi}dpi)"
            );
            Box::into_raw(Box::new(state)) as i64
        }
        Err(err) => {
            error!("Failed to create DIOS overlay host: {err}");
            unsafe { ANativeWindow_release(window) };
            0
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_org_dios_bridge_DIOSOverlaySurfaceHost_nativeResizeOverlay(
    _env: *mut c_void,
    _thiz: *mut c_void,
    handle: i64,
    width: i32,
    height: i32,
    density_dpi: i32,
) {
    if handle == 0 {
        return;
    }
    let state = unsafe { &mut *(handle as *mut OverlayHostState) };
    state.resize(
        width.max(1) as u32,
        height.max(1) as u32,
        density_dpi.max(120) as u32,
    );
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_org_dios_bridge_DIOSOverlaySurfaceHost_nativeRenderFrame(
    _env: *mut c_void,
    _thiz: *mut c_void,
    handle: i64,
    dt_sec: f32,
) -> i32 {
    if handle == 0 {
        return 0;
    }
    let state = unsafe { &mut *(handle as *mut OverlayHostState) };
    state.render_frame(dt_sec)
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_org_dios_bridge_DIOSOverlaySurfaceHost_nativeDispatchTouch(
    _env: *mut c_void,
    _thiz: *mut c_void,
    handle: i64,
    action: i32,
    x: f32,
    y: f32,
) {
    if handle == 0 {
        return;
    }
    let state = unsafe { &mut *(handle as *mut OverlayHostState) };
    match action {
        0 | 5 => state.runtime.on_touch_down(x, y), // ACTION_DOWN / ACTION_POINTER_DOWN
        2 => state.runtime.on_touch_move(x, y),     // ACTION_MOVE
        1 | 3 | 6 => state.runtime.on_touch_up(x, y), // ACTION_UP / ACTION_CANCEL / ACTION_POINTER_UP
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_org_dios_bridge_DIOSOverlaySurfaceHost_nativeDispatchKey(
    _env: *mut c_void,
    _thiz: *mut c_void,
    handle: i64,
    key_code: i32,
    unicode_char: i32,
) {
    if handle == 0 {
        return;
    }
    let state = unsafe { &mut *(handle as *mut OverlayHostState) };
    match key_code {
        4 => state.runtime.on_back_pressed(), // KEYCODE_BACK
        67 => state.runtime.on_backspace(),   // KEYCODE_DEL
        66 => state.runtime.on_enter(),       // KEYCODE_ENTER
        _ => {
            if unicode_char > 0
                && let Some(ch) = char::from_u32(unicode_char as u32)
                && !ch.is_control()
            {
                state.runtime.on_key_char(ch);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_org_dios_bridge_DIOSOverlaySurfaceHost_nativeDestroyOverlay(
    _env: *mut c_void,
    _thiz: *mut c_void,
    handle: i64,
) {
    unsafe { destroy_state(handle) };
}
