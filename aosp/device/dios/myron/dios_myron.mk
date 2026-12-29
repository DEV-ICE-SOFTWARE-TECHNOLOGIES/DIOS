#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# DIOS Clean AOSP 17 Product — POCO F8 Ultra (myron / SM8850-AC)
#

# Clean AOSP 17 64-bit-only telephony base
$(call inherit-product, $(SRC_TARGET_DIR)/product/core_64_bit_only.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/full_base_telephony.mk)

# Shared SM8850 platform, DIOS Core, Pixel/Snapdragon AI seam, and AURA-GApps hook
WITH_AURA_RECOVERY ?= true
$(call inherit-product, device/dios/sm8850-common/sm8850.mk)
$(call inherit-product, vendor/dios/config/common.mk)
$(call inherit-product, vendor/dios/config/pixel_ai_snapdragon.mk)
$(call inherit-product, vendor/dios/config/aura_gapps.mk)

# Optional extracted HyperOS proprietary vendor tree
$(call inherit-product-if-exists, vendor/xiaomi/myron/myron-vendor.mk)

# Device identity
PRODUCT_NAME := dios_myron
PRODUCT_DEVICE := myron
PRODUCT_BRAND := POCO
PRODUCT_MANUFACTURER := Xiaomi
PRODUCT_MODEL := POCO F8 Ultra

# Prebuilt GKI 6.12 kernel Image (Clean AOSP 17 standard :kernel copy rule)
ifneq ($(wildcard vendor/xiaomi/myron/prebuilt/Image),)
PRODUCT_COPY_FILES += \
    vendor/xiaomi/myron/prebuilt/Image:kernel
endif

# Full ROM targets: AOSP Recovery + super.img; disable source vendor_boot when prebuilt exists
PRODUCT_BUILD_RECOVERY_IMAGE := true
PRODUCT_BUILD_SUPER_PARTITION := true
ifneq ($(wildcard vendor/xiaomi/myron/prebuilt/vendor_boot.img),)
PRODUCT_BUILD_VENDOR_BOOT_IMAGE := false
endif

# Soong namespaces (local overlays + Clean AOSP 17 NXP StrongBox/Weaver)
PRODUCT_SOONG_NAMESPACES += \
    $(LOCAL_PATH) \
    hardware/nxp/keymint/generic \
    hardware/nxp/weaver/generic

# Clean AOSP 17 hardware KeyMint & Weaver services
PRODUCT_PACKAGES += \
    android.hardware.security.keymint3-service.strongbox.nxp \
    android.hardware.weaver3-service.nxp

# Hardware-only RROs & myron NFC SKU init (no third-party SystemUI / Settings RROs)
PRODUCT_PACKAGES += \
    DIOSFrameworksResMyron \
    DIOSNfcOverlayMyron \
    DIOSWifiOverlayMyron \
    dios_init.myron.audio.rc \
    dios_init.myron.nfc.rc

# Device hardware properties (POCO F8 Ultra: 1200x2608 @ 480dpi, 120 Hz LTPO, Ultrasonic UDFPS)
PRODUCT_ODM_PROPERTIES += \
    bluetooth.device.default_name=POCO F8 Ultra \
    ro.product.marketname=POCO F8 Ultra \
    persist.sys.miui_resolution=1200,2608,480 \
    persist.vendor.fingerprint.sensor_location=600|1956|120 \
    ro.vendor.sensor.maxbrightness=6750

PRODUCT_VENDOR_PROPERTIES += \
    debug.sf.early.app.duration.60=16666666 \
    debug.sf.early.sf.duration.60=15666666 \
    debug.sf.early.sf.duration.90=13111111 \
    debug.sf.early.sf.duration.120=10333333 \
    debug.sf.late.app.duration.60=16666666 \
    debug.sf.late.sf.duration.60=15666666 \
    debug.sf.late.sf.duration.90=13111111 \
    debug.sf.late.sf.duration.120=10333333
