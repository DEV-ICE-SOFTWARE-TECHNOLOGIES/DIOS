#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# Built-in AURA-GApps Soong build-time integration (zero separate GApps flash)
#
# DIOS_WITH_GAPPS ?= true (default)
# Allowed WITH_AURA_GAPPS values:
#   dios_snapdragon - Full Pixel Experience + Snapdragon AICore/QNN (default)
#   core            - Minimal GMS Core + Play Store
#   none            - Clean AOSP 17 without GApps (only when DIOS_WITH_GAPPS=false)
#

DIOS_WITH_GAPPS ?= true

ifeq ($(DIOS_WITH_GAPPS),true)
WITH_AURA_GAPPS ?= dios_snapdragon
else
WITH_AURA_GAPPS := none
endif

_DIOS_ALLOWED_GAPPS_PROFILES := dios_snapdragon core none
ifeq ($(filter $(WITH_AURA_GAPPS),$(_DIOS_ALLOWED_GAPPS_PROFILES)),)
$(error Invalid WITH_AURA_GAPPS='$(WITH_AURA_GAPPS)'. Expected one of: $(_DIOS_ALLOWED_GAPPS_PROFILES))
endif

PRODUCT_PRODUCT_PROPERTIES += \
    ro.dios.gapps.builtin=$(DIOS_WITH_GAPPS) \
    ro.dios.gapps.profile=$(WITH_AURA_GAPPS)

# Keep /system/addon.d/ seam available for OTA tooling compatibility
PRODUCT_COPY_FILES += \
    vendor/dios/addon.d/00-dios-addon-d-v2.txt:$(TARGET_COPY_OUT_SYSTEM)/addon.d/00-dios-addon-d-v2.txt

ifeq ($(DIOS_WITH_GAPPS),true)
AURA_GAPPS_PROFILE := $(WITH_AURA_GAPPS)
AURA_GAPPS_ARCH := arm64
# Soong performs dexpreopt during image build
AURA_GAPPS_STRIP_OAT := true
AURA_GAPPS_EXCLUDE_TENSOR := true

# DIOS Snapdragon profile contract:
#   - Includes Pixel Launcher, GMS Core, Play Store, Pixel Themes/Wallpapers/Sounds,
#     Google Sans Flex/Clock fonts, Recorder, ASI, Google Dialer, Gboard, and
#     Snapdragon AICore (QNN/Hexagon HTP)
#   - Keeps native AOSP 17 SystemUI & Settings (excludes SystemUIGoogle, SettingsGoogle)
#   - Strictly 64-bit-only, zero Tensor/EdgeTPU/DarwiNN blobs
ifeq ($(WITH_AURA_GAPPS),dios_snapdragon)
AURA_GAPPS_INCLUDE_PIXEL_LAUNCHER := true
AURA_GAPPS_DISABLE_SYSTEMUI_GOOGLE := true
AURA_GAPPS_DISABLE_SETTINGS_GOOGLE := true
AURA_GAPPS_DISABLE_GOOGLE_CAMERA := true
AURA_GAPPS_ENABLE_QNN_AICORE := true
AURA_GAPPS_INCLUDE_PIXEL_APPS := pixel_launcher wallpapers themes sounds fonts recorder asi google_dialer gboard
AURA_GAPPS_INCLUDE_SHARED_LIBS := libhwinfo.jar
endif

# Build-time Soong hook (staged into aosp-src/vendor/aura-gapps/ by scripts/DIOS-build.sh)
ifneq ($(wildcard vendor/aura-gapps/aura-gapps.mk),)
ifeq ($(WITH_AURA_GAPPS),dios_snapdragon)
PRODUCT_DEXPREOPT_SPEED_APPS += \
    SystemUI \
    NexusLauncherRelease
endif
endif
$(call inherit-product-if-exists, vendor/aura-gapps/aura-gapps.mk)
$(call inherit-product-if-exists, vendor/aura-gapps/profiles/$(WITH_AURA_GAPPS).mk)
endif
