//
// SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
// SPDX-License-Identifier: Apache-2.0
//

package org.dios.experience

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.os.IBinder
import android.util.Log
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withContext
import org.dios.bridge.IDIOSHardwareService

data class TouchFeatureSnapshot(
    val feature: String,
    val enabled: Boolean,
    val rawRegister: Int,
)

data class HardwareBridgeState(
    val connected: Boolean = false,
    val auradOnline: Boolean = false,
    val capabilitiesJson: String? = null,
    val xiaomiTouchAvailable: Boolean = false,
    val touchFeatures: Map<String, TouchFeatureSnapshot> = emptyMap(),
)

/**
 * Safe Binder client for {@code org.dios.bridge/.DIOSHardwareService}.
 */
class HardwareBridgeClient(private val context: Context) {
    private val _state = MutableStateFlow(HardwareBridgeState())
    val state: StateFlow<HardwareBridgeState> = _state.asStateFlow()

    @Volatile
    private var service: IDIOSHardwareService? = null
    private var bound = false

    private val connection = object : ServiceConnection {
        override fun onServiceConnected(name: ComponentName?, binder: IBinder?) {
            service = IDIOSHardwareService.Stub.asInterface(binder)
            Log.i(TAG, "Bound to DIOSHardwareService")
        }

        override fun onServiceDisconnected(name: ComponentName?) {
            service = null
            _state.value = HardwareBridgeState(connected = false)
        }
    }

    fun bind() {
        if (bound) return
        val intent = Intent(ACTION_BIND).setPackage(SERVICE_PACKAGE)
        bound = try {
            context.bindService(intent, connection, Context.BIND_AUTO_CREATE)
        } catch (t: Throwable) {
            Log.w(TAG, "bindService failed: ${t.message}")
            false
        }
    }

    fun unbind() {
        if (!bound) return
        try {
            context.unbindService(connection)
        } catch (_: Throwable) {
        }
        service = null
        bound = false
    }

    suspend fun refresh(): HardwareBridgeState = withContext(Dispatchers.IO) {
        val svc = service ?: return@withContext HardwareBridgeState(connected = false).also {
            _state.value = it
        }
        val next = try {
            val auradOnline = svc.isAuradAvailable
            val caps = if (auradOnline) svc.probeCapabilities() else null
            val touchAvail = svc.isXiaomiTouchAvailable
            val features = if (touchAvail) {
                TOUCH_FEATURES.associateWith { feature ->
                    TouchFeatureSnapshot(
                        feature = feature,
                        enabled = svc.getTouchFeatureEnabled(feature),
                        rawRegister = svc.getTouchFeatureRaw(feature),
                    )
                }
            } else {
                emptyMap()
            }
            HardwareBridgeState(
                connected = true,
                auradOnline = auradOnline,
                capabilitiesJson = caps,
                xiaomiTouchAvailable = touchAvail,
                touchFeatures = features,
            )
        } catch (t: Throwable) {
            Log.w(TAG, "refresh failed: ${t.message}")
            HardwareBridgeState(connected = false)
        }
        _state.value = next
        next
    }

    suspend fun setTouchFeature(feature: String, enabled: Boolean): Boolean =
        withContext(Dispatchers.IO) {
            val svc = service ?: return@withContext false
            val ok = try {
                svc.setTouchFeature(feature, enabled)
            } catch (t: Throwable) {
                Log.w(TAG, "setTouchFeature($feature, $enabled) failed: ${t.message}")
                false
            }
            if (ok) {
                refresh()
            }
            ok
        }

    suspend fun syncThemeAccent(accentHex: String, themeId: String, locale: String): String? =
        withContext(Dispatchers.IO) {
            val svc = service ?: return@withContext null
            try {
                svc.syncThemeAccent(accentHex, themeId, locale)
            } catch (t: Throwable) {
                Log.w(TAG, "syncThemeAccent failed: ${t.message}")
                null
            }
        }

    companion object {
        private const val TAG = "HardwareBridgeClient"
        private const val SERVICE_PACKAGE = "org.dios.bridge"
        private const val ACTION_BIND = "org.dios.hardware.ACTION_BIND"
        val TOUCH_FEATURES = listOf("dt2w", "st2w", "sofod", "htsr")
    }
}
