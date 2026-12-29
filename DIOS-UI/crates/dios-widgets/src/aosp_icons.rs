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
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_qs_footer_settings.xml
    (
        CarbonIcon::Gear,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M433,880Q406,880 386.5,862Q367,844 363,818L354,752Q341,747 329.5,740Q318,733 307,725L245,751Q220,762 195,753Q170,744 156,721L109,639Q95,616 101,590Q107,564 128,547L181,507Q180,500 180,493.5Q180,487 180,480Q180,473 180,466.5Q180,460 181,453L128,413Q107,396 101,370Q95,344 109,321L156,239Q170,216 195,207Q220,198 245,209L307,235Q318,227 330,220Q342,213 354,208L363,142Q367,116 386.5,98Q406,80 433,80L527,80Q554,80 573.5,98Q593,116 597,142L606,208Q619,213 630.5,220Q642,227 653,235L715,209Q740,198 765,207Q790,216 804,239L851,321Q865,344 859,370Q853,396 832,413L779,453Q780,460 780,466.5Q780,473 780,480Q780,487 780,493.5Q780,500 778,507L831,547Q852,564 858,590Q864,616 850,639L802,721Q788,744 763,753Q738,762 713,751L653,725Q642,733 630,740Q618,747 606,752L597,818Q593,844 573.5,862Q554,880 527,880L433,880ZM482,620Q540,620 581,579Q622,538 622,480Q622,422 581,381Q540,340 482,340Q423,340 382.5,381Q342,422 342,480Q342,538 382.5,579Q423,620 482,620Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_qs_footer_settings.xml
    (
        CarbonIcon::Settings,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M433,880Q406,880 386.5,862Q367,844 363,818L354,752Q341,747 329.5,740Q318,733 307,725L245,751Q220,762 195,753Q170,744 156,721L109,639Q95,616 101,590Q107,564 128,547L181,507Q180,500 180,493.5Q180,487 180,480Q180,473 180,466.5Q180,460 181,453L128,413Q107,396 101,370Q95,344 109,321L156,239Q170,216 195,207Q220,198 245,209L307,235Q318,227 330,220Q342,213 354,208L363,142Q367,116 386.5,98Q406,80 433,80L527,80Q554,80 573.5,98Q593,116 597,142L606,208Q619,213 630.5,220Q642,227 653,235L715,209Q740,198 765,207Q790,216 804,239L851,321Q865,344 859,370Q853,396 832,413L779,453Q780,460 780,466.5Q780,473 780,480Q780,487 780,493.5Q780,500 778,507L831,547Q852,564 858,590Q864,616 850,639L802,721Q788,744 763,753Q738,762 713,751L653,725Q642,733 630,740Q618,747 606,752L597,818Q593,844 573.5,862Q554,880 527,880L433,880ZM482,620Q540,620 581,579Q622,538 622,480Q622,422 581,381Q540,340 482,340Q423,340 382.5,381Q342,422 342,480Q342,538 382.5,579Q423,620 482,620Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_qs_footer_power.xml
    (
        CarbonIcon::Power,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M480,914Q389,914 310,880Q231,846 172.5,787.5Q114,729 80,650Q46,571 46,480Q46,405 69,338.5Q92,272 134,217Q150,196 173.5,196Q197,196 215,211Q233,226 238.5,251.5Q244,277 224,307Q199,344 185.5,387.5Q172,431 172,480Q172,610 261,699Q350,788 480,788Q610,788 699,699Q788,610 788,480Q788,431 774.5,387.5Q761,344 736,307Q716,277 721.5,251.5Q727,226 745,211Q763,196 786.5,196Q810,196 826,217Q868,272 891,338.5Q914,405 914,480Q914,571 880,650Q846,729 787.5,787.5Q729,846 650,880Q571,914 480,914ZM480,543Q454,543 435.5,524.5Q417,506 417,480L417,109Q417,83 435.5,64.5Q454,46 480,46Q506,46 524.5,64.5Q543,83 543,109L543,480Q543,506 524.5,524.5Q506,543 480,543Z",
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
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_emergency_star_round.xml
    (
        CarbonIcon::EmergencyStar,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M410,770L410,602L264,686Q239,700 211,693Q183,686 169,660Q155,635 162,607Q169,579 194,565L340,480L194,396Q169,382 162,353.5Q155,325 169,300Q183,275 211,268Q239,261 264,275L410,359L410,190Q410,161 430.5,140.5Q451,120 480,120Q509,120 529.5,140.5Q550,161 550,190L550,359L696,275Q721,261 749,268Q777,275 791,300Q805,325 797.5,353.5Q790,382 765,396L620,480L766,565Q791,579 798,607Q805,635 791,661Q777,686 749,693Q721,700 696,686L550,602L550,770Q550,799 529.5,819.5Q509,840 480,840Q451,840 430.5,819.5Q410,799 410,770Z",
                even_odd: false,
            }],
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
    // Source: packages/apps/Settings/res/drawable/ic_privacy_shield_24dp.xml
    (
        CarbonIcon::Shield,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M12,2L3.82,5.64v5.45c0,5.05 3.49,9.76 8.18,10.91c4.69,-1.15 8.18,-5.86 8.18,-10.91V5.64L12,2zM18.18,11.09c0,1.55 -0.41,3.05 -1.1,4.38C15.77,14.5 13.4,14 12,14s-3.77,0.5 -5.08,1.47c-0.69,-1.33 -1.1,-2.83 -1.1,-4.38V6.94L12,4.19l6.18,2.75V11.09z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M12,10.5m-3,0a3,3 0,1 1,6 0a3,3 0,1 1,-6 0",
                    even_odd: false,
                },
            ],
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
    // Source: frameworks/base/core/res/res/drawable/ic_fingerprint.xml
    (
        CarbonIcon::Fingerprint,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M17.5,4.47c-0.08,0.0 -0.16,-0.02 -0.24,-0.06C15.45,3.42 13.88,3.0 12.01,3.0c-1.87,0.0 -3.64,0.47 -5.25,1.4C6.52,4.54 6.22,4.46 6.08,4.22C5.94,3.98 6.02,3.67 6.26,3.54C8.03,2.52 9.96,2.0 12.01,2.0c2.02,0.0 3.79,0.47 5.73,1.53c0.24,0.13 0.33,0.44 0.2,0.68C17.85,4.38 17.68,4.47 17.5,4.47z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M3.95,9.72c-0.1,0.0 -0.19,-0.03 -0.28,-0.08C3.44,9.48 3.38,9.17 3.54,8.94c0.94,-1.4 2.14,-2.5 3.56,-3.28c2.99,-1.63 6.82,-1.63 9.81,-0.01c1.42,0.77 2.61,1.87 3.56,3.26c0.15,0.23 0.09,0.54 -0.13,0.69c-0.23,0.16 -0.54,0.09 -0.69,-0.13c-0.85,-1.26 -1.93,-2.24 -3.2,-2.94c-2.7,-1.47 -6.16,-1.46 -8.86,0.01C6.3,7.24 5.22,8.23 4.37,9.5C4.27,9.64 4.11,9.72 3.95,9.72z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M9.86,21.79c-0.13,0.0 -0.27,-0.05 -0.36,-0.16c-0.82,-0.87 -1.26,-1.43 -1.9,-2.63c-0.65,-1.23 -1.0,-2.73 -1.0,-4.33c0.0,-2.97 2.42,-5.39 5.39,-5.39s5.39,2.42 5.39,5.39c0.0,0.28 -0.22,0.5 -0.5,0.5s-0.5,-0.22 -0.5,-0.5c0.0,-2.42 -1.97,-4.39 -4.39,-4.39S7.6,12.24 7.6,14.66c0.0,1.44 0.3,2.78 0.88,3.86c0.61,1.15 1.02,1.64 1.75,2.42c0.19,0.2 0.18,0.52 -0.02,0.71C10.11,21.74 9.98,21.79 9.86,21.79z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M16.7,19.94c-1.14,0.0 -2.13,-0.3 -2.96,-0.89c-1.41,-1.01 -2.25,-2.65 -2.25,-4.38c0.0,-0.28 0.22,-0.5 0.5,-0.5s0.5,0.22 0.5,0.5c0.0,1.41 0.69,2.75 1.83,3.57c0.66,0.48 1.44,0.71 2.38,0.71c0.23,0.0 0.6,-0.02 0.98,-0.1c0.27,-0.05 0.53,0.13 0.58,0.4c0.05,0.27 -0.13,0.53 -0.4,0.58C17.3,19.93 16.83,19.94 16.7,19.94z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M14.76,22.0c-0.05,0.0 -0.09,-0.01 -0.14,-0.02c-1.51,-0.44 -2.51,-1.03 -3.53,-2.11c-1.32,-1.39 -2.05,-3.24 -2.05,-5.21c0.0,-1.62 1.32,-2.94 2.94,-2.94c1.62,0.0 2.94,1.32 2.94,2.94c0.0,1.07 0.87,1.94 1.94,1.94s1.94,-0.87 1.94,-1.94c0.0,-3.77 -3.07,-6.83 -6.83,-6.83c-2.68,0.0 -5.12,1.58 -6.23,4.02c-0.37,0.81 -0.56,1.76 -0.56,2.81c0.0,0.78 0.07,2.01 0.63,3.61c0.09,0.26 -0.04,0.55 -0.3,0.64c-0.26,0.09 -0.55,-0.04 -0.64,-0.3c-0.46,-1.31 -0.69,-2.6 -0.69,-3.95c0.0,-1.2 0.22,-2.28 0.65,-3.23c1.27,-2.8 4.07,-4.61 7.14,-4.61c4.32,0.0 7.83,3.51 7.83,7.83c0.0,1.62 -1.32,2.94 -2.94,2.94c-1.62,0.0 -2.94,-1.32 -2.94,-2.94c0.0,-1.07 -0.87,-1.94 -1.94,-1.94s-1.94,0.87 -1.94,1.94c0.0,1.71 0.63,3.32 1.77,4.52c0.9,0.95 1.74,1.45 3.08,1.84c0.27,0.08 0.42,0.35 0.34,0.62C15.18,21.86 14.98,22.0 14.76,22.0z",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_camera.xml
    (
        CarbonIcon::Camera,
        VectorIconDef {
            viewport_w: 48.0,
            viewport_h: 48.0,
            paths: &[VectorPathDef {
                d: "M7,42Q5.8,42 4.9,41.1Q4,40.2 4,39V13.35Q4,12.15 4.9,11.25Q5.8,10.35 7,10.35H14.35L18,6H30L33.65,10.35H41Q42.2,10.35 43.1,11.25Q44,12.15 44,13.35V39Q44,40.2 43.1,41.1Q42.2,42 41,42ZM7,39H41V13.35H7V39ZM24,34.7Q27.5,34.7 30,32.225Q32.5,29.75 32.5,26.2Q32.5,22.7 30,20.2Q27.5,17.7 24,17.7Q20.45,17.7 17.975,20.2Q15.5,22.7 15.5,26.2Q15.5,29.75 17.975,32.225Q20.45,34.7 24,34.7Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_bluetooth_disabled.xml
    (
        CarbonIcon::BluetoothOff,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M13,5.83l1.88,1.88 -1.6,1.6 1.41,1.41 3.02,-3.02L12,2h-1v5.03l2,2v-3.2zM5.41,4L4,5.41 10.59,12 5,17.59 6.41,19 11,14.41V22h1l4.29,-4.29 2.3,2.29L20,18.59 5.41,4zM13,18.17v-3.76l1.88,1.88L13,18.17z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_swap_vert.xml
    (
        CarbonIcon::MobileData,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M16 17.01V10h-2v7.01h-3L15 21l4-3.99h-3zM9 3L5 6.99h3V14h2V6.99h3L9 3z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_qs_nfc.xml
    (
        CarbonIcon::Nfc,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M20 2H4c-1.1 0-2 .9-2 2v16c0 1.1 .9 2 2 2h16c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm0 18H4V4h16v16zM18 6h-5c-1.1 0-2 .9-2 2v2.28c-.6 .35 -1 .98-1 1.72 0 1.1 .9 2 2 2s2-.9 2-2c0-.74-.4-1.38-1-1.72V8h3v8H8V8h2V6H6v12h12V6z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_usb.xml
    (
        CarbonIcon::Usb,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M15,7v4h1v2h-3V5h2l-3,-4 -3,4h2v8H8v-2.07c0.7,-0.37 1.2,-1.08 1.2,-1.93 0,-1.21 -0.99,-2.2 -2.2,-2.2 -1.21,0 -2.2,0.99 -2.2,2.2 0,0.85 0.5,1.56 1.2,1.93V13c0,1.11 0.89,2 2,2h3v3.05c-0.71,0.37 -1.2,1.1 -1.2,1.95 0,1.22 0.99,2.2 2.2,2.2 1.21,0 2.2,-0.98 2.2,-2.2 0,-0.85 -0.49,-1.58 -1.2,-1.95V15h3c1.11,0 2,-0.89 2,-2v-2h1V7h-4z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable-nodpi/play.xml
    (
        CarbonIcon::Play,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M8.0,5.0l0.0,14.0l11.0,-7.0z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/accessibility_autoclick_pause.xml
    (
        CarbonIcon::Pause,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M14,17.7V6.3H17.35V17.7H14ZM6.65,17.7V6.3H10V17.7H6.65Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_media_next.xml
    (
        CarbonIcon::SkipNext,
        VectorIconDef {
            viewport_w: 12.0,
            viewport_h: 12.0,
            paths: &[VectorPathDef {
                d: "M0,12L8.5,6L0,0V12ZM2,3.86L5.03,6L2,8.14V3.86ZM12,0H10V12H12V0Z",
                even_odd: true,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_media_prev.xml
    (
        CarbonIcon::SkipPrev,
        VectorIconDef {
            viewport_w: 12.0,
            viewport_h: 12.0,
            paths: &[VectorPathDef {
                d: "M0,0H2V12H0V0ZM3.5,6L12,12V0L3.5,6ZM6.97,6L10,8.14V3.86L6.97,6Z",
                even_odd: true,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/perm_group_nearby_devices.xml
    (
        CarbonIcon::QuickShare,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M12,16.427L7.574,12 12,7.574 16.426,12zM10.58,2.59l-8,8c-0.78,0.78 -0.78,2.05 0,2.83l8,8c0.78,0.78 2.05,0.78 2.83,0l8,-8c0.78,-0.78 0.78,-2.05 0,-2.83l-8,-8c-0.78,-0.79 -2.04,-0.79 -2.83,0zM13.39,17.81L12,19.2l-1.39,-1.39 -4.42,-4.42L4.8,12l1.39,-1.39 4.42,-4.42L12,4.8l1.39,1.39 4.42,4.42L19.2,12l-1.39,1.39 -4.42,4.42z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_zen_mode_type_bedtime.xml
    (
        CarbonIcon::Moon,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M484,880Q400,880 326.5,848Q253,816 198.5,761.5Q144,707 112,633.5Q80,560 80,476Q80,348 152,244Q224,140 345,98Q367,90 386,103.5Q405,117 404,140Q401,225 431,302Q461,379 521,439Q581,499 658,529Q735,559 820,556Q846,555 858.5,573.5Q871,592 863,615Q819,735 715.5,807.5Q612,880 484,880Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_delete_24dp.xml
    (
        CarbonIcon::Trash,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M280,840Q247,840 223.5,816.5Q200,793 200,760L200,240L160,240L160,160L360,160L360,120L600,120L600,160L800,160L800,240L760,240L760,760Q760,793 736.5,816.5Q713,840 680,840L280,840ZM680,240L280,240L280,760L680,760L680,240ZM360,680L440,680L440,320L360,320L360,680ZM520,680L600,680L600,320L520,320L520,680Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_share.xml
    (
        CarbonIcon::Share,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M18,16c-0.79,0 -1.5,0.31 -2.03,0.81L8.91,12.7c0.05,-0.23 0.09,-0.46 0.09,-0.7s-0.04,-0.47 -0.09,-0.7l7.05,-4.11c0.53,0.5 1.25,0.81 2.04,0.81 1.66,0 3,-1.34 3,-3s-1.34,-3 -3,-3 -3,1.34 -3,3c0,0.24 0.04,0.48 0.09,0.7L8.04,9.81C7.5,9.31 6.79,9 6,9c-1.66,0 -3,1.34 -3,3s1.34,3 3,3c0.79,0 1.5,-0.31 2.04,-0.81l7.05,4.12c-0.05,0.22 -0.09,0.45 -0.09,0.69 0,1.66 1.34,3 3,3s3,-1.34 3,-3 -1.34,-3 -3,-3zM18,4c0.55,0 1,0.45 1,1s-0.45,1 -1,1 -1,-0.45 -1,-1 0.45,-1 1,-1zM6,13c-0.55,0 -1,-0.45 -1,-1s0.45,-1 1,-1 1,0.45 1,1 -0.45,1 -1,1zM18,20c-0.55,0 -1,-0.45 -1,-1s0.45,-1 1,-1 1,0.45 1,1 -0.45,1 -1,1z",
                even_odd: true,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/notif_footer_btn_history.xml
    (
        CarbonIcon::History,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M480,840Q342,840 239.5,748.5Q137,657 122,520L204,520Q218,624 296.5,692Q375,760 480,760Q597,760 678.5,678.5Q760,597 760,480Q760,363 678.5,281.5Q597,200 480,200Q411,200 351,232Q291,264 250,320L360,320L360,400L120,400L120,160L200,160L200,254Q251,190 324.5,155Q398,120 480,120Q555,120 620.5,148.5Q686,177 734.5,225.5Q783,274 811.5,339.5Q840,405 840,480Q840,555 811.5,620.5Q783,686 734.5,734.5Q686,783 620.5,811.5Q555,840 480,840ZM592,648L440,496L440,280L520,280L520,464L648,592L592,648Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/notif_footer_btn_settings.xml
    (
        CarbonIcon::NotifSettings,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M480,864q-30,0 -51,-21t-21,-51h144q0,30 -21,51t-51,21ZM192,744v-72h48v-240q0,-88 55.5,-155T439,196q-5,17 -7,34t-2,34q0,59 23.5,109.5T517,461q40,37 92,56t111,14v141h48v72L192,744ZM664,456 L652,400q-14,-5 -26.5,-11.5T602,372l-55,17 -32,-55 41,-40q-3,-14 -3,-29t3,-29l-41,-39 32,-56 54,16q11,-11 24,-18t27,-11l13,-56h64l13,56q14,5 27.5,11.5T793,157l54,-15 32,55 -40,38q3,14 2.5,29.5T838,294l41,39 -32,55 -55,-16q-11,10 -23.5,16.5T742,400l-14,56h-64ZM697,336q30,0 51,-21t21,-51q0,-30 -21,-51t-51,-21q-30,0 -51,21t-21,51q0,30 21,51t51,21Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_edit_square.xml
    (
        CarbonIcon::EditGrid,
        VectorIconDef {
            viewport_w: 21.0,
            viewport_h: 20.0,
            paths: &[VectorPathDef {
                d: "M5,17C4.583,17 4.229,16.854 3.938,16.563C3.646,16.271 3.5,15.917 3.5,15.5V4.5C3.5,4.083 3.646,3.729 3.938,3.438C4.229,3.132 4.583,2.986 5,3H12.208L10.708,4.5H5V15.5H16V9.792L17.5,8.292V15.5C17.5,15.917 17.354,16.271 17.063,16.563C16.771,16.854 16.417,17 16,17H5ZM8.5,12V8.813L15.875,1.438C16.028,1.285 16.194,1.174 16.375,1.104C16.556,1.035 16.736,1 16.917,1C17.125,1 17.319,1.035 17.5,1.104C17.681,1.174 17.847,1.285 18,1.438L19.063,2.5C19.215,2.653 19.326,2.819 19.396,3C19.465,3.181 19.5,3.368 19.5,3.563C19.5,3.757 19.465,3.944 19.396,4.125C19.326,4.306 19.215,4.472 19.063,4.625L11.688,12H8.5Z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_settings_display.xml
    (
        CarbonIcon::Display,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M20,8.69V4h-4.69L12,0.69L8.69,4H4v4.69L0.69,12L4,15.31V20h4.69L12,23.31L15.31,20H20v-4.69L23.31,12L20,8.69zM18,14.48V18h-3.52L12,20.48L9.52,18H6v-3.52L3.52,12L6,9.52V6h3.52L12,3.52L14.48,6H18v3.52L20.48,12L18,14.48zM12,17c2.76,0 5,-2.24 5,-5s-2.24,-5 -5,-5V17z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_expand_less.xml
    (
        CarbonIcon::ChevronUp,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M12.0,8.0l-6.0,6.0 1.41,1.41L12.0,10.83l4.59,4.58L18.0,14.0z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_check.xml
    (
        CarbonIcon::Checkmark,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_screenshot_scroll.xml
    (
        CarbonIcon::CaptureMore,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M12,5.83L15.17,9l1.41,-1.41L12,3 7.41,7.59 8.83,9 12,5.83zM12,18.17L8.83,15l-1.41,1.41L12,21l4.59,-4.59L15.17,15 12,18.17z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_mic.xml
    (
        CarbonIcon::Mic,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[
                VectorPathDef {
                    d: "M12,14c1.66,0 3,-1.34 3,-3V5c0,-1.66 -1.34,-3 -3,-3S9,3.34 9,5v6C9,12.66 10.34,14 12,14zM11,5c0,-0.55 0.45,-1 1,-1s1,0.45 1,1v6c0,0.55 -0.45,1 -1,1s-1,-0.45 -1,-1V5z",
                    even_odd: false,
                },
                VectorPathDef {
                    d: "M17,11c0,2.76 -2.24,5 -5,5s-5,-2.24 -5,-5H5c0,3.53 2.61,6.43 6,6.92V21h2v-3.08c3.39,-0.49 6,-3.39 6,-6.92H17z",
                    even_odd: false,
                },
            ],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_location_blocked.xml
    (
        CarbonIcon::LocationOff,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M21.19,21.19l-4.92,-4.92 -1.45,-1.45 -7.51,-7.51 -1.53,-1.53 -2.97,-2.97 -1.42,1.41 3.7,3.7C5.04,8.27 5,8.63 5,9c0,5.25 7,13 7,13s1.52,-1.69 3.15,-4.02l4.63,4.63 1.41,-1.42zM12,18.88c-1.87,-2.39 -4.41,-6.15 -4.91,-8.95l6.62,6.62c-0.58,0.84 -1.17,1.64 -1.71,2.33zM12,4c2.76,0 5,2.24 5,5 0,1.16 -0.48,2.56 -1.18,3.99l1.48,1.48C18.28,12.62 19,10.68 19,9c0,-3.87 -3.13,-7 -7,-7 -1.98,0 -3.76,0.82 -5.03,2.14l1.42,1.42C9.3,4.6 10.58,4 12,4zM10.15,7.33l3.52,3.52c0.5,-0.46 0.83,-1.11 0.83,-1.85 0,-1.38 -1.12,-2.5 -2.5,-2.5 -0.73,0 -1.39,0.32 -1.85,0.83z",
                even_odd: false,
            }],
        },
    ),
    // Source: packages/apps/Settings/res/drawable/ic_sysbar_recents.xml
    (
        CarbonIcon::Recents,
        VectorIconDef {
            viewport_w: 20.0,
            viewport_h: 20.0,
            paths: &[VectorPathDef {
                d: "M4.47634 2.5H15.5241C16.6164 2.5 17.5002 3.38382 17.5002 4.4761V15.5239C17.5002 16.6162 16.6164 17.5 15.5241 17.5H4.47634C3.38407 17.5 2.50024 16.6162 2.50024 15.5239V4.4761C2.50024 3.38382 3.38407 2.5 4.47634 2.5Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/core/res/res/drawable/ic_menu_selectall_material.xml
    (
        CarbonIcon::TextSelect,
        VectorIconDef {
            viewport_w: 24.0,
            viewport_h: 24.0,
            paths: &[VectorPathDef {
                d: "M3,5l2,0L5,3C3.9,3 3,3.9 3,5zM3,13l2,0l0,-2L3,11L3,13zM7,21l2,0l0,-2L7,19L7,21zM3,9l2,0L5,7L3,7L3,9zM13,3l-2,0l0,2l2,0L13,3zM19,3l0,2l2,0C21,3.9 20.1,3 19,3zM5,21l0,-2L3,19C3,20.1 3.9,21 5,21zM3,17l2,0l0,-2L3,15L3,17zM9,3L7,3l0,2l2,0L9,3zM11,21l2,0l0,-2l-2,0L11,21zM19,13l2,0l0,-2l-2,0L19,13zM19,21c1.1,0 2,-0.9 2,-2l-2,0L19,21zM19,9l2,0L21,7l-2,0L19,9zM19,17l2,0l0,-2l-2,0L19,17zM15,21l2,0l0,-2l-2,0L15,21zM15,5l2,0L17,3l-2,0L15,5zM7,17l10,0L17,7L7,7L7,17zM9,9l6,0l0,6L9,15L9,9z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/battery_unified_attr_charging.xml
    (
        CarbonIcon::ChargingBolt,
        VectorIconDef {
            viewport_w: 16.0,
            viewport_h: 20.0,
            paths: &[VectorPathDef {
                d: "M4,20L5,13H0L9,0H11L10,8H16L6,20H4Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_brightness_low.xml
    (
        CarbonIcon::BrightnessLow,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M346,800L240,800Q207,800 183.5,776.5Q160,753 160,720L160,614L83,536Q72,524 66,509.5Q60,495 60,480Q60,465 66,450.5Q72,436 83,424L160,346L160,240Q160,207 183.5,183.5Q207,160 240,160L346,160L424,83Q436,72 450.5,66Q465,60 480,60Q495,60 509.5,66Q524,72 536,83L614,160L720,160Q753,160 776.5,183.5Q800,207 800,240L800,346L877,424Q888,436 894,450.5Q900,465 900,480Q900,495 894,509.5Q888,524 877,536L800,614L800,720Q800,753 776.5,776.5Q753,800 720,800L614,800L536,877Q524,888 509.5,894Q495,900 480,900Q465,900 450.5,894Q436,888 424,877L346,800ZM380,720L480,820L580,720L720,720L720,580L820,480L720,380L720,240L580,240L480,140L380,240L240,240L240,380L140,480L240,580L240,720L380,720Z",
                even_odd: false,
            }],
        },
    ),
    // Source: frameworks/base/packages/SystemUI/res/drawable/ic_brightness_full.xml
    (
        CarbonIcon::BrightnessFull,
        VectorIconDef {
            viewport_w: 960.0,
            viewport_h: 960.0,
            paths: &[VectorPathDef {
                d: "M346,800L240,800Q207,800 183.5,776.5Q160,753 160,720L160,614L83,536Q72,524 66,509.5Q60,495 60,480Q60,465 66,450.5Q72,436 83,424L160,346L160,240Q160,207 183.5,183.5Q207,160 240,160L346,160L424,83Q436,72 450.5,66Q465,60 480,60Q495,60 509.5,66Q524,72 536,83L614,160L720,160Q753,160 776.5,183.5Q800,207 800,240L800,346L877,424Q888,436 894,450.5Q900,465 900,480Q900,495 894,509.5Q888,524 877,536L800,614L800,720Q800,753 776.5,776.5Q753,800 720,800L614,800L536,877Q524,888 509.5,894Q495,900 480,900Q465,900 450.5,894Q436,888 424,877L346,800ZM480,680Q563,680 621.5,621.5Q680,563 680,480Q680,397 621.5,338.5Q563,280 480,280Q397,280 338.5,338.5Q280,397 280,480Q280,563 338.5,621.5Q397,680 480,680ZM480,600Q430,600 395,565Q360,530 360,480Q360,430 395,395Q430,360 480,360Q530,360 565,395Q600,430 600,480Q600,530 565,565Q530,600 480,600Z",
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
        CarbonIcon::Fingerprint => Some(45),
        CarbonIcon::Camera => Some(46),
        CarbonIcon::BluetoothOff => Some(47),
        CarbonIcon::MobileData => Some(48),
        CarbonIcon::Nfc => Some(49),
        CarbonIcon::Usb => Some(50),
        CarbonIcon::Play => Some(51),
        CarbonIcon::Pause => Some(52),
        CarbonIcon::SkipNext => Some(53),
        CarbonIcon::SkipPrev => Some(54),
        CarbonIcon::QuickShare => Some(55),
        CarbonIcon::Moon => Some(56),
        CarbonIcon::Trash => Some(57),
        CarbonIcon::Share => Some(58),
        CarbonIcon::History => Some(59),
        CarbonIcon::NotifSettings => Some(60),
        CarbonIcon::EditGrid => Some(61),
        CarbonIcon::Display => Some(62),
        CarbonIcon::ChevronUp => Some(63),
        CarbonIcon::Checkmark => Some(64),
        CarbonIcon::CaptureMore => Some(65),
        CarbonIcon::Mic => Some(66),
        CarbonIcon::LocationOff => Some(67),
        CarbonIcon::Recents => Some(68),
        CarbonIcon::TextSelect => Some(69),
        CarbonIcon::ChargingBolt => Some(70),
        CarbonIcon::BrightnessLow => Some(71),
        CarbonIcon::BrightnessFull => Some(72),
        _ => None,
    }
}
