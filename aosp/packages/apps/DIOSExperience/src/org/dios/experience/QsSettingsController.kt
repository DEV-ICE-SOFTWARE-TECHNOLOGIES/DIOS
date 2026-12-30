//
// SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
// SPDX-License-Identifier: Apache-2.0
//

package org.dios.experience

import android.content.Context
import android.provider.Settings

data class QsSettingsSnapshot(
    val layoutMode: String = QsSettingsController.MODE_PIXEL17,
    val brightnessInQqs: Boolean = false,
    val splitOneTap: Boolean = false,
    val hasWifiTile: Boolean = true,
    val hasCellTile: Boolean = true,
)

/**
 * Reads and writes the {@code Settings.Secure} flags observed live by SystemUI's
 * {@code DiosQsStyleInteractor}.
 */
object QsSettingsController {
    const val KEY_LAYOUT_MODE = "dios_qs_layout_mode"
    const val KEY_BRIGHTNESS_IN_QQS = "dios_qs_brightness_in_qqs"
    const val KEY_SPLIT_ONE_TAP = "dios_qs_split_one_tap"
    const val KEY_SYSUI_QS_TILES = "sysui_qs_tiles"

    const val MODE_PIXEL17 = "pixel17"
    const val MODE_MATERIAL_X_COMPACT = "material_x_compact"

    fun snapshot(context: Context): QsSettingsSnapshot {
        val cr = context.contentResolver
        val layout = Settings.Secure.getString(cr, KEY_LAYOUT_MODE) ?: MODE_PIXEL17
        val brightness = Settings.Secure.getInt(cr, KEY_BRIGHTNESS_IN_QQS, 0) == 1
        val splitOneTap = Settings.Secure.getInt(cr, KEY_SPLIT_ONE_TAP, 0) == 1
        val tiles = parseTiles(Settings.Secure.getString(cr, KEY_SYSUI_QS_TILES))
        return QsSettingsSnapshot(
            layoutMode = if (layout == MODE_MATERIAL_X_COMPACT) {
                MODE_MATERIAL_X_COMPACT
            } else {
                MODE_PIXEL17
            },
            brightnessInQqs = brightness,
            splitOneTap = splitOneTap,
            hasWifiTile = tiles.isEmpty() || tiles.contains("wifi"),
            hasCellTile = tiles.isEmpty() || tiles.contains("cell"),
        )
    }

    fun setLayoutMode(context: Context, mode: String) {
        val safe = if (mode == MODE_MATERIAL_X_COMPACT) MODE_MATERIAL_X_COMPACT else MODE_PIXEL17
        Settings.Secure.putString(context.contentResolver, KEY_LAYOUT_MODE, safe)
    }

    fun setBrightnessInQqs(context: Context, enabled: Boolean) {
        Settings.Secure.putInt(context.contentResolver, KEY_BRIGHTNESS_IN_QQS, if (enabled) 1 else 0)
    }

    fun setSplitOneTap(context: Context, enabled: Boolean) {
        Settings.Secure.putInt(context.contentResolver, KEY_SPLIT_ONE_TAP, if (enabled) 1 else 0)
    }

    fun restoreSplitConnectivityTiles(context: Context) {
        val cr = context.contentResolver
        val current = parseTiles(Settings.Secure.getString(cr, KEY_SYSUI_QS_TILES)).toMutableList()
        if (!current.contains("cell")) {
            val insertAt = if (current.contains("bt")) current.indexOf("bt") + 1 else 0
            current.add(insertAt.coerceAtMost(current.size), "cell")
        }
        if (!current.contains("wifi")) {
            current.add(0, "wifi")
        }
        Settings.Secure.putString(cr, KEY_SYSUI_QS_TILES, current.joinToString(","))
    }

    private fun parseTiles(raw: String?): List<String> {
        if (raw.isNullOrBlank()) return emptyList()
        return raw.split(",").map { it.trim() }.filter { it.isNotEmpty() }
    }
}
