/*
 * SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
 * SPDX-License-Identifier: Apache-2.0
 */

package org.dios.bridge;

interface IDIOSHardwareService {
    boolean isAuradAvailable();
    String probeCapabilities();
    String getTelemetry();
    boolean isXiaomiTouchAvailable();
    boolean getTouchFeatureEnabled(String feature);
    int getTouchFeatureRaw(String feature);
    boolean setTouchFeature(String feature, boolean enabled);
    String syncThemeAccent(String accentHex, String themeId, String locale);
}
