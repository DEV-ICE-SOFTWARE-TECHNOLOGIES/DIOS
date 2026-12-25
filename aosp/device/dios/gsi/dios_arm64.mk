# DIOS (DevIce Operating System) - Barebone Clean AOSP 17 ARM64 GSI Product

$(call inherit-product, $(SRC_TARGET_DIR)/product/core_64_bit.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/generic_system.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/telephony_system.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/media_system_ext.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/telephony_system_ext.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/base_product.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/board/generic_arm64/device.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/gsi_release.mk)

PRODUCT_NAME := dios_arm64
PRODUCT_DEVICE := gsi
PRODUCT_BRAND := DIOS
PRODUCT_MODEL := DIOS Generic System Image
PRODUCT_MANUFACTURER := DEV-ICE-SOFTWARE-TECHNOLOGIES

# DIOS Core Components (Zero Material Design, Zero SystemUI/Launcher3/Settings/Dialer)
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
