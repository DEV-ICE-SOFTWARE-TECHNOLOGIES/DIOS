#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# Central DIOS SEPolicy registration (strict Enforcing; never permissive)
#

SYSTEM_EXT_PRIVATE_SEPOLICY_DIRS += \
    packages/services/DIOSDaemon/sepolicy \
    vendor/dios/sepolicy/private

# Unified AVB-Yellow custom-key build contract (fail-closed)
include vendor/dios/config/BoardConfigAvb.mk

# AOSP 17 first_stage_init IsRecoveryMode() requires /system/bin/recovery to exist
# while aura_recovery_bin overrides `recovery` with stem `aura_recovery`.
ifeq ($(WITH_AURA_RECOVERY),true)
BOARD_RECOVERY_IMAGE_PREPARE = ln -sf aura_recovery $(TARGET_RECOVERY_ROOT_OUT)/system/bin/recovery
endif
