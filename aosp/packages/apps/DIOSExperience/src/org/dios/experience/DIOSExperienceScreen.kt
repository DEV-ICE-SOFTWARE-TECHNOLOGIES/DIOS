//
// SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
// SPDX-License-Identifier: Apache-2.0
//

package org.dios.experience

import android.graphics.Color as AndroidColor
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material3.Button
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LargeTopAppBar
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp

enum class StylePreset {
    PIXEL_17_STOCK,
    MATERIAL_X,
    PEAK_ANDROID_11,
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DIOSExperienceScreen(
    overlays: ThemeOverlaysSnapshot,
    qsState: QsSettingsSnapshot,
    refreshOptions: List<RefreshRateOption>,
    selectedRefreshId: String,
    bridgeState: HardwareBridgeState,
    accentHex: String,
    auraThemeId: String,
    auraLocale: String,
    syncInProgress: Boolean,
    syncStatusMessage: String?,
    onBack: () -> Unit,
    onSelectPreset: (StylePreset) -> Unit,
    onToggleOledBlack: (Boolean) -> Unit,
    onToggleMaterialX: (Boolean) -> Unit,
    onSelectIconShape: (String?) -> Unit,
    onSelectIconPack: (String?) -> Unit,
    onSelectQsLayout: (String) -> Unit,
    onToggleBrightnessInQqs: (Boolean) -> Unit,
    onToggleSplitOneTap: (Boolean) -> Unit,
    onRestoreSplitTiles: () -> Unit,
    onSelectRefreshOption: (RefreshRateOption) -> Unit,
    onToggleTouchFeature: (String, Boolean) -> Unit,
    onSyncAccent: () -> Unit,
) {
    val scrollBehavior = TopAppBarDefaults.exitUntilCollapsedScrollBehavior()
    val activePreset = when {
        !overlays.oledBlackEnabled &&
            !overlays.materialXEnabled &&
            qsState.layoutMode == QsSettingsController.MODE_PIXEL17 &&
            !qsState.brightnessInQqs &&
            !qsState.splitOneTap -> StylePreset.PIXEL_17_STOCK
        overlays.oledBlackEnabled &&
            overlays.materialXEnabled &&
            qsState.layoutMode == QsSettingsController.MODE_MATERIAL_X_COMPACT -> StylePreset.MATERIAL_X
        !overlays.oledBlackEnabled &&
            overlays.materialXEnabled &&
            qsState.layoutMode == QsSettingsController.MODE_MATERIAL_X_COMPACT -> StylePreset.PEAK_ANDROID_11
        else -> null
    }

    Scaffold(
        modifier = Modifier.nestedScroll(scrollBehavior.nestedScrollConnection),
        containerColor = MaterialTheme.colorScheme.background,
        topBar = {
            LargeTopAppBar(
                title = { Text(stringResource(R.string.dios_experience_title)) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Rounded.ArrowBack,
                            contentDescription = stringResource(R.string.back),
                        )
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.background,
                    scrolledContainerColor = MaterialTheme.colorScheme.surfaceContainer,
                ),
                scrollBehavior = scrollBehavior,
            )
        },
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            // Section 1: Appearance & Material X
            SectionCard(title = stringResource(R.string.section_appearance)) {
                Text(
                    text = stringResource(R.string.preset_label),
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Spacer(Modifier.height(8.dp))
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    FilterChip(
                        selected = activePreset == StylePreset.PIXEL_17_STOCK,
                        onClick = { onSelectPreset(StylePreset.PIXEL_17_STOCK) },
                        label = { Text(stringResource(R.string.preset_pixel17)) },
                    )
                    FilterChip(
                        selected = activePreset == StylePreset.MATERIAL_X,
                        onClick = { onSelectPreset(StylePreset.MATERIAL_X) },
                        label = { Text(stringResource(R.string.preset_material_x)) },
                    )
                    FilterChip(
                        selected = activePreset == StylePreset.PEAK_ANDROID_11,
                        onClick = { onSelectPreset(StylePreset.PEAK_ANDROID_11) },
                        label = { Text(stringResource(R.string.preset_peak_a11)) },
                    )
                }

                SectionDivider()
                SwitchRow(
                    title = stringResource(R.string.oled_black_title),
                    summary = stringResource(R.string.oled_black_summary),
                    checked = overlays.oledBlackEnabled,
                    onCheckedChange = onToggleOledBlack,
                )
                SectionDivider()
                SwitchRow(
                    title = stringResource(R.string.material_x_geom_title),
                    summary = stringResource(R.string.material_x_geom_summary),
                    checked = overlays.materialXEnabled,
                    onCheckedChange = onToggleMaterialX,
                )

                if (overlays.iconShapes.isNotEmpty()) {
                    SectionDivider()
                    OverlayChipGroup(
                        label = stringResource(R.string.icon_shape_label),
                        items = overlays.iconShapes,
                        onSelect = onSelectIconShape,
                    )
                }
                if (overlays.iconPacks.isNotEmpty()) {
                    SectionDivider()
                    OverlayChipGroup(
                        label = stringResource(R.string.icon_pack_label),
                        items = overlays.iconPacks,
                        onSelect = onSelectIconPack,
                    )
                }
            }

            // Section 2: Quick Settings (Material X / Android 11 Compact)
            SectionCard(title = stringResource(R.string.section_qs)) {
                Text(
                    text = stringResource(R.string.qs_layout_label),
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Spacer(Modifier.height(8.dp))
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    FilterChip(
                        selected = qsState.layoutMode == QsSettingsController.MODE_PIXEL17,
                        onClick = { onSelectQsLayout(QsSettingsController.MODE_PIXEL17) },
                        label = { Text(stringResource(R.string.qs_layout_pixel17)) },
                    )
                    FilterChip(
                        selected = qsState.layoutMode == QsSettingsController.MODE_MATERIAL_X_COMPACT,
                        onClick = { onSelectQsLayout(QsSettingsController.MODE_MATERIAL_X_COMPACT) },
                        label = { Text(stringResource(R.string.qs_layout_compact)) },
                    )
                }

                SectionDivider()
                SwitchRow(
                    title = stringResource(R.string.qs_brightness_qqs_title),
                    summary = stringResource(R.string.qs_brightness_qqs_summary),
                    checked = qsState.brightnessInQqs,
                    onCheckedChange = onToggleBrightnessInQqs,
                )
                SectionDivider()
                SwitchRow(
                    title = stringResource(R.string.qs_split_onetap_title),
                    summary = stringResource(R.string.qs_split_onetap_summary),
                    checked = qsState.splitOneTap,
                    onCheckedChange = onToggleSplitOneTap,
                )
                SectionDivider()
                if (qsState.hasWifiTile && qsState.hasCellTile) {
                    Text(
                        text = stringResource(R.string.qs_tiles_present),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    Text(
                        text = stringResource(R.string.qs_tiles_missing),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error,
                    )
                    Spacer(Modifier.height(8.dp))
                    OutlinedButton(onClick = onRestoreSplitTiles) {
                        Text(stringResource(R.string.qs_tiles_restore))
                    }
                }
            }

            // Section 3: Display & Touch (Touch controls gated strictly on Xiaomi Touch HAL)
            SectionCard(title = stringResource(R.string.section_display_touch)) {
                if (refreshOptions.isNotEmpty()) {
                    Text(
                        text = stringResource(R.string.refresh_rate_label),
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(8.dp))
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        for (opt in refreshOptions) {
                            val label = if (opt.isAuto) {
                                stringResource(R.string.refresh_rate_auto, opt.displayHz)
                            } else {
                                stringResource(R.string.refresh_rate_fixed, opt.displayHz)
                            }
                            FilterChip(
                                selected = selectedRefreshId == opt.id,
                                onClick = { onSelectRefreshOption(opt) },
                                label = { Text(label) },
                            )
                        }
                    }
                }

                if (bridgeState.xiaomiTouchAvailable) {
                    val touchMeta = listOf(
                        Triple("dt2w", R.string.touch_dt2w_title, R.string.touch_dt2w_summary),
                        Triple("st2w", R.string.touch_st2w_title, R.string.touch_st2w_summary),
                        Triple("sofod", R.string.touch_sofod_title, R.string.touch_sofod_summary),
                        Triple("htsr", R.string.touch_htsr_title, R.string.touch_htsr_summary),
                    )
                    for ((key, titleRes, summaryRes) in touchMeta) {
                        SectionDivider()
                        val snap = bridgeState.touchFeatures[key]
                        val enabled = snap?.enabled == true
                        val summary = if (snap != null && snap.rawRegister >= 0) {
                            "${stringResource(summaryRes)} · ${
                                stringResource(R.string.touch_hal_raw, snap.rawRegister)
                            }"
                        } else {
                            stringResource(summaryRes)
                        }
                        SwitchRow(
                            title = stringResource(titleRes),
                            summary = summary,
                            checked = enabled,
                            onCheckedChange = { onToggleTouchFeature(key, it) },
                        )
                    }
                }
            }

            // Section 4: AURA Engine Bridge
            SectionCard(title = stringResource(R.string.section_aura)) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Icon(
                        imageVector = if (bridgeState.auradOnline) {
                            Icons.Rounded.CheckCircle
                        } else {
                            Icons.Rounded.ErrorOutline
                        },
                        contentDescription = null,
                        tint = if (bridgeState.auradOnline) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            MaterialTheme.colorScheme.error
                        },
                    )
                    Text(
                        text = when {
                            !bridgeState.connected -> stringResource(R.string.bridge_connecting)
                            bridgeState.auradOnline -> stringResource(R.string.aurad_status_online)
                            else -> stringResource(R.string.aurad_status_offline)
                        },
                        style = MaterialTheme.typography.titleSmall,
                    )
                }

                if (!bridgeState.capabilitiesJson.isNullOrBlank()) {
                    Spacer(Modifier.height(8.dp))
                    Text(
                        text = stringResource(R.string.aurad_caps_label),
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(4.dp))
                    Text(
                        text = bridgeState.capabilitiesJson.take(220),
                        style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                SectionDivider()
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = stringResource(R.string.aura_sync_title),
                            style = MaterialTheme.typography.bodyLarge,
                        )
                        Spacer(Modifier.height(2.dp))
                        Text(
                            text = stringResource(
                                R.string.aura_sync_summary,
                                accentHex,
                                auraThemeId,
                                auraLocale,
                            ),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Spacer(Modifier.width(12.dp))
                    Box(
                        modifier = Modifier
                            .size(28.dp)
                            .clip(CircleShape)
                            .background(parseColorSafe(accentHex)),
                    )
                }
                Spacer(Modifier.height(12.dp))
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Button(
                        onClick = onSyncAccent,
                        enabled = bridgeState.connected && bridgeState.auradOnline && !syncInProgress,
                    ) {
                        if (syncInProgress) {
                            CircularProgressIndicator(
                                modifier = Modifier.size(16.dp),
                                strokeWidth = 2.dp,
                            )
                        } else {
                            Icon(
                                imageVector = Icons.Rounded.Sync,
                                contentDescription = null,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                        Spacer(Modifier.width(8.dp))
                        Text(stringResource(R.string.aura_sync_action))
                    }
                    if (syncStatusMessage != null) {
                        Text(
                            text = syncStatusMessage,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
            }

            Spacer(Modifier.height(24.dp))
        }
    }
}

@Composable
private fun SectionCard(
    title: String,
    content: @Composable () -> Unit,
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        Text(
            text = title,
            style = MaterialTheme.typography.titleSmall,
            color = MaterialTheme.colorScheme.primary,
            modifier = Modifier.padding(horizontal = 4.dp, vertical = 6.dp),
        )
        ElevatedCard(
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(20.dp),
            colors = CardDefaults.elevatedCardColors(
                containerColor = MaterialTheme.colorScheme.surfaceContainer,
            ),
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(16.dp),
            ) {
                content()
            }
        }
    }
}

@Composable
private fun SectionDivider() {
    HorizontalDivider(
        modifier = Modifier.padding(vertical = 12.dp),
        color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.5f),
    )
}

@Composable
private fun SwitchRow(
    title: String,
    summary: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = title,
                style = MaterialTheme.typography.bodyLarge,
            )
            Spacer(Modifier.height(2.dp))
            Text(
                text = summary,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Spacer(Modifier.width(12.dp))
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun OverlayChipGroup(
    label: String,
    items: List<DiscoveredOverlay>,
    onSelect: (String?) -> Unit,
) {
    Text(
        text = label,
        style = MaterialTheme.typography.labelLarge,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    Spacer(Modifier.height(8.dp))
    val noneEnabled = items.none { it.enabled }
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        FilterChip(
            selected = noneEnabled,
            onClick = { onSelect(null) },
            label = { Text(stringResource(R.string.overlay_default)) },
        )
        for (item in items) {
            FilterChip(
                selected = item.enabled,
                onClick = { onSelect(item.packageName) },
                label = { Text(item.label) },
            )
        }
    }
}

private fun parseColorSafe(hex: String): Color = try {
    Color(AndroidColor.parseColor(hex))
} catch (_: Throwable) {
    Color(0xFF0F62FE)
}
