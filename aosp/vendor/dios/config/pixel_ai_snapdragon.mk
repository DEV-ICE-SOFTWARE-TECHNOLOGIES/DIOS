#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# DIOS AI & Pixel-Feature Foundation for Snapdragon (Clean AOSP 17)
#
# Hard Tensor Separation:
#   - Never ship Google pixel_experience_20xx.xml wholesale.
#   - Never include Tensor-only runtime blobs (*edgetpu*, DarwiNN, Tensor AICore).
#   - Keep native AOSP 17 SystemUI & Settings (exclude SystemUIGoogle,
#     SettingsGoogle, Flipendo, GoogleCamera). Pixel Launcher is provided by
#     built-in AURA-GApps.
#   - Gemini Nano (com.google.android.aicore) targets the native Qualcomm
#     Hexagon HTP / QNN FastRPC path (/dev/fastrpc-cdsp, libQnnHtp*.so,
#     libcdsprpc.so) provided by the device vendor tree.
#

# Curated non-Tensor sysconfig capabilities & power-save allowlist seam
PRODUCT_COPY_FILES += \
    vendor/dios/sysconfig/dios-pixel-snapdragon.xml:$(TARGET_COPY_OUT_PRODUCT)/etc/sysconfig/dios-pixel-snapdragon.xml \
    vendor/dios/permissions/privapp-permissions-dios-aicore.xml:$(TARGET_COPY_OUT_PRODUCT)/etc/permissions/privapp-permissions-dios-aicore.xml

# Safe software/IME/assistant product properties (no display, modem, or Tensor props)
PRODUCT_PRODUCT_PROPERTIES += \
    ro.com.google.clientidbase=android-google \
    ro.opa.eligible_device=true \
    ro.com.google.ime.system_lm_dir=/product/usr/share/ime/google/d3_lms \
    ro.setupwizard.mode=optional \
    ro.dios.ai.backend=qnn_hexagon \
    ro.dios.ai.tensor_excluded=true

# Expected Qualcomm Hexagon HTP / QNN library contract for AICore (no proprietary binaries bundled)
DIOS_EXPECTED_QNN_PUBLIC_LIBS := \
    libQnnHtp.so \
    libQnnHtpPrepare.so \
    libQnnHtpV81Stub.so \
    libQnnSystem.so \
    libQnnCpu.so \
    libQnnGpu.so \
    libQnnGenAiTransformer.so \
    libcdsprpc.so
