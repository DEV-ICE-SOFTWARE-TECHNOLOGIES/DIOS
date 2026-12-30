//
// SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
// SPDX-License-Identifier: Apache-2.0
//

package org.dios.experience

import android.content.Context
import android.content.om.IOverlayManager
import android.content.om.OverlayInfo
import android.os.ServiceManager
import android.os.UserHandle
import android.util.Log

data class DiscoveredOverlay(
    val packageName: String,
    val label: String,
    val enabled: Boolean,
)

data class ThemeOverlaysSnapshot(
    val oledBlackEnabled: Boolean = false,
    val materialXEnabled: Boolean = false,
    val iconShapes: List<DiscoveredOverlay> = emptyList(),
    val iconPacks: List<DiscoveredOverlay> = emptyList(),
)

/**
 * Dynamic {@link IOverlayManager} controller for opt-in Material X / OLED RROs
 * and any installed system icon-shape or icon-pack overlays.
 */
object OverlayController {
    private const val TAG = "OverlayController"
    const val PKG_OLED_BLACK = "org.dios.overlay.oled_black"
    const val PKG_MATERIAL_X = "org.dios.overlay.material_x"

    private const val CAT_ICON_SHAPE = "android.theme.customization.adaptive_icon_shape"
    private const val CAT_ICON_PACK_PREFIX = "android.theme.customization.icon_pack"

    private fun overlayManager(): IOverlayManager? = try {
        IOverlayManager.Stub.asInterface(ServiceManager.getService(Context.OVERLAY_SERVICE))
    } catch (t: Throwable) {
        Log.w(TAG, "Unable to acquire IOverlayManager: ${t.message}")
        null
    }

    fun snapshot(context: Context): ThemeOverlaysSnapshot {
        val om = overlayManager() ?: return ThemeOverlaysSnapshot()
        val userId = UserHandle.myUserId()
        val pm = context.packageManager
        val infos: List<OverlayInfo> = try {
            om.getOverlayInfosForTarget("android", userId) ?: emptyList()
        } catch (t: Throwable) {
            Log.w(TAG, "getOverlayInfosForTarget failed: ${t.message}")
            return ThemeOverlaysSnapshot()
        }

        val oledEnabled = infos.any { it.packageName == PKG_OLED_BLACK && it.isEnabled }
        val materialXEnabled = infos.any { it.packageName == PKG_MATERIAL_X && it.isEnabled }

        val shapes = infos
            .filter { info ->
                info.category == CAT_ICON_SHAPE ||
                    info.packageName.startsWith("com.android.theme.icon.")
            }
            .map { info -> info.toDiscovered(pm) }
            .sortedBy { it.label }

        val packs = infos
            .filter { info ->
                (info.category?.startsWith(CAT_ICON_PACK_PREFIX) == true) ||
                    info.packageName.startsWith("com.android.theme.icon_pack.")
            }
            .map { info -> info.toDiscovered(pm) }
            .sortedBy { it.label }

        return ThemeOverlaysSnapshot(
            oledBlackEnabled = oledEnabled,
            materialXEnabled = materialXEnabled,
            iconShapes = shapes,
            iconPacks = packs,
        )
    }

    fun setOverlayEnabled(packageName: String, enabled: Boolean): Boolean {
        val om = overlayManager() ?: return false
        val userId = UserHandle.myUserId()
        return try {
            val ok = om.setEnabled(packageName, enabled, userId)
            if (ok && enabled) {
                om.setHighestPriority(packageName, userId)
            }
            ok
        } catch (t: Throwable) {
            Log.w(TAG, "setEnabled($packageName, $enabled) failed: ${t.message}")
            false
        }
    }

    fun selectExclusive(group: List<DiscoveredOverlay>, selectedPackage: String?): Boolean {
        val om = overlayManager() ?: return false
        val userId = UserHandle.myUserId()
        var allOk = true
        for (item in group) {
            val shouldEnable = item.packageName == selectedPackage
            if (item.enabled == shouldEnable) continue
            try {
                if (!om.setEnabled(item.packageName, shouldEnable, userId)) {
                    allOk = false
                } else if (shouldEnable) {
                    om.setHighestPriority(item.packageName, userId)
                }
            } catch (t: Throwable) {
                Log.w(TAG, "selectExclusive(${item.packageName}) failed: ${t.message}")
                allOk = false
            }
        }
        return allOk
    }

    private fun OverlayInfo.toDiscovered(pm: android.content.pm.PackageManager): DiscoveredOverlay {
        val label = try {
            val appInfo = pm.getApplicationInfo(packageName, 0)
            pm.getApplicationLabel(appInfo).toString()
        } catch (_: Throwable) {
            packageName.substringAfterLast('.')
        }
        return DiscoveredOverlay(
            packageName = packageName,
            label = label,
            enabled = isEnabled,
        )
    }
}
