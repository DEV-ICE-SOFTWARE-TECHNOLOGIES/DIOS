#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# DIOS AI & Pixel-Feature Foundation for Snapdragon (Clean AOSP 17)
#
# Hard Tensor Separation:
#   - Never include Tensor-only runtime blobs (*edgetpu*, DarwiNN, Tensor AICore).
#   - Keep native AOSP 17 SystemUI & Settings (exclude SystemUIGoogle,
#     SettingsGoogle, Flipendo, GoogleCamera). Pixel Launcher is provided by
#     built-in AURA-GApps.
#   - Verified on myron (SM8850-AC):
#       * QNN 2.33 / Hexagon HTP V81 libs live in /odm/lib64/
#       * Hexagon HTP V81 skels live in /odm/lib/rfsa/adsp/
#       * FastRPC client libs (libcdsprpc.so, libadsprpc.so) live in /vendor/lib64/
#         and are exposed via /vendor/etc/public.libraries.txt
#       * FastRPC device node: /dev/fastrpc-cdsp (vendor_qdsp_device)
#

# Curated non-Tensor sysconfig capabilities & power-save allowlist seam
PRODUCT_COPY_FILES += \
    vendor/dios/sysconfig/dios-pixel-snapdragon.xml:$(TARGET_COPY_OUT_PRODUCT)/etc/sysconfig/dios-pixel-snapdragon.xml \
    vendor/dios/permissions/privapp-permissions-dios-aicore.xml:$(TARGET_COPY_OUT_PRODUCT)/etc/permissions/privapp-permissions-dios-aicore.xml

# Snapdragon AI / QNN runtime bridge properties
PRODUCT_PRODUCT_PROPERTIES += \
    ro.dios.ai.backend=qnn_hexagon \
    ro.dios.ai.qnn_lib_dir=/odm/lib64 \
    ro.dios.ai.fastrpc_node=/dev/fastrpc-cdsp \
    ro.dios.ai.tensor_excluded=true

# Expected Qualcomm Hexagon HTP V81 / QNN 2.33 library contract on myron (/odm/lib64 + /vendor/lib64)
DIOS_EXPECTED_QNN_PUBLIC_LIBS := \
    libQnnHtp.so \
    libQnnHtpPrepare.so \
    libQnnHtpV81Stub.so \
    libQnnHtpV81CalculatorStub.so \
    libQnnSystem.so \
    libQnnCpu.so \
    libQnnGpu.so \
    libQnnGenAiTransformer.so \
    libQnnGenAiTransformerModel.so \
    libQnnGenAiTransformerCpuOpPkg.so \
    libQnnTFLiteDelegate.so \
    libSNPE.so \
    libcdsprpc.so \
    libadsprpc.so
