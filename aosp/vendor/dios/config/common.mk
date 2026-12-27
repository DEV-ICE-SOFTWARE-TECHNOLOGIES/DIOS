#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# DIOS Core (hardware-independent system components)
#
# UI Sovereignty Contract (enforced via Soong overrides):
#   - DIOSBridge overrides: SystemUI
#   - DIOSShell overrides: Launcher3, Launcher3QuickStep, Settings, Dialer,
#     LatinIME, Contacts, Messaging, Calendar, DeskClock, Gallery2, Music,
#     Browser2, QuickSearchBox, ExactCalculator, WallpaperPicker2, ThemePicker,
#     LiveWallpapersPicker, BasicDreams, PhotoTable, EasterEgg
#

PRODUCT_PACKAGES += \
    DIOSBridge \
    DIOSShell \
    diosd \
    DIOSFallbackThemeOverlay \
    DIOSFonts \
    fonts_customization.xml

# Static Runtime Resource Overlay for framework fallback popups (Stock Pixel 17 M3 parity)
PRODUCT_RRO_PACKAGES += \
    DIOSFallbackThemeOverlay

# DIOS Runtime Defaults
PRODUCT_SYSTEM_DEFAULT_PROPERTIES += \
    ro.dios.brand=DIOS \
    ro.dios.version=26.9 \
    ro.dios.motion_mode=expressive \
    ro.dios.sonic_profile=ibm_sonic \
    debug.sf.latch_unsignaled=1
