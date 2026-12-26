//! Compact `DRGB` binary RGBA8 asset decoder & incremental GPU texture uploader.
//!
//! Format: `[b'D', b'R', b'G', b'B', width_u32_le, height_u32_le, rgba_bytes...]`
//! written by `DIOSBridge`'s `DIOSAssetCache` into device-protected cache storage
//! shared via `sharedUserId="org.dios.uid"`.

pub const DRGB_MAGIC: &[u8; 4] = b"DRGB";
pub const DRGB_HEADER_LEN: usize = 12;
pub const DRGB_MAX_DIM: u32 = 2048;

/// Decodes a `DRGB` binary buffer into `(width, height, rgba_slice)`.
/// Returns `None` on bad magic, out-of-range dimensions, or length mismatch.
pub fn decode_dios_rgba(bytes: &[u8]) -> Option<(u32, u32, &[u8])> {
    if bytes.len() < DRGB_HEADER_LEN || &bytes[0..4] != DRGB_MAGIC {
        return None;
    }
    let width = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    let height = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    if width == 0 || height == 0 || width > DRGB_MAX_DIM || height > DRGB_MAX_DIM {
        return None;
    }
    let expected_pixels = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    let expected_len = DRGB_HEADER_LEN.checked_add(expected_pixels)?;
    if bytes.len() != expected_len {
        return None;
    }
    Some((width, height, &bytes[DRGB_HEADER_LEN..]))
}

#[cfg(target_os = "android")]
pub mod android_sync {
    use std::collections::HashMap;
    use std::fs;

    use dios_ipc::SystemState;
    use dios_render::{
        DiosRenderer, generate_warm_amber_light_wallpaper, generate_warm_amber_wallpaper,
    };
    use dios_shell::DiosShell;
    use dios_widgets::TextureId;

    use super::decode_dios_rgba;

    const MAX_ICON_UPLOADS_PER_FRAME: usize = 6;
    const FALLBACK_WP_W: u32 = 360;
    const FALLBACK_WP_H: u32 = 780;

    /// Incrementally uploads cached real app icons and system wallpaper textures
    /// to `DiosRenderer` without stalling frame pacing on cold boot.
    #[derive(Default)]
    pub struct AndroidAssetSync {
        loaded_icons: HashMap<String, (String, TextureId)>,
        loaded_wallpaper_path: Option<String>,
        fallback_wallpaper_dark: Option<bool>,
    }

    impl AndroidAssetSync {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn sync(
            &mut self,
            device: &wgpu::Device,
            queue: &wgpu::Queue,
            renderer: &mut DiosRenderer,
            shell: &mut DiosShell,
            state: &SystemState,
        ) {
            // 1. Upload up to N newly cached app icons per frame (shared with Notification Shade)
            let mut uploaded = 0usize;
            for app in &state.apps {
                if uploaded >= MAX_ICON_UPLOADS_PER_FRAME {
                    break;
                }
                let Some(path) = app.icon_path.as_deref() else {
                    continue;
                };
                if path.is_empty() {
                    continue;
                }
                if let Some((cached_path, tex_id)) = self.loaded_icons.get(&app.package)
                    && cached_path == path
                {
                    shell
                        .launcher
                        .app_icon_textures
                        .entry(app.package.clone())
                        .or_insert(*tex_id);
                    shell
                        .panels
                        .notif_icon_textures
                        .entry(app.label.clone())
                        .or_insert(*tex_id);
                    continue;
                }

                if let Ok(bytes) = fs::read(path)
                    && let Some((w, h, rgba)) = decode_dios_rgba(&bytes)
                {
                    let tex_id = renderer.upload_texture_rgba(device, queue, w, h, rgba);
                    if let Some((_, old_id)) = self
                        .loaded_icons
                        .insert(app.package.clone(), (path.to_string(), tex_id))
                    {
                        renderer.remove_texture(old_id);
                    }
                    shell
                        .launcher
                        .app_icon_textures
                        .insert(app.package.clone(), tex_id);
                    shell
                        .panels
                        .notif_icon_textures
                        .insert(app.label.clone(), tex_id);
                    uploaded += 1;
                }
            }

            // 2. Upload real system wallpaper when available; otherwise calm procedural silk fallback
            if let Some(wp_path) = state.launcher.wallpaper_path.as_deref()
                && !wp_path.is_empty()
            {
                if self.loaded_wallpaper_path.as_deref() != Some(wp_path)
                    && let Ok(bytes) = fs::read(wp_path)
                    && let Some((w, h, rgba)) = decode_dios_rgba(&bytes)
                {
                    renderer.set_wallpaper_rgba(device, queue, w, h, rgba);
                    self.loaded_wallpaper_path = Some(wp_path.to_string());
                    self.fallback_wallpaper_dark = None;
                }
                if self.loaded_wallpaper_path.is_some() {
                    return;
                }
            }

            let is_dark = shell.config.theme.is_dark();
            if self.loaded_wallpaper_path.is_none() && self.fallback_wallpaper_dark != Some(is_dark)
            {
                let wp = if is_dark {
                    generate_warm_amber_wallpaper(FALLBACK_WP_W, FALLBACK_WP_H)
                } else {
                    generate_warm_amber_light_wallpaper(FALLBACK_WP_W, FALLBACK_WP_H)
                };
                renderer.set_wallpaper_rgba(device, queue, FALLBACK_WP_W, FALLBACK_WP_H, &wp);
                self.fallback_wallpaper_dark = Some(is_dark);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_drgb(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(DRGB_HEADER_LEN + rgba.len());
        out.extend_from_slice(DRGB_MAGIC);
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&h.to_le_bytes());
        out.extend_from_slice(rgba);
        out
    }

    #[test]
    fn decodes_valid_drgb_buffer() {
        let pixels = [255, 128, 64, 255, 10, 20, 30, 255];
        let buf = build_drgb(2, 1, &pixels);
        let (w, h, data) = decode_dios_rgba(&buf).expect("valid DRGB must decode");
        assert_eq!((w, h), (2, 1));
        assert_eq!(data, &pixels);
    }

    #[test]
    fn rejects_invalid_magic_truncated_and_oversized() {
        assert!(decode_dios_rgba(b"PNG!12345678").is_none());
        assert!(decode_dios_rgba(b"DRGB").is_none());

        let mut truncated = build_drgb(2, 2, &[0; 12]);
        assert!(decode_dios_rgba(&truncated).is_none());
        truncated.extend_from_slice(&[0; 4]);
        assert!(decode_dios_rgba(&truncated).is_some());

        let oversized = build_drgb(DRGB_MAX_DIM + 1, 1, &[]);
        assert!(decode_dios_rgba(&oversized).is_none());
        let zero_dim = build_drgb(0, 4, &[]);
        assert!(decode_dios_rgba(&zero_dim).is_none());
    }
}
