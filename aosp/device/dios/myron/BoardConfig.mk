#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# DIOS Clean AOSP 17 Board Configuration — POCO F8 Ultra (myron / SM8850-AC)
#

DEVICE_PATH := device/dios/myron

# Inherit SM8850 common platform & central DIOS SEPolicy
include device/dios/sm8850-common/BoardConfigCommon.mk
include vendor/dios/config/BoardConfigDios.mk

# Optional extracted HyperOS device vendor BoardConfig (included before
# filesystem-type selection so prebuilt vendor/odm/dlkm images disable source builds)
-include vendor/xiaomi/myron/BoardConfigVendor.mk

# Display density
TARGET_SCREEN_DENSITY := 420

# Verified POCO F8 Ultra (myron) partition sizes
BOARD_BOOTIMAGE_PARTITION_SIZE := 100663296
BOARD_DTBOIMG_PARTITION_SIZE := 23068672
BOARD_INIT_BOOT_IMAGE_PARTITION_SIZE := 8388608
BOARD_RECOVERYIMAGE_PARTITION_SIZE := 104857600
BOARD_VENDOR_BOOTIMAGE_PARTITION_SIZE := 100663296
BOARD_PVMFWIMAGE_PARTITION_SIZE := 1048576

BOARD_SUPER_PARTITION_SIZE := 13421772800
BOARD_SUPER_PARTITION_GROUPS := qti_dynamic_partitions
BOARD_QTI_DYNAMIC_PARTITIONS_SIZE := 13417578496
BOARD_QTI_DYNAMIC_PARTITIONS_PARTITION_LIST := system system_dlkm system_ext product vendor vendor_dlkm odm

# Copy-out mappings for all dynamic partitions
BOARD_PARTITION_LIST := $(call to-upper,$(BOARD_QTI_DYNAMIC_PARTITIONS_PARTITION_LIST))
$(foreach p,$(BOARD_PARTITION_LIST),$(eval TARGET_COPY_OUT_$(p) := $(call to-lower,$(p))))

# From-source Clean AOSP 17 + DIOS partitions
BOARD_SYSTEMIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_SYSTEM_EXTIMAGE_FILE_SYSTEM_TYPE := ext4
BOARD_PRODUCTIMAGE_FILE_SYSTEM_TYPE := ext4

# Build vendor/odm/dlkm from source only when matching prebuilt images are absent
ifndef BOARD_PREBUILT_VENDORIMAGE
BOARD_VENDORIMAGE_FILE_SYSTEM_TYPE := ext4
endif
ifndef BOARD_PREBUILT_ODMIMAGE
BOARD_ODMIMAGE_FILE_SYSTEM_TYPE := ext4
endif
ifndef BOARD_PREBUILT_VENDOR_DLKMIMAGE
BOARD_VENDOR_DLKMIMAGE_FILE_SYSTEM_TYPE := ext4
endif
ifndef BOARD_PREBUILT_SYSTEM_DLKMIMAGE
BOARD_SYSTEM_DLKMIMAGE_FILE_SYSTEM_TYPE := ext4
endif

# Generous dynamic partition headroom for AURA-GApps (profile_dios_snapdragon)
# Avoids Error-70 out-of-space workarounds when flashing GApps onto vanilla builds.
ifeq ($(or $(WITH_AURA_GAPPS),none),none)
BOARD_PRODUCTIMAGE_PARTITION_RESERVED_SIZE := 2147483648
BOARD_SYSTEM_EXTIMAGE_PARTITION_RESERVED_SIZE := 536870912
BOARD_SYSTEMIMAGE_PARTITION_RESERVED_SIZE := 536870912
else
BOARD_PRODUCTIMAGE_PARTITION_RESERVED_SIZE := 536870912
BOARD_SYSTEM_EXTIMAGE_PARTITION_RESERVED_SIZE := 268435456
BOARD_SYSTEMIMAGE_PARTITION_RESERVED_SIZE := 268435456
endif

# Prebuilt GKI 6.12 kernel / DTBO from extracted HyperOS firmware
TARGET_NO_KERNEL := false
ifneq ($(wildcard vendor/xiaomi/myron/prebuilt/Image),)
TARGET_PREBUILT_KERNEL := vendor/xiaomi/myron/prebuilt/Image
endif
ifneq ($(wildcard vendor/xiaomi/myron/prebuilt/dtbo.img),)
BOARD_PREBUILT_DTBOIMAGE := vendor/xiaomi/myron/prebuilt/dtbo.img
endif

# Device-specific vendor kernel modules (DLKMs)
BOARD_VENDOR_KERNEL_MODULES_LOAD += \
    tfa98xx_dlkm.ko \
    focaltech_touch_3683.ko \
    nxp-nci.ko \
    sc96281_charger.ko

BOARD_VENDOR_RAMDISK_RECOVERY_KERNEL_MODULES_LOAD += \
    focaltech_touch_3683.ko \
    sc96281_charger.ko
