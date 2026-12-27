#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# DIOS (DevIce Operating System) - Barebone Clean AOSP 17 ARM64 GSI Product
#

$(call inherit-product, $(SRC_TARGET_DIR)/product/core_64_bit.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/generic_system.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/telephony_system.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/media_system_ext.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/telephony_system_ext.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/base_product.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/board/generic_arm64/device.mk)
$(call inherit-product, $(SRC_TARGET_DIR)/product/gsi_release.mk)

# Shared DIOS Core & optional AURA-GApps integration
$(call inherit-product, vendor/dios/config/common.mk)
$(call inherit-product, vendor/dios/config/aura_gapps.mk)

PRODUCT_NAME := dios_arm64
PRODUCT_DEVICE := gsi
PRODUCT_BRAND := DIOS
PRODUCT_MODEL := DIOS Generic System Image
PRODUCT_MANUFACTURER := DEV-ICE-SOFTWARE-TECHNOLOGIES
