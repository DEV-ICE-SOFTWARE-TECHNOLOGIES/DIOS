#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# AURA-GApps inline build & addon.d-v2 OTA survival integration
#
# Allowed WITH_AURA_GAPPS values:
#   none            - Pure vanilla DIOS (default)
#   dios_snapdragon - Curated Pixel-feature + Snapdragon AICore/QNN profile
#   core            - Minimal Play Services + Play Store
#   microg          - microG compatibility stack
#

WITH_AURA_GAPPS ?= none

_DIOS_ALLOWED_GAPPS_PROFILES := none dios_snapdragon core microg
ifeq ($(filter $(WITH_AURA_GAPPS),$(_DIOS_ALLOWED_GAPPS_PROFILES)),)
$(error Invalid WITH_AURA_GAPPS='$(WITH_AURA_GAPPS)'. Expected one of: $(_DIOS_ALLOWED_GAPPS_PROFILES))
endif

# Prepare addon.d-v2 OTA survival directory seam for flashable AURA-GApps ZIPs
PRODUCT_COPY_FILES += \
    vendor/dios/addon.d/00-dios-addon-d-v2.txt:$(TARGET_COPY_OUT_SYSTEM)/addon.d/00-dios-addon-d-v2.txt

PRODUCT_SYSTEM_PROPERTIES += \
    ro.dios.addon_d.version=2

ifneq ($(WITH_AURA_GAPPS),none)
AURA_GAPPS_PROFILE := $(WITH_AURA_GAPPS)
AURA_GAPPS_ARCH := arm64
AURA_GAPPS_STRIP_OAT := true
AURA_GAPPS_EXCLUDE_TENSOR := true

PRODUCT_PRODUCT_PROPERTIES += \
    ro.dios.gapps.profile=$(WITH_AURA_GAPPS) \
    ro.dios.gapps.addon_d_v2=true

# DIOS Snapdragon profile contract:
#   - Disables Pixel Launcher, SystemUIGoogle, SettingsGoogle, GoogleCamera
#   - Includes Pixel Wallpapers/Themes/Sounds/Recorder/ASI + libhwinfo.jar
#     + GoogleDialer + Gboard + Snapdragon AICore (QNN/Hexagon)
#   - Strictly 64-bit-only, no oat/, zero Tensor/edgetpu/DarwiNN blobs
ifeq ($(WITH_AURA_GAPPS),dios_snapdragon)
AURA_GAPPS_DISABLE_PIXEL_LAUNCHER := true
AURA_GAPPS_DISABLE_SYSTEMUI_GOOGLE := true
AURA_GAPPS_DISABLE_SETTINGS_GOOGLE := true
AURA_GAPPS_DISABLE_GOOGLE_CAMERA := true
AURA_GAPPS_ENABLE_QNN_AICORE := true
AURA_GAPPS_INCLUDE_PIXEL_APPS := wallpapers themes sounds recorder asi google_dialer gboard
AURA_GAPPS_INCLUDE_SHARED_LIBS := libhwinfo.jar
endif

# Inline integration of sibling AURA-GApps repository when present
$(call inherit-product-if-exists, vendor/aura-gapps/profiles/$(WITH_AURA_GAPPS).mk)
endif
