#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# DIOS Core (native Clean AOSP 17 + built-in AURA-GApps + DIOSHardwareService)
#
# Architecture:
#   - Real AOSP 17 SystemUI, Settings, and Framework (zero overrides)
#   - DIOSHardwareService (org.dios.bridge): slim aurad + XiaomiTouchHalClient bridge
#   - DIOSPixelOverlays: static Pixel M3E & 120 Hz RRO (no SystemUI/Keyguard hijacks)
#   - Built-in AURA-GApps hook via vendor/dios/config/aura_gapps.mk (DIOS_WITH_GAPPS ?= true)
#

# Engine-unter-OS & built-in GApps feature flags (override per device before inheriting common.mk)
WITH_AURA_ENGINE ?= true
WITH_AURA_RECOVERY ?= false
DIOS_WITH_GAPPS ?= true

PRODUCT_PACKAGES += \
    DIOSHardwareService \
    DIOSExperience \
    DIOSPixelOverlays \
    DIOSOverlayOledBlack \
    DIOSOverlayMaterialX \
    NavigationBarMode2ButtonOverlay

ifeq ($(WITH_AURA_ENGINE),true)
PRODUCT_PACKAGES += aurad
PRODUCT_SYSTEM_DEFAULT_PROPERTIES += ro.dios.daemon=aurad
else
PRODUCT_PACKAGES += diosd
PRODUCT_SYSTEM_DEFAULT_PROPERTIES += ro.dios.daemon=diosd
endif

ifeq ($(WITH_AURA_RECOVERY),true)
PRODUCT_PACKAGES += \
    aura_recovery_bin \
    aura_seamless_pubkey \
    aura_device_quirks
PRODUCT_SYSTEM_DEFAULT_PROPERTIES += ro.dios.recovery=aura
endif

# Static Runtime Resource Overlay for Pixel 17 M3E defaults & 120 Hz refresh rate
PRODUCT_RRO_PACKAGES += \
    DIOSPixelOverlays

# Built-in AURA-GApps Soong integration (zero separate post-flash GApps step)
$(call inherit-product, vendor/dios/config/aura_gapps.mk)

# DIOS Runtime Defaults
PRODUCT_SYSTEM_DEFAULT_PROPERTIES += \
    ro.dios.brand=DIOS \
    ro.dios.version=26.9 \
    ro.dios.motion_mode=expressive \
    ro.dios.sonic_profile=ibm_sonic \
    debug.sf.latch_unsignaled=1
