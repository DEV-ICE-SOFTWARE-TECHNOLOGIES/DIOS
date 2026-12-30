//
// SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
// SPDX-License-Identifier: Apache-2.0
//

package org.dios.experience

import android.content.res.Configuration
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import java.util.Locale

class MainActivity : ComponentActivity() {
    private lateinit var bridgeClient: HardwareBridgeClient

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        bridgeClient = HardwareBridgeClient(this)
        bridgeClient.bind()

        setContent {
            val scope = rememberCoroutineScope()
            val bridgeState by bridgeClient.state.collectAsStateWithLifecycle()
            var overlays by remember { mutableStateOf(OverlayController.snapshot(this)) }
            var qsState by remember { mutableStateOf(QsSettingsController.snapshot(this)) }
            val refreshOptions = remember { DisplayRefreshController.availableOptions(this) }
            var selectedRefreshId by remember {
                mutableStateOf(DisplayRefreshController.currentSelectionId(this, refreshOptions))
            }
            var syncStatusMessage by remember { mutableStateOf<String?>(null) }
            var syncInProgress by remember { mutableStateOf(false) }

            val accentHex = remember(resources.configuration) { resolveAccentHex() }
            val auraThemeId = remember(overlays.oledBlackEnabled, resources.configuration) {
                val isDark = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
                    Configuration.UI_MODE_NIGHT_YES
                when {
                    isDark && overlays.oledBlackEnabled -> "g100"
                    isDark -> "g90"
                    else -> "white"
                }
            }
            val auraLocale = remember(resources.configuration) {
                val lang = Locale.getDefault().language.lowercase(Locale.ROOT)
                if (lang == "de") "de" else "en"
            }

            androidx.compose.runtime.LaunchedEffect(Unit) {
                // Give bindService a brief moment to connect on first frame.
                repeat(10) {
                    val st = bridgeClient.refresh()
                    if (st.connected) return@LaunchedEffect
                    delay(150)
                }
            }

            fun applyPreset(preset: StylePreset) {
                scope.launch {
                    when (preset) {
                        StylePreset.PIXEL_17_STOCK -> {
                            OverlayController.setOverlayEnabled(OverlayController.PKG_OLED_BLACK, false)
                            OverlayController.setOverlayEnabled(OverlayController.PKG_MATERIAL_X, false)
                            QsSettingsController.setLayoutMode(this@MainActivity, QsSettingsController.MODE_PIXEL17)
                            QsSettingsController.setBrightnessInQqs(this@MainActivity, false)
                            QsSettingsController.setSplitOneTap(this@MainActivity, false)
                        }
                        StylePreset.MATERIAL_X -> {
                            OverlayController.setOverlayEnabled(OverlayController.PKG_OLED_BLACK, true)
                            OverlayController.setOverlayEnabled(OverlayController.PKG_MATERIAL_X, true)
                            QsSettingsController.setLayoutMode(this@MainActivity, QsSettingsController.MODE_MATERIAL_X_COMPACT)
                            QsSettingsController.setBrightnessInQqs(this@MainActivity, true)
                            QsSettingsController.setSplitOneTap(this@MainActivity, true)
                        }
                        StylePreset.PEAK_ANDROID_11 -> {
                            OverlayController.setOverlayEnabled(OverlayController.PKG_OLED_BLACK, false)
                            OverlayController.setOverlayEnabled(OverlayController.PKG_MATERIAL_X, true)
                            QsSettingsController.setLayoutMode(this@MainActivity, QsSettingsController.MODE_MATERIAL_X_COMPACT)
                            QsSettingsController.setBrightnessInQqs(this@MainActivity, true)
                            QsSettingsController.setSplitOneTap(this@MainActivity, true)
                        }
                    }
                    overlays = OverlayController.snapshot(this@MainActivity)
                    qsState = QsSettingsController.snapshot(this@MainActivity)
                }
            }

            DIOSExperienceTheme(oledBlack = overlays.oledBlackEnabled) {
                DIOSExperienceScreen(
                    overlays = overlays,
                    qsState = qsState,
                    refreshOptions = refreshOptions,
                    selectedRefreshId = selectedRefreshId,
                    bridgeState = bridgeState,
                    accentHex = accentHex,
                    auraThemeId = auraThemeId,
                    auraLocale = auraLocale,
                    syncInProgress = syncInProgress,
                    syncStatusMessage = syncStatusMessage,
                    onBack = { finish() },
                    onSelectPreset = ::applyPreset,
                    onToggleOledBlack = { enabled ->
                        OverlayController.setOverlayEnabled(OverlayController.PKG_OLED_BLACK, enabled)
                        overlays = OverlayController.snapshot(this)
                    },
                    onToggleMaterialX = { enabled ->
                        OverlayController.setOverlayEnabled(OverlayController.PKG_MATERIAL_X, enabled)
                        overlays = OverlayController.snapshot(this)
                    },
                    onSelectIconShape = { pkg ->
                        OverlayController.selectExclusive(overlays.iconShapes, pkg)
                        overlays = OverlayController.snapshot(this)
                    },
                    onSelectIconPack = { pkg ->
                        OverlayController.selectExclusive(overlays.iconPacks, pkg)
                        overlays = OverlayController.snapshot(this)
                    },
                    onSelectQsLayout = { mode ->
                        QsSettingsController.setLayoutMode(this, mode)
                        qsState = QsSettingsController.snapshot(this)
                    },
                    onToggleBrightnessInQqs = { enabled ->
                        QsSettingsController.setBrightnessInQqs(this, enabled)
                        qsState = QsSettingsController.snapshot(this)
                    },
                    onToggleSplitOneTap = { enabled ->
                        QsSettingsController.setSplitOneTap(this, enabled)
                        qsState = QsSettingsController.snapshot(this)
                    },
                    onRestoreSplitTiles = {
                        QsSettingsController.restoreSplitConnectivityTiles(this)
                        qsState = QsSettingsController.snapshot(this)
                    },
                    onSelectRefreshOption = { option ->
                        if (DisplayRefreshController.apply(this, option)) {
                            selectedRefreshId = option.id
                        }
                    },
                    onToggleTouchFeature = { feature, enabled ->
                        scope.launch {
                            bridgeClient.setTouchFeature(feature, enabled)
                        }
                    },
                    onSyncAccent = {
                        scope.launch {
                            syncInProgress = true
                            val result = bridgeClient.syncThemeAccent(accentHex, auraThemeId, auraLocale)
                            syncStatusMessage = if (result != null) {
                                getString(R.string.aura_sync_success)
                            } else {
                                getString(R.string.aura_sync_failed)
                            }
                            syncInProgress = false
                        }
                    },
                )
            }
        }
    }

    override fun onDestroy() {
        bridgeClient.unbind()
        super.onDestroy()
    }

    private fun resolveAccentHex(): String {
        val colorInt = getColor(android.R.color.system_accent1_500)
        return String.format(Locale.ROOT, "#%06X", colorInt and 0xFFFFFF)
    }
}
