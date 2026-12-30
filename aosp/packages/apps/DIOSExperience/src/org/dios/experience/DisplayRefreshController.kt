//
// SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
// SPDX-License-Identifier: Apache-2.0
//

package org.dios.experience

import android.content.Context
import android.provider.Settings
import android.util.Log
import kotlin.math.abs
import kotlin.math.roundToInt

data class RefreshRateOption(
    val id: String,
    val minHz: Float,
    val peakHz: Float,
    val isAuto: Boolean,
    val displayHz: Int,
)

/**
 * Derives real refresh-rate choices from {@code Display.getSupportedModes()}
 * and persists them via {@code Settings.System} ({@code min_refresh_rate} /
 * {@code peak_refresh_rate}).
 */
object DisplayRefreshController {
    private const val TAG = "DisplayRefreshController"

    fun availableOptions(context: Context): List<RefreshRateOption> {
        val modes = context.display?.supportedModes ?: return emptyList()
        val hzSteps = modes
            .map { it.refreshRate.roundToInt() }
            .filter { it >= 59 }
            .distinct()
            .sortedDescending()
        if (hzSteps.isEmpty()) return emptyList()

        val maxHz = hzSteps.first()
        val options = mutableListOf<RefreshRateOption>()
        if (hzSteps.size > 1) {
            options.add(
                RefreshRateOption(
                    id = "auto_$maxHz",
                    minHz = 0f,
                    peakHz = maxHz.toFloat(),
                    isAuto = true,
                    displayHz = maxHz,
                )
            )
        }
        for (hz in hzSteps) {
            options.add(
                RefreshRateOption(
                    id = "fixed_$hz",
                    minHz = hz.toFloat(),
                    peakHz = hz.toFloat(),
                    isAuto = false,
                    displayHz = hz,
                )
            )
        }
        return options
    }

    fun currentSelectionId(context: Context, options: List<RefreshRateOption>): String {
        if (options.isEmpty()) return ""
        val resolver = context.contentResolver
        val defaultMax = options.maxOf { it.displayHz }.toFloat()
        val minHz = Settings.System.getFloat(resolver, Settings.System.MIN_REFRESH_RATE, 0f)
        val peakHz = Settings.System.getFloat(
            resolver,
            Settings.System.PEAK_REFRESH_RATE,
            defaultMax,
        )
        if (minHz <= 1f) {
            val auto = options.firstOrNull { it.isAuto }
            if (auto != null) return auto.id
        }
        val best = options.filter { !it.isAuto }.minByOrNull {
            abs(it.peakHz - peakHz) + abs(it.minHz - minHz)
        }
        return best?.id ?: options.first().id
    }

    fun apply(context: Context, option: RefreshRateOption): Boolean = try {
        val resolver = context.contentResolver
        val okPeak = Settings.System.putFloat(
            resolver,
            Settings.System.PEAK_REFRESH_RATE,
            option.peakHz,
        )
        val okMin = Settings.System.putFloat(
            resolver,
            Settings.System.MIN_REFRESH_RATE,
            option.minHz,
        )
        okPeak && okMin
    } catch (t: Throwable) {
        Log.w(TAG, "Failed to update refresh rate: ${t.message}")
        false
    }
}
