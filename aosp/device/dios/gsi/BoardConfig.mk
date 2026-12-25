# DIOS Barebone AOSP 17 GSI Board Configuration (ARM64)
include build/make/target/board/BoardConfigGsiCommon.mk

TARGET_ARCH := arm64
TARGET_ARCH_VARIANT := armv8-a
TARGET_CPU_ABI := arm64-v8a
TARGET_CPU_VARIANT := generic

TARGET_2ND_ARCH := arm
TARGET_2ND_ARCH_VARIANT := armv8-a
TARGET_2ND_CPU_ABI := armeabi-v7a
TARGET_2ND_CPU_ABI2 := armeabi
TARGET_2ND_CPU_VARIANT := generic

BOARD_SYSTEMIMAGE_FILE_SYSTEM_TYPE := ext4

# Enforcing SELinux policy for diosd (never permissive)
SYSTEM_EXT_PRIVATE_SEPOLICY_DIRS += packages/services/DIOSDaemon/sepolicy
