//! Native `ASurfaceControl` overlay layer hierarchy for `DIOSBridge`.
//!
//! On Android (`target_os = "android"`), binds directly to NDK `libandroid.so`
//! (`<android/surface_control.h>`) to maintain a deterministic Z-ordered
//! `ASurfaceControl` subtree for `StatusBar`, `HoneycombBar`, `Panels`,
//! `InCall`, and `Lockscreen`. On host targets, provides a deterministic mock
//! for unit-testing Z-order, visibility transitions, and clean `Drop`.

use dios_shell::OverlayLayerMask;

/// Logical system overlay layers managed via `ASurfaceControl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverlayLayerKind {
    StatusBar = 0,
    HoneycombBar = 1,
    Panels = 2,
    InCall = 3,
    Lockscreen = 4,
}

impl OverlayLayerKind {
    pub const ALL: [Self; 5] = [
        Self::StatusBar,
        Self::HoneycombBar,
        Self::Panels,
        Self::InCall,
        Self::Lockscreen,
    ];

    /// SurfaceFlinger Z-order relative to `dios_overlay_root`.
    pub const fn z_order(self) -> i32 {
        match self {
            Self::StatusBar => 100,
            Self::HoneycombBar => 110,
            Self::Panels => 150,
            Self::InCall => 200,
            Self::Lockscreen => 300,
        }
    }

    pub const fn debug_name(self) -> &'static [u8] {
        match self {
            Self::StatusBar => b"dios_statusbar\0",
            Self::HoneycombBar => b"dios_honeycomb_bar\0",
            Self::Panels => b"dios_panels\0",
            Self::InCall => b"dios_incall\0",
            Self::Lockscreen => b"dios_lockscreen\0",
        }
    }

    pub const fn is_visible_in(self, mask: OverlayLayerMask) -> bool {
        match self {
            Self::StatusBar => mask.statusbar,
            Self::HoneycombBar => mask.honeycomb_bar,
            Self::Panels => mask.panels,
            Self::InCall => mask.incall,
            Self::Lockscreen => mask.lockscreen,
        }
    }
}

#[cfg(target_os = "android")]
mod imp {
    use std::ffi::{c_char, c_void};

    use dios_shell::OverlayLayerMask;

    use super::OverlayLayerKind;

    #[repr(C)]
    struct ANativeWindow {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct ASurfaceControl {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct ASurfaceTransaction {
        _private: [u8; 0],
    }

    const VISIBILITY_HIDE: i8 = 0;
    const VISIBILITY_SHOW: i8 = 1;
    const TRANSPARENCY_TRANSLUCENT: i8 = 1;

    #[link(name = "android")]
    unsafe extern "C" {
        fn ASurfaceControl_createFromWindow(
            parent: *mut ANativeWindow,
            debug_name: *const c_char,
        ) -> *mut ASurfaceControl;
        fn ASurfaceControl_create(
            parent: *mut ASurfaceControl,
            debug_name: *const c_char,
        ) -> *mut ASurfaceControl;
        fn ASurfaceControl_release(surface_control: *mut ASurfaceControl);

        fn ASurfaceTransaction_create() -> *mut ASurfaceTransaction;
        fn ASurfaceTransaction_delete(transaction: *mut ASurfaceTransaction);
        fn ASurfaceTransaction_apply(transaction: *mut ASurfaceTransaction);
        fn ASurfaceTransaction_setVisibility(
            transaction: *mut ASurfaceTransaction,
            surface_control: *mut ASurfaceControl,
            visibility: i8,
        );
        fn ASurfaceTransaction_setZOrder(
            transaction: *mut ASurfaceTransaction,
            surface_control: *mut ASurfaceControl,
            z_order: i32,
        );
        fn ASurfaceTransaction_setBufferTransparency(
            transaction: *mut ASurfaceTransaction,
            surface_control: *mut ASurfaceControl,
            transparency: i8,
        );
    }

    /// Native `ASurfaceControl` hierarchy anchored to an `ANativeWindow`.
    pub struct ASurfaceOverlayHierarchy {
        root: *mut ASurfaceControl,
        children: [*mut ASurfaceControl; 5],
        last_mask: Option<OverlayLayerMask>,
    }

    impl ASurfaceOverlayHierarchy {
        /// Creates the `dios_overlay_root` `ASurfaceControl` and child layer controls.
        ///
        /// # Safety
        /// `native_window` must be a valid non-null `ANativeWindow*` for the lifetime
        /// of this call.
        pub unsafe fn from_native_window(native_window: *mut c_void) -> Result<Self, String> {
            if native_window.is_null() {
                return Err("ANativeWindow pointer is null".to_string());
            }
            let win = native_window.cast::<ANativeWindow>();
            let root = unsafe {
                ASurfaceControl_createFromWindow(win, b"dios_overlay_root\0".as_ptr().cast())
            };
            if root.is_null() {
                return Err("ASurfaceControl_createFromWindow returned null".to_string());
            }

            let mut children = [std::ptr::null_mut(); 5];
            let txn = unsafe { ASurfaceTransaction_create() };
            if !txn.is_null() {
                unsafe {
                    ASurfaceTransaction_setVisibility(txn, root, VISIBILITY_SHOW);
                    ASurfaceTransaction_setBufferTransparency(txn, root, TRANSPARENCY_TRANSLUCENT);
                }
            }

            for kind in OverlayLayerKind::ALL {
                let child =
                    unsafe { ASurfaceControl_create(root, kind.debug_name().as_ptr().cast()) };
                children[kind as usize] = child;
                if !txn.is_null() && !child.is_null() {
                    unsafe {
                        ASurfaceTransaction_setZOrder(txn, child, kind.z_order());
                        ASurfaceTransaction_setVisibility(txn, child, VISIBILITY_HIDE);
                        ASurfaceTransaction_setBufferTransparency(
                            txn,
                            child,
                            TRANSPARENCY_TRANSLUCENT,
                        );
                    }
                }
            }

            if !txn.is_null() {
                unsafe {
                    ASurfaceTransaction_apply(txn);
                    ASurfaceTransaction_delete(txn);
                }
            }

            Ok(Self {
                root,
                children,
                last_mask: None,
            })
        }

        /// Applies layer visibility updates via a single `ASurfaceTransaction` when changed.
        pub fn apply_layer_mask(&mut self, mask: OverlayLayerMask) {
            if self.last_mask == Some(mask) {
                return;
            }
            let txn = unsafe { ASurfaceTransaction_create() };
            if txn.is_null() {
                return;
            }
            for kind in OverlayLayerKind::ALL {
                let child = self.children[kind as usize];
                if !child.is_null() {
                    let vis = if kind.is_visible_in(mask) {
                        VISIBILITY_SHOW
                    } else {
                        VISIBILITY_HIDE
                    };
                    unsafe {
                        ASurfaceTransaction_setVisibility(txn, child, vis);
                    }
                }
            }
            unsafe {
                ASurfaceTransaction_apply(txn);
                ASurfaceTransaction_delete(txn);
            }
            self.last_mask = Some(mask);
        }
    }

    impl Drop for ASurfaceOverlayHierarchy {
        fn drop(&mut self) {
            for child in &mut self.children {
                if !child.is_null() {
                    unsafe { ASurfaceControl_release(*child) };
                    *child = std::ptr::null_mut();
                }
            }
            if !self.root.is_null() {
                unsafe { ASurfaceControl_release(self.root) };
                self.root = std::ptr::null_mut();
            }
        }
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    use std::ffi::c_void;

    use dios_shell::OverlayLayerMask;

    use super::OverlayLayerKind;

    /// Deterministic host mock for `ASurfaceOverlayHierarchy` used in unit tests.
    pub struct ASurfaceOverlayHierarchy {
        pub z_orders: [i32; 5],
        pub visibility: [bool; 5],
        pub transaction_count: usize,
        pub released: bool,
        last_mask: Option<OverlayLayerMask>,
    }

    impl ASurfaceOverlayHierarchy {
        /// # Safety
        /// Host mock accepts any non-null sentinel pointer (or null check).
        pub unsafe fn from_native_window(native_window: *mut c_void) -> Result<Self, String> {
            if native_window.is_null() {
                return Err("ANativeWindow pointer is null".to_string());
            }
            let mut z_orders = [0; 5];
            for kind in OverlayLayerKind::ALL {
                z_orders[kind as usize] = kind.z_order();
            }
            Ok(Self {
                z_orders,
                visibility: [false; 5],
                transaction_count: 1,
                released: false,
                last_mask: None,
            })
        }

        pub fn apply_layer_mask(&mut self, mask: OverlayLayerMask) {
            if self.last_mask == Some(mask) {
                return;
            }
            for kind in OverlayLayerKind::ALL {
                self.visibility[kind as usize] = kind.is_visible_in(mask);
            }
            self.transaction_count += 1;
            self.last_mask = Some(mask);
        }
    }

    impl Drop for ASurfaceOverlayHierarchy {
        fn drop(&mut self) {
            self.visibility = [false; 5];
            self.released = true;
        }
    }
}

pub use imp::ASurfaceOverlayHierarchy;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asurface_overlay_hierarchy_tracks_zorder_visibility_and_drop() {
        let sentinel = std::ptr::dangling_mut::<std::ffi::c_void>();
        let mut hierarchy = unsafe { ASurfaceOverlayHierarchy::from_native_window(sentinel) }
            .expect("non-null sentinel should succeed");

        assert_eq!(
            hierarchy.z_orders[OverlayLayerKind::StatusBar as usize],
            100
        );
        assert_eq!(
            hierarchy.z_orders[OverlayLayerKind::HoneycombBar as usize],
            110
        );
        assert_eq!(hierarchy.z_orders[OverlayLayerKind::Panels as usize], 150);
        assert_eq!(hierarchy.z_orders[OverlayLayerKind::InCall as usize], 200);
        assert_eq!(
            hierarchy.z_orders[OverlayLayerKind::Lockscreen as usize],
            300
        );
        assert_eq!(hierarchy.transaction_count, 1);

        let mask = OverlayLayerMask {
            statusbar: true,
            honeycomb_bar: true,
            panels: false,
            incall: true,
            lockscreen: false,
        };
        hierarchy.apply_layer_mask(mask);
        assert_eq!(hierarchy.transaction_count, 2);
        assert!(hierarchy.visibility[OverlayLayerKind::StatusBar as usize]);
        assert!(hierarchy.visibility[OverlayLayerKind::HoneycombBar as usize]);
        assert!(!hierarchy.visibility[OverlayLayerKind::Panels as usize]);
        assert!(hierarchy.visibility[OverlayLayerKind::InCall as usize]);
        assert!(!hierarchy.visibility[OverlayLayerKind::Lockscreen as usize]);

        // Redundant mask should be a no-op without issuing a new transaction
        hierarchy.apply_layer_mask(mask);
        assert_eq!(hierarchy.transaction_count, 2);

        drop(hierarchy);
    }

    #[test]
    fn asurface_overlay_hierarchy_rejects_null_window() {
        let res = unsafe { ASurfaceOverlayHierarchy::from_native_window(std::ptr::null_mut()) };
        assert!(res.is_err());
    }

    #[test]
    fn asurface_overlay_zorders_are_strictly_monotonic_and_handle_aod_lockscreen() {
        let z: Vec<i32> = OverlayLayerKind::ALL.iter().map(|k| k.z_order()).collect();
        assert_eq!(z, vec![100, 110, 150, 200, 300]);
        for pair in z.windows(2) {
            assert!(pair[0] < pair[1]);
        }

        let sentinel = std::ptr::dangling_mut::<std::ffi::c_void>();
        let mut h =
            unsafe { ASurfaceOverlayHierarchy::from_native_window(sentinel) }.expect("init");
        h.apply_layer_mask(OverlayLayerMask {
            statusbar: false,
            honeycomb_bar: false,
            panels: false,
            incall: false,
            lockscreen: true,
        });
        assert!(!h.visibility[OverlayLayerKind::StatusBar as usize]);
        assert!(h.visibility[OverlayLayerKind::Lockscreen as usize]);
    }
}
