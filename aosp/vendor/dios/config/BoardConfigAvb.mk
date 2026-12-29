#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# Unified AVB-Yellow custom-key build contract (compatible with CRATES/aura-avb
# and WebFastboot relock). Strictly fail-closed when avb_lock_mode == yellow-custom-key.
#

ifeq ($(DIOS_AVB_LOCK_MODE),yellow-custom-key)
  ifeq ($(strip $(DIOS_AVB_KEY_DIR)),)
    $(error DIOS AVB Yellow mode requires DIOS_AVB_KEY_DIR containing avb_rsa4096.pem; refusing to sign with AOSP testkeys)
  endif
  ifeq ($(wildcard $(DIOS_AVB_KEY_DIR)/avb_rsa4096.pem),)
    $(error Missing $(DIOS_AVB_KEY_DIR)/avb_rsa4096.pem for DIOS AVB Yellow signing; refusing to fall back to testkeys)
  endif

  BOARD_AVB_ENABLE := true
  BOARD_AVB_ALGORITHM := SHA256_RSA4096
  BOARD_AVB_KEY_PATH := $(DIOS_AVB_KEY_DIR)/avb_rsa4096.pem
  BOARD_AVB_MAKE_VBMETA_IMAGE_ARGS := --flags 0

  ifneq ($(wildcard $(DIOS_AVB_KEY_DIR)/ota_releasekey.x509.pem),)
    PRODUCT_EXTRA_RECOVERY_KEYS += $(DIOS_AVB_KEY_DIR)/ota_releasekey
  endif
endif
