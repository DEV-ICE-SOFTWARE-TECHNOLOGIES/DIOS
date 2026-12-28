// SPDX-License-Identifier: Apache-2.0
//! Verbatim Apache-2.0 AOSP-17 (`android-17.0.0_r2`) VectorDrawable path data.
//!
//! Zero-Blob strategy: pure text SVG `pathData` strings rasterized at startup
//! by `dios-render::icon_atlas` (`tiny-skia`) into a single HiDPI RGBA8 atlas.

use crate::icons::CarbonIcon;

#[derive(Debug, Clone, Copy)]
pub struct VectorPathDef {
    pub d: &'static str,
    pub even_odd: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct VectorIconDef {
    pub viewport_w: f32,
    pub viewport_h: f32,
    pub paths: &'static [VectorPathDef],
}

pub const AOSP_VECTOR_ICONS: &[(CarbonIcon, VectorIconDef)] = &[
    // Source: frameworks/base/core/res/res/drawable/ic_wifi_signal_4.xml
    (
        CarbonIcon::Wifi,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M24,7.39L12,22L0,7.39C2.97,4.08,7.25,2,12,2S21.03,4.08,24,7.39z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_signal_cellular_4_4_bar.xml
    (
        CarbonIcon::Signal,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M22,2L2,22h20V2L22,2z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_settings_battery_filled.xml
    (
        CarbonIcon::Battery,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M320,880Q303,880 291.5,868.5Q280,857 280,840L280,200Q280,183 291.5,171.5Q303,160 320,160L400,160L400,80L560,80L560,160L640,160Q657,160 668.5,171.5Q680,183 680,200L680,840Q680,857 668.5,868.5Q657,880 640,880L320,880Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_qs_battery_saver.xml
    (
        CarbonIcon::BatterySaver,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M16.67,4H14.5V2h-5v2H7.33C6.6,4 6,4.6 6,5.33V15v5.67C6,21.4 6.6,22 7.33,22h9.33C17.4,22 18,21.4 18,20.67V15V5.33C18,4.6 17.4,4 16.67,4zM16,15v5H8v-5V6h8V15z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M15,12l-2,0l0,-2l-2,0l0,2l-2,0l0,2l2,0l0,2l2,0l0,-2l2,0z",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_qs_bluetooth.xml
    (
        CarbonIcon::Bluetooth,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M17.71,7.71L12,2h-1v7.59L6.41,5 5,6.41 10.59,12 5,17.59 6.41,19 11,14.41L11,22h1l5.71,-5.71 -4.3,-4.29 4.3,-4.29zM13,5.83l1.88,1.88L13,9.59L13,5.83zM14.88,16.29L13,18.17v-3.76l1.88,1.88z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_zen_priority_modes.xml
    (
        CarbonIcon::DoNotDisturb,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M320,520L640,520Q657,520 668.5,508.5Q680,497 680,480Q680,463 668.5,451.5Q657,440 640,440L320,440Q303,440 291.5,451.5Q280,463 280,480Q280,497 291.5,508.5Q303,520 320,520ZM480,880Q397,880 324,848.5Q251,817 197,763Q143,709 111.5,636Q80,563 80,480Q80,397 111.5,324Q143,251 197,197Q251,143 324,111.5Q397,80 480,80Q563,80 636,111.5Q709,143 763,197Q817,251 848.5,324Q880,397 880,480Q880,563 848.5,636Q817,709 763,763Q709,817 636,848.5Q563,880 480,880Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_alarm.xml
    (
        CarbonIcon::Alarm,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M520,504L520,360Q520,343 508.5,331.5Q497,320 480,320Q463,320 451.5,331.5Q440,343 440,360L440,519Q440,527 443,534.5Q446,542 452,548L564,660Q575,671 592,671Q609,671 620,660Q631,649 631,632Q631,615 620,604L520,504ZM480,880Q405,880 339.5,851.5Q274,823 225.5,774.5Q177,726 148.5,660.5Q120,595 120,520Q120,445 148.5,379.5Q177,314 225.5,265.5Q274,217 339.5,188.5Q405,160 480,160Q555,160 620.5,188.5Q686,217 734.5,265.5Q783,314 811.5,379.5Q840,445 840,520Q840,595 811.5,660.5Q783,726 734.5,774.5Q686,823 620.5,851.5Q555,880 480,880ZM82,292Q71,281 71,264Q71,247 82,236L196,122Q207,111 224,111Q241,111 252,122Q263,133 263,150Q263,167 252,178L138,292Q127,303 110,303Q93,303 82,292ZM878,292Q867,303 850,303Q833,303 822,292L708,178Q697,167 697,150Q697,133 708,122Q719,111 736,111Q753,111 764,122L878,236Q889,247 889,264Q889,281 878,292Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_notifications_filled.xml
    (
        CarbonIcon::Bell,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M160,760L160,680L240,680L240,400Q240,317 290,252.5Q340,188 420,168L420,140Q420,115 437.5,97.5Q455,80 480,80Q505,80 522.5,97.5Q540,115 540,140L540,168Q620,188 670,252.5Q720,317 720,400L720,680L800,680L800,760L160,760ZM480,880Q447,880 423.5,856.5Q400,833 400,800L560,800Q560,833 536.5,856.5Q513,880 480,880Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_volume_ringer_vibrate.xml
    (
        CarbonIcon::BellVibrate,
        VectorIconDef {
            viewport_w: 17.0,
            viewport_h: 17.0,
            paths: &[
                VectorPathDef {
                    d: "M11.31,2.917H5.31C4.757,2.917 4.31,3.365 4.31,3.917V13.917C4.31,14.469 4.757,14.917 5.31,14.917H11.31C11.862,14.917 12.31,14.469 12.31,13.917V3.917C12.31,3.365 11.862,2.917 11.31,2.917Z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M14.56,5.917C14.15,5.917 13.81,6.257 13.81,6.667V11.167C13.81,11.577 14.15,11.917 14.56,11.917C14.97,11.917 15.31,11.577 15.31,11.167V6.667C15.31,6.257 14.97,5.917 14.56,5.917Z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M2.06,5.917C1.65,5.917 1.31,6.257 1.31,6.667V11.167C1.31,11.577 1.65,11.917 2.06,11.917C2.47,11.917 2.81,11.577 2.81,11.167V6.667C2.81,6.257 2.47,5.917 2.06,5.917Z",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_volume_ringer_mute.xml
    (
        CarbonIcon::BellOff,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M12,22c1.1,0 2,-0.9 2,-2h-4C10,21.1 10.9,22 12,22z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M16,16L2.81,2.81L1.39,4.22l4.85,4.85C6.09,9.68 6,10.33 6,11v6H4v2h12.17l3.61,3.61l1.41,-1.41L16,16zM8,17c0,0 0.01,-6.11 0.01,-6.16L14.17,17H8z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M12,6.5c2.49,0 4,2.02 4,4.5v2.17l2,2V11c0,-3.07 -1.63,-5.64 -4.5,-6.32V4c0,-0.83 -0.67,-1.5 -1.5,-1.5S10.5,3.17 10.5,4v0.68C9.72,4.86 9.05,5.2 8.46,5.63L9.93,7.1C10.51,6.73 11.2,6.5 12,6.5z",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_qs_flashlight.xml
    (
        CarbonIcon::TorchLamp,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M18,2H6v6l2,3v11h8V11l2,-3L18,2zM16,4l0,1H8V4H16zM14,10.4V20h-4v-9.61l-2,-3V7h8l0,0.39L14,10.4z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M12,14m-1.5,0a1.5,1.5 0,1 1,3 0a1.5,1.5 0,1 1,-3 0",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_qs_flashlight.xml
    (
        CarbonIcon::Flashlight,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M18,2H6v6l2,3v11h8V11l2,-3L18,2zM16,4l0,1H8V4H16zM14,10.4V20h-4v-9.61l-2,-3V7h8l0,0.39L14,10.4z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M12,14m-1.5,0a1.5,1.5 0,1 1,3 0a1.5,1.5 0,1 1,-3 0",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_qs_auto_rotate.xml
    (
        CarbonIcon::AutoRotate,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M7.4,10.94H2.45V5.99l2,0.01v1.53l4.61,-4.61c0.64,-0.64 1.67,-0.66 2.29,-0.04l8.18,8.18h-2.83l-6.48,-6.48L5.86,8.95H7.4V10.94zM16.6,13.06l0.01,2h1.53l-4.36,4.36l-6.48,-6.48H4.46l8.19,8.19c0.62,0.62 1.65,0.6 2.29,-0.04l4.61,-4.61l0.01,0.01v1.53h1.99v-4.95H16.6z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_qs_airplane.xml
    (
        CarbonIcon::Airplane,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M21,16v-2l-8-5V3.5C13,2.67,12.33,2,11.5,2S10,2.67,10,3.5V9l-8,5v2l8-2.5V19l-2,1.5V22l3.5-1l3.5,1v-1.5L13,19v-5.5L21,16z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_location.xml
    (
        CarbonIcon::Location,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M480,880q-14,0 -24,-8t-15,-21q-19,-56 -47.5,-105T314,631q-51,-66 -82.5,-126T200,360q0,-117 81.5,-198.5T480,80q117,0 198.5,81.5T760,360q0,91 -34.5,151.5T646,631q-54,72 -81.5,119.5T519,851q-5,14 -15.5,21.5T480,880ZM480,460q42,0 71,-29t29,-71q0,-42 -29,-71t-71,-29q-42,0 -71,29t-29,71q0,42 29,71t71,29Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_qs_ui_mode_night.xml
    (
        CarbonIcon::Contrast,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M12,22C17.52,22 22,17.52 22,12 22,6.48 17.52,2 12,2 6.48,2 2,6.48 2,12 2,17.52 6.48,22 12,22ZM12,3.915c3.889,0 8,4.005 8,8.085 0,4.08 -3.927,7.992 -7.928,7.992z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_screenshot.xml
    (
        CarbonIcon::Screenshot,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M17,1.01L7,1C5.9,1 5,1.9 5,3v18c0,1.1 0.9,2 2,2h10c1.1,0 2,-0.9 2,-2V3C19,1.9 18.1,1.01 17,1.01zM17,21H7l0,-1h10V21zM17,18H7V6h10V18zM17,4H7V3h10V4z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M9.5,8.5l2.5,0l0,-1.5l-2.5,0l-1.5,0l0,1.5l0,2.5l1.5,0z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M12,17l2.5,0l1.5,0l0,-1.5l0,-2.5l-1.5,0l0,2.5l-2.5,0z",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_brightness_medium.xml
    (
        CarbonIcon::BrightnessAuto,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M346,800L240,800Q207,800 183.5,776.5Q160,753 160,720L160,614L83,536Q72,524 66,509.5Q60,495 60,480Q60,465 66,450.5Q72,436 83,424L160,346L160,240Q160,207 183.5,183.5Q207,160 240,160L346,160L424,83Q436,72 450.5,66Q465,60 480,60Q495,60 509.5,66Q524,72 536,83L614,160L720,160Q753,160 776.5,183.5Q800,207 800,240L800,346L877,424Q888,436 894,450.5Q900,465 900,480Q900,495 894,509.5Q888,524 877,536L800,614L800,720Q800,753 776.5,776.5Q753,800 720,800L614,800L536,877Q524,888 509.5,894Q495,900 480,900Q465,900 450.5,894Q436,888 424,877L346,800ZM380,720L480,820Q480,820 480,820Q480,820 480,820L580,720L720,720Q720,720 720,720Q720,720 720,720L720,580L820,480Q820,480 820,480Q820,480 820,480L720,380L720,240Q720,240 720,240Q720,240 720,240L580,240L480,140Q480,140 480,140Q480,140 480,140L380,240L240,240Q240,240 240,240Q240,240 240,240L240,380L140,480Q140,480 140,480Q140,480 140,480L240,580L240,720Q240,720 240,720Q240,720 240,720L380,720ZM480,680Q563,680 621.5,621.5Q680,563 680,480Q680,397 621.5,338.5Q563,280 480,280L480,680Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_settings_display_filled.xml
    (
        CarbonIcon::Sun,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M480,932L346,800L160,800L160,614L28,480L160,346L160,160L346,160L480,28L614,160L800,160L800,346L932,480L800,614L800,800L614,800L480,932ZM480,820L580,720L720,720L720,580L820,480L720,380L720,240L580,240L480,140L380,240L240,240L240,380L140,480L240,580L240,720L380,720L480,820ZM480,680Q563,680 621.5,621.5Q680,563 680,480Q680,397 621.5,338.5Q563,280 480,280L480,680Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_mode_edit.xml
    (
        CarbonIcon::EditPen,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M20.41,4.94l-1.35,-1.35c-0.78,-0.78 -2.05,-0.78 -2.83,0l0,0L3,16.82V21h4.18L20.41,7.77C21.2,6.99 21.2,5.72 20.41,4.94zM6.41,19.06L5,19v-1.36l9.82,-9.82l1.41,1.41L6.41,19.06z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_settings.xml
    (
        CarbonIcon::Gear,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M13.85,22.25h-3.7c-0.74,0 -1.36,-0.54 -1.45,-1.27l-0.27,-1.89c-0.27,-0.14 -0.53,-0.29 -0.79,-0.46l-1.8,0.72c-0.7,0.26 -1.47,-0.03 -1.81,-0.65L2.2,15.53c-0.35,-0.66 -0.2,-1.44 0.36,-1.88l1.53,-1.19c-0.01,-0.15 -0.02,-0.3 -0.02,-0.46c0,-0.15 0.01,-0.31 0.02,-0.46l-1.52,-1.19C1.98,9.9 1.83,9.09 2.2,8.47l1.85,-3.19c0.34,-0.62 1.11,-0.9 1.79,-0.63l1.81,0.73c0.26,-0.17 0.52,-0.32 0.78,-0.46l0.27,-1.91c0.09,-0.7 0.71,-1.25 1.44,-1.25h3.7c0.74,0 1.36,0.54 1.45,1.27l0.27,1.89c0.27,0.14 0.53,0.29 0.79,0.46l1.8,-0.72c0.71,-0.26 1.48,0.03 1.82,0.65l1.84,3.18c0.36,0.66 0.2,1.44 -0.36,1.88l-1.52,1.19c0.01,0.15 0.02,0.3 0.02,0.46s-0.01,0.31 -0.02,0.46l1.52,1.19c0.56,0.45 0.72,1.23 0.37,1.86l-1.86,3.22c-0.34,0.62 -1.11,0.9 -1.8,0.63l-1.8,-0.72c-0.26,0.17 -0.52,0.32 -0.78,0.46l-0.27,1.91C15.21,21.71 14.59,22.25 13.85,22.25zM13.32,20.72c0,0.01 0,0.01 0,0.02L13.32,20.72zM10.68,20.7l0,0.02C10.69,20.72 10.69,20.71 10.68,20.7zM10.62,20.25h2.76l0.37,-2.55l0.53,-0.22c0.44,-0.18 0.88,-0.44 1.34,-0.78l0.45,-0.34l2.38,0.96l1.38,-2.4l-2.03,-1.58l0.07,-0.56c0.03,-0.26 0.06,-0.51 0.06,-0.78c0,-0.27 -0.03,-0.53 -0.06,-0.78l-0.07,-0.56l2.03,-1.58l-1.39,-2.4l-2.39,0.96l-0.45,-0.35c-0.42,-0.32 -0.87,-0.58 -1.33,-0.77L13.75,6.3l-0.37,-2.55h-2.76L10.25,6.3L9.72,6.51C9.28,6.7 8.84,6.95 8.38,7.3L7.93,7.63L5.55,6.68L4.16,9.07l2.03,1.58l-0.07,0.56C6.09,11.47 6.06,11.74 6.06,12c0,0.26 0.02,0.53 0.06,0.78l0.07,0.56l-2.03,1.58l1.38,2.4l2.39,-0.96l0.45,0.35c0.43,0.33 0.86,0.58 1.33,0.77l0.53,0.22L10.62,20.25zM18.22,17.72c0,0.01 -0.01,0.02 -0.01,0.03L18.22,17.72zM5.77,17.71l0.01,0.02C5.78,17.72 5.77,17.71 5.77,17.71zM3.93,9.47L3.93,9.47C3.93,9.47 3.93,9.47 3.93,9.47zM18.22,6.27c0,0.01 0.01,0.02 0.01,0.02L18.22,6.27zM5.79,6.25L5.78,6.27C5.78,6.27 5.79,6.26 5.79,6.25zM13.31,3.28c0,0.01 0,0.01 0,0.02L13.31,3.28zM10.69,3.26l0,0.02C10.69,3.27 10.69,3.27 10.69,3.26z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M12,12m-3.5,0a3.5,3.5 0,1 1,7 0a3.5,3.5 0,1 1,-7 0",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_settings.xml
    (
        CarbonIcon::Settings,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M13.85,22.25h-3.7c-0.74,0 -1.36,-0.54 -1.45,-1.27l-0.27,-1.89c-0.27,-0.14 -0.53,-0.29 -0.79,-0.46l-1.8,0.72c-0.7,0.26 -1.47,-0.03 -1.81,-0.65L2.2,15.53c-0.35,-0.66 -0.2,-1.44 0.36,-1.88l1.53,-1.19c-0.01,-0.15 -0.02,-0.3 -0.02,-0.46c0,-0.15 0.01,-0.31 0.02,-0.46l-1.52,-1.19C1.98,9.9 1.83,9.09 2.2,8.47l1.85,-3.19c0.34,-0.62 1.11,-0.9 1.79,-0.63l1.81,0.73c0.26,-0.17 0.52,-0.32 0.78,-0.46l0.27,-1.91c0.09,-0.7 0.71,-1.25 1.44,-1.25h3.7c0.74,0 1.36,0.54 1.45,1.27l0.27,1.89c0.27,0.14 0.53,0.29 0.79,0.46l1.8,-0.72c0.71,-0.26 1.48,0.03 1.82,0.65l1.84,3.18c0.36,0.66 0.2,1.44 -0.36,1.88l-1.52,1.19c0.01,0.15 0.02,0.3 0.02,0.46s-0.01,0.31 -0.02,0.46l1.52,1.19c0.56,0.45 0.72,1.23 0.37,1.86l-1.86,3.22c-0.34,0.62 -1.11,0.9 -1.8,0.63l-1.8,-0.72c-0.26,0.17 -0.52,0.32 -0.78,0.46l-0.27,1.91C15.21,21.71 14.59,22.25 13.85,22.25zM13.32,20.72c0,0.01 0,0.01 0,0.02L13.32,20.72zM10.68,20.7l0,0.02C10.69,20.72 10.69,20.71 10.68,20.7zM10.62,20.25h2.76l0.37,-2.55l0.53,-0.22c0.44,-0.18 0.88,-0.44 1.34,-0.78l0.45,-0.34l2.38,0.96l1.38,-2.4l-2.03,-1.58l0.07,-0.56c0.03,-0.26 0.06,-0.51 0.06,-0.78c0,-0.27 -0.03,-0.53 -0.06,-0.78l-0.07,-0.56l2.03,-1.58l-1.39,-2.4l-2.39,0.96l-0.45,-0.35c-0.42,-0.32 -0.87,-0.58 -1.33,-0.77L13.75,6.3l-0.37,-2.55h-2.76L10.25,6.3L9.72,6.51C9.28,6.7 8.84,6.95 8.38,7.3L7.93,7.63L5.55,6.68L4.16,9.07l2.03,1.58l-0.07,0.56C6.09,11.47 6.06,11.74 6.06,12c0,0.26 0.02,0.53 0.06,0.78l0.07,0.56l-2.03,1.58l1.38,2.4l2.39,-0.96l0.45,0.35c0.43,0.33 0.86,0.58 1.33,0.77l0.53,0.22L10.62,20.25zM18.22,17.72c0,0.01 -0.01,0.02 -0.01,0.03L18.22,17.72zM5.77,17.71l0.01,0.02C5.78,17.72 5.77,17.71 5.77,17.71zM3.93,9.47L3.93,9.47C3.93,9.47 3.93,9.47 3.93,9.47zM18.22,6.27c0,0.01 0.01,0.02 0.01,0.02L18.22,6.27zM5.79,6.25L5.78,6.27C5.78,6.27 5.79,6.26 5.79,6.25zM13.31,3.28c0,0.01 0,0.01 0,0.02L13.31,3.28zM10.69,3.26l0,0.02C10.69,3.27 10.69,3.27 10.69,3.26z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M12,12m-3.5,0a3.5,3.5 0,1 1,7 0a3.5,3.5 0,1 1,-7 0",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_lock_power_off_round.xml
    (
        CarbonIcon::Power,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M480,880Q397,880 324,848.5Q251,817 197,763Q143,709 111.5,636Q80,563 80,480Q80,407 104.5,341.5Q129,276 172,224Q183,210 198.5,211Q214,212 225,222Q236,232 239.5,248Q243,264 229,281Q197,322 178.5,372.5Q160,423 160,480Q160,614 253,707Q346,800 480,800Q614,800 707,707Q800,614 800,480Q800,423 781.5,372.5Q763,322 731,281Q717,264 720.5,248Q724,232 735,222Q746,212 761.5,211Q777,210 788,224Q831,276 855.5,341.5Q880,407 880,480Q880,563 848.5,636Q817,709 763,763Q709,817 636,848.5Q563,880 480,880ZM480,520Q463,520 451.5,508.5Q440,497 440,480L440,120Q440,103 451.5,91.5Q463,80 480,80Q497,80 508.5,91.5Q520,103 520,120L520,480Q520,497 508.5,508.5Q497,520 480,520Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_restart_round.xml
    (
        CarbonIcon::Restart,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M393,828Q290,799 225,714.5Q160,630 160,520Q160,463 179,411.5Q198,360 233,317Q244,305 260,304.5Q276,304 289,317Q300,328 300.5,344Q301,360 290,374Q266,405 253,442Q240,479 240,520Q240,601 287.5,664.5Q335,728 410,751Q423,755 431.5,766Q440,777 440,790Q440,810 426,821.5Q412,833 393,828ZM567,828Q548,833 534,821Q520,809 520,789Q520,777 528.5,766Q537,755 550,751Q625,727 672.5,664Q720,601 720,520Q720,420 650,350Q580,280 480,280L477,280L493,296Q504,307 504,324Q504,341 493,352Q482,363 465,363Q448,363 437,352L353,268Q347,262 344.5,255Q342,248 342,240Q342,232 344.5,225Q347,218 353,212L437,128Q448,117 465,117Q482,117 493,128Q504,139 504,156Q504,173 493,184L477,200L480,200Q614,200 707,293Q800,386 800,520Q800,629 735,714Q670,799 567,828Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_restart_round.xml
    (
        CarbonIcon::Refresh,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M393,828Q290,799 225,714.5Q160,630 160,520Q160,463 179,411.5Q198,360 233,317Q244,305 260,304.5Q276,304 289,317Q300,328 300.5,344Q301,360 290,374Q266,405 253,442Q240,479 240,520Q240,601 287.5,664.5Q335,728 410,751Q423,755 431.5,766Q440,777 440,790Q440,810 426,821.5Q412,833 393,828ZM567,828Q548,833 534,821Q520,809 520,789Q520,777 528.5,766Q537,755 550,751Q625,727 672.5,664Q720,601 720,520Q720,420 650,350Q580,280 480,280L477,280L493,296Q504,307 504,324Q504,341 493,352Q482,363 465,363Q448,363 437,352L353,268Q347,262 344.5,255Q342,248 342,240Q342,232 344.5,225Q347,218 353,212L437,128Q448,117 465,117Q482,117 493,128Q504,139 504,156Q504,173 493,184L477,200L480,200Q614,200 707,293Q800,386 800,520Q800,629 735,714Q670,799 567,828Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_lock_lockdown_round.xml
    (
        CarbonIcon::Lock,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M240,880Q207,880 183.5,856.5Q160,833 160,800L160,400Q160,367 183.5,343.5Q207,320 240,320L280,320L280,240Q280,157 338.5,98.5Q397,40 480,40Q563,40 621.5,98.5Q680,157 680,240L680,320L720,320Q753,320 776.5,343.5Q800,367 800,400L800,800Q800,833 776.5,856.5Q753,880 720,880L240,880ZM480,680Q513,680 536.5,656.5Q560,633 560,600Q560,567 536.5,543.5Q513,520 480,520Q447,520 423.5,543.5Q400,567 400,600Q400,633 423.5,656.5Q447,680 480,680ZM360,320L600,320L600,240Q600,190 565,155Q530,120 480,120Q430,120 395,155Q360,190 360,240L360,320Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_faster_emergency.xml
    (
        CarbonIcon::EmergencyStar,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M19,3H5C3.9,3,3.01,3.9,3.01,5L3,19c0,1.1,0.9,2,2,2h14c1.1,0,2-0.9,2-2V5C21,3.9,20.1,3,19,3z M19,19L5,19V5h14V19z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M 10.5 17 L 13.5 17 L 13.5 13.5 L 17 13.5 L 17 10.5 L 13.5 10.5 L 13.5 7 L 10.5 7 L 10.5 10.5 L 7 10.5 L 7 13.5 L 10.5 13.5 Z",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_volume_media.xml
    (
        CarbonIcon::MusicNote,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M12 3l0.01 10.55c-0.59-0.34-1.27-0.55-2-0.55C7.79 13 6 14.79 6 17s1.79 4 4.01 4S14 19.21 14 17V7h4V3h-6z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_tuner.xml
    (
        CarbonIcon::Sliders,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M440,840L440,600L520,600L520,680L840,680L840,760L520,760L520,840L440,840ZM120,760L120,680L360,680L360,760L120,760ZM280,600L280,520L120,520L120,440L280,440L280,360L360,360L360,600L280,600ZM440,520L440,440L840,440L840,520L440,520ZM600,360L600,120L680,120L680,200L840,200L840,280L680,280L680,360L600,360ZM120,280L120,200L520,200L520,280L120,280Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_volume_up_filled.xml
    (
        CarbonIcon::Volume,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M560,829L560,747Q650,721 705,647Q760,573 760,479Q760,385 705,311Q650,237 560,211L560,129Q684,157 762,254.5Q840,352 840,479Q840,606 762,703.5Q684,801 560,829ZM120,600L120,360L280,360L480,160L480,800L280,600L120,600ZM560,640L560,318Q607,340 633.5,384Q660,428 660,480Q660,531 633.5,574.5Q607,618 560,640Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_volume_up_filled.xml
    (
        CarbonIcon::Audio,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M560,829L560,747Q650,721 705,647Q760,573 760,479Q760,385 705,311Q650,237 560,211L560,129Q684,157 762,254.5Q840,352 840,479Q840,606 762,703.5Q684,801 560,829ZM120,600L120,360L280,360L480,160L480,800L280,600L120,600ZM560,640L560,318Q607,340 633.5,384Q660,428 660,480Q660,531 633.5,574.5Q607,618 560,640Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_apps_filled.xml
    (
        CarbonIcon::Apps,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M240,800Q207,800 183.5,776.5Q160,753 160,720Q160,687 183.5,663.5Q207,640 240,640Q273,640 296.5,663.5Q320,687 320,720Q320,753 296.5,776.5Q273,800 240,800ZM480,800Q447,800 423.5,776.5Q400,753 400,720Q400,687 423.5,663.5Q447,640 480,640Q513,640 536.5,663.5Q560,687 560,720Q560,753 536.5,776.5Q513,800 480,800ZM720,800Q687,800 663.5,776.5Q640,753 640,720Q640,687 663.5,663.5Q687,640 720,640Q753,640 776.5,663.5Q800,687 800,720Q800,753 776.5,776.5Q753,800 720,800ZM240,560Q207,560 183.5,536.5Q160,513 160,480Q160,447 183.5,423.5Q207,400 240,400Q273,400 296.5,423.5Q320,447 320,480Q320,513 296.5,536.5Q273,560 240,560ZM480,560Q447,560 423.5,536.5Q400,513 400,480Q400,447 423.5,423.5Q447,400 480,400Q513,400 536.5,423.5Q560,447 560,480Q560,513 536.5,536.5Q513,560 480,560ZM720,560Q687,560 663.5,536.5Q640,513 640,480Q640,447 663.5,423.5Q687,400 720,400Q753,400 776.5,423.5Q800,447 800,480Q800,513 776.5,536.5Q753,560 720,560ZM240,320Q207,320 183.5,296.5Q160,273 160,240Q160,207 183.5,183.5Q207,160 240,160Q273,160 296.5,183.5Q320,207 320,240Q320,273 296.5,296.5Q273,320 240,320ZM480,320Q447,320 423.5,296.5Q400,273 400,240Q400,207 423.5,183.5Q447,160 480,160Q513,160 536.5,183.5Q560,207 560,240Q560,273 536.5,296.5Q513,320 480,320ZM720,320Q687,320 663.5,296.5Q640,273 640,240Q640,207 663.5,183.5Q687,160 720,160Q753,160 776.5,183.5Q800,207 800,240Q800,273 776.5,296.5Q753,320 720,320Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_devices_other_filled.xml
    (
        CarbonIcon::Devices,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M280,800L160,800Q127,800 103.5,776.5Q80,753 80,720L80,240Q80,207 103.5,183.5Q127,160 160,160L800,160L800,240L160,240Q160,240 160,240Q160,240 160,240L160,720Q160,720 160,720Q160,720 160,720L280,720L280,800ZM440,700Q465,700 482.5,682.5Q500,665 500,640Q500,615 482.5,597.5Q465,580 440,580Q415,580 397.5,597.5Q380,615 380,640Q380,665 397.5,682.5Q415,700 440,700ZM360,800L360,729Q341,712 330.5,689Q320,666 320,640Q320,614 330.5,591Q341,568 360,551L360,480L520,480L520,551Q539,568 549.5,591Q560,614 560,640Q560,666 549.5,689Q539,712 520,729L520,800L360,800ZM840,800L640,800Q623,800 611.5,788.5Q600,777 600,760L600,400Q600,383 611.5,371.5Q623,360 640,360L840,360Q857,360 868.5,371.5Q880,383 880,400L880,760Q880,777 868.5,788.5Q857,800 840,800Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_settings_wallpaper_filled.xml
    (
        CarbonIcon::Palette,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M480,880Q398,880 325,848.5Q252,817 197.5,762.5Q143,708 111.5,635Q80,562 80,480Q80,397 112.5,324Q145,251 200.5,197Q256,143 330,111.5Q404,80 488,80Q568,80 639,107.5Q710,135 763.5,183.5Q817,232 848.5,298.5Q880,365 880,442Q880,557 810,618.5Q740,680 640,680L566,680Q557,680 553.5,685Q550,690 550,696Q550,708 565,730.5Q580,753 580,782Q580,832 552.5,856Q525,880 480,880ZM260,520Q286,520 303,503Q320,486 320,460Q320,434 303,417Q286,400 260,400Q234,400 217,417Q200,434 200,460Q200,486 217,503Q234,520 260,520ZM380,360Q406,360 423,343Q440,326 440,300Q440,274 423,257Q406,240 380,240Q354,240 337,257Q320,274 320,300Q320,326 337,343Q354,360 380,360ZM580,360Q606,360 623,343Q640,326 640,300Q640,274 623,257Q606,240 580,240Q554,240 537,257Q520,274 520,300Q520,326 537,343Q554,360 580,360ZM700,520Q726,520 743,503Q760,486 760,460Q760,434 743,417Q726,400 700,400Q674,400 657,417Q640,434 640,460Q640,486 657,503Q674,520 700,520Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_settings_security_filled.xml
    (
        CarbonIcon::Shield,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M240,880Q207,880 183.5,856.5Q160,833 160,800L160,400Q160,367 183.5,343.5Q207,320 240,320L280,320L280,240Q280,157 338.5,98.5Q397,40 480,40Q563,40 621.5,98.5Q680,157 680,240L680,320L720,320Q753,320 776.5,343.5Q800,367 800,400L800,800Q800,833 776.5,856.5Q753,880 720,880L240,880ZM480,680Q513,680 536.5,656.5Q560,633 560,600Q560,567 536.5,543.5Q513,520 480,520Q447,520 423.5,543.5Q400,567 400,600Q400,633 423.5,656.5Q447,680 480,680ZM360,320L600,320L600,240Q600,190 565,155Q530,120 480,120Q430,120 395,155Q360,190 360,240L360,320Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_info_outline_24.xml
    (
        CarbonIcon::InfoCircle,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M11,17h2v-6h-2v6zM12,2C6.48,2 2,6.48 2,12s4.48,10 10,10 10,-4.48 10,-10S17.52,2 12,2zM12,20c-4.41,0 -8,-3.59 -8,-8s3.59,-8 8,-8 8,3.59 8,8 -3.59,8 -8,8zM11,9h2L13,7h-2v2z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_arrow_back.xml
    (
        CarbonIcon::ArrowLeft,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M20,11H7.83l5.59-5.59L12,4l-8,8l8,8l1.41-1.41L7.83,13H20V11z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_search_api_material.xml
    (
        CarbonIcon::Search,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M15.5,14l-0.8,0l-0.3,-0.3c1,-1.1 1.6,-2.6 1.6,-4.2C16,5.9 13.1,3 9.5,3C5.9,3 3,5.9 3,9.5S5.9,16 9.5,16c1.6,0 3.1,-0.6 4.2,-1.6l0.3,0.3l0,0.8l5,5l1.5,-1.5L15.5,14zM9.5,14C7,14 5,12 5,9.5S7,5 9.5,5C12,5 14,7 14,9.5S12,14 9.5,14z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_close.xml
    (
        CarbonIcon::Close,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M19.000000,6.400000l-1.400000,-1.400000 -5.600000,5.600000 -5.600000,-5.600000 -1.400000,1.400000 5.600000,5.600000 -5.600000,5.600000 1.400000,1.400000 5.600000,-5.600000 5.600000,5.600000 1.400000,-1.400000 -5.600000,-5.600000z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_chevron_end.xml
    (
        CarbonIcon::ChevronRight,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M10 6L8.59 7.41 13.17 12l-4.58 4.59L10 18l6,-6z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_chevron_start.xml
    (
        CarbonIcon::ChevronLeft,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M15.41 7.41L14 6l-6 6 6 6 1.41,-1.41L10.83 12z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_expand_more.xml
    (
        CarbonIcon::ChevronDown,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M16.59,8.59L12.0,13.17 7.41,8.59 6.0,10.0l6.0,6.0 6.0,-6.0z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_wifi_tethering.xml
    (
        CarbonIcon::Hotspot,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M12,11c-1.1,0 -2,0.9 -2,2s0.9,2 2,2 2,-0.9 2,-2 -0.9,-2 -2,-2zM18,13a6,6 0,0 0,-6.75 -5.95c-2.62,0.32 -4.78,2.41 -5.18,5.02 -0.32,2.14 0.49,4.11 1.92,5.39 0.48,0.43 1.24,0.33 1.56,-0.23 0.24,-0.42 0.14,-0.94 -0.22,-1.26a3.99,3.99 0,0 1,-1.22 -3.94,3.954 3.954,0 0,1 2.9,-2.91A4.007,4.007 0,0 1,16 13c0,1.18 -0.51,2.23 -1.33,2.96 -0.36,0.33 -0.47,0.85 -0.23,1.27 0.31,0.54 1.04,0.69 1.5,0.28A5.97,5.97 0,0 0,18 13zM10.83,3.07c-4.62,0.52 -8.35,4.33 -8.78,8.96a9.966,9.966 0,0 0,4.02 9.01c0.48,0.35 1.16,0.2 1.46,-0.31 0.25,-0.43 0.14,-0.99 -0.26,-1.29 -2.28,-1.69 -3.65,-4.55 -3.16,-7.7 0.54,-3.5 3.46,-6.29 6.98,-6.68C15.91,4.51 20,8.28 20,13c0,2.65 -1.29,4.98 -3.27,6.44 -0.4,0.3 -0.51,0.85 -0.26,1.29 0.3,0.52 0.98,0.66 1.46,0.31A9.96,9.96 0,0 0,22 13c0,-5.91 -5.13,-10.62 -11.17,-9.93z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_settings_voice_calls.xml
    (
        CarbonIcon::Phone,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M19,12Q19,9.075 16.962,7.037Q14.925,5 12,5V3Q13.875,3 15.513,3.712Q17.15,4.425 18.363,5.637Q19.575,6.85 20.288,8.487Q21,10.125 21,12ZM15,12Q15,10.75 14.125,9.875Q13.25,9 12,9V7Q14.075,7 15.538,8.462Q17,9.925 17,12ZM19.95,21Q16.725,21 13.663,19.562Q10.6,18.125 8.238,15.762Q5.875,13.4 4.438,10.337Q3,7.275 3,4.05Q3,3.6 3.3,3.3Q3.6,3 4.05,3H8.1Q8.45,3 8.725,3.225Q9,3.45 9.05,3.8L9.7,7.3Q9.75,7.65 9.688,7.937Q9.625,8.225 9.4,8.45L6.975,10.9Q8.025,12.7 9.613,14.275Q11.2,15.85 13.1,17L15.45,14.65Q15.675,14.425 16.038,14.312Q16.4,14.2 16.75,14.25L20.2,14.95Q20.55,15.025 20.775,15.287Q21,15.55 21,15.9V19.95Q21,20.4 20.7,20.7Q20.4,21 19.95,21ZM6.025,9 L7.675,7.35Q7.675,7.35 7.675,7.35Q7.675,7.35 7.675,7.35L7.25,5Q7.25,5 7.25,5Q7.25,5 7.25,5H5.025Q5.025,5 5.025,5Q5.025,5 5.025,5Q5.15,6.025 5.375,7.025Q5.6,8.025 6.025,9ZM14.975,17.95Q15.95,18.375 16.963,18.625Q17.975,18.875 19,18.95Q19,18.95 19,18.95Q19,18.95 19,18.95V16.75Q19,16.75 19,16.75Q19,16.75 19,16.75L16.65,16.275Q16.65,16.275 16.65,16.275Q16.65,16.275 16.65,16.275ZM6.025,9Q6.025,9 6.025,9Q6.025,9 6.025,9Q6.025,9 6.025,9Q6.025,9 6.025,9Q6.025,9 6.025,9Q6.025,9 6.025,9Q6.025,9 6.025,9Q6.025,9 6.025,9ZM14.975,17.95Q14.975,17.95 14.975,17.95Q14.975,17.95 14.975,17.95Q14.975,17.95 14.975,17.95Q14.975,17.95 14.975,17.95Q14.975,17.95 14.975,17.95Q14.975,17.95 14.975,17.95Q14.975,17.95 14.975,17.95Q14.975,17.95 14.975,17.95Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_volume_odi_captions.xml
    (
        CarbonIcon::Captions,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M20,4L4,4c-1.1,0 -2,0.9 -2,2v12c0,1.1 0.9,2 2,2h16c1.1,0 2,-0.9 2,-2L22,6c0,-1.1 -0.9,-2 -2,-2zM20,18L4,18L4,6h16v12zM6,10h2v2L6,12zM6,14h8v2L6,16zM16,14h2v2h-2zM10,10h8v2h-8z",
                even_odd: false,
            }],
        },
    ),
];

/// Returns the atlas slot index for `icon`, if backed by an AOSP-17 VectorDrawable.
pub fn vector_icon_index(icon: CarbonIcon) -> Option<usize> {
    match icon {
        CarbonIcon::Wifi => Some(0),
        CarbonIcon::Signal => Some(1),
        CarbonIcon::Battery => Some(2),
        CarbonIcon::BatterySaver => Some(3),
        CarbonIcon::Bluetooth => Some(4),
        CarbonIcon::DoNotDisturb => Some(5),
        CarbonIcon::Alarm => Some(6),
        CarbonIcon::Bell => Some(7),
        CarbonIcon::BellVibrate => Some(8),
        CarbonIcon::BellOff => Some(9),
        CarbonIcon::TorchLamp => Some(10),
        CarbonIcon::Flashlight => Some(11),
        CarbonIcon::AutoRotate => Some(12),
        CarbonIcon::Airplane => Some(13),
        CarbonIcon::Location => Some(14),
        CarbonIcon::Contrast => Some(15),
        CarbonIcon::Screenshot => Some(16),
        CarbonIcon::BrightnessAuto => Some(17),
        CarbonIcon::Sun => Some(18),
        CarbonIcon::EditPen => Some(19),
        CarbonIcon::Gear => Some(20),
        CarbonIcon::Settings => Some(21),
        CarbonIcon::Power => Some(22),
        CarbonIcon::Restart => Some(23),
        CarbonIcon::Refresh => Some(24),
        CarbonIcon::Lock => Some(25),
        CarbonIcon::EmergencyStar => Some(26),
        CarbonIcon::MusicNote => Some(27),
        CarbonIcon::Sliders => Some(28),
        CarbonIcon::Volume => Some(29),
        CarbonIcon::Audio => Some(30),
        CarbonIcon::Apps => Some(31),
        CarbonIcon::Devices => Some(32),
        CarbonIcon::Palette => Some(33),
        CarbonIcon::Shield => Some(34),
        CarbonIcon::InfoCircle => Some(35),
        CarbonIcon::ArrowLeft => Some(36),
        CarbonIcon::Search => Some(37),
        CarbonIcon::Close => Some(38),
        CarbonIcon::ChevronRight => Some(39),
        CarbonIcon::ChevronLeft => Some(40),
        CarbonIcon::ChevronDown => Some(41),
        CarbonIcon::Hotspot => Some(42),
        CarbonIcon::Phone => Some(43),
        CarbonIcon::Captions => Some(44),
        _ => None,
    }
}
