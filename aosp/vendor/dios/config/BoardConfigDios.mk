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
