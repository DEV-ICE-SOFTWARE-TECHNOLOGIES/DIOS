package org.dios.bridge;

import android.net.LocalSocket;
import android.net.LocalSocketAddress;
import android.util.Log;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.atomic.AtomicLong;

/**
 * Unified {@code aurad} IPC v2 client ({@code [u32 BE len][UTF-8 JSON]},
 * {@code protocol_version = 2}).
 *
 * <p>Socket resolution order:
 * <ol>
 *   <li>{@code /dev/socket/aurad} (Android {@code init} socket)</li>
 *   <li>{@code /data/adb/aura/aurad.sock} (AURA runtime fallback)</li>
 * </ol>
 * Legacy {@code /dev/socket/diosd} fallback is available strictly when
 * {@code WITH_AURA_ENGINE=false} and neither {@code aurad} socket is reachable.
 */
public final class AuradClient {
    private static final String TAG = "AuradClient";
    static final int AURAD_PROTOCOL_VERSION = 2;
    private static final String[] AURAD_SOCKETS = new String[]{
            "/dev/socket/aurad",
            "/data/adb/aura/aurad.sock",
    };
    private static final String LEGACY_DIOSD_SOCKET = "/dev/socket/diosd";
    private static final int TIMEOUT_MS = 300;
    private static final int MAX_RESP_BYTES = 262_144;
    private static final AtomicLong NEXT_REQ_ID = new AtomicLong(1L);

    private AuradClient() {
    }

    public static String sendV2(String payloadJson) {
        long reqId = NEXT_REQ_ID.getAndIncrement();
        String envelope = buildAuradEnvelopeV2(reqId, payloadJson);
        for (String path : AURAD_SOCKETS) {
            String raw = exchange(path, envelope);
            if (raw != null) {
                return extractAuradOkData(raw);
            }
        }
        return null;
    }

    public static String sendLegacyDiosd(String legacyJson) {
        return exchange(LEGACY_DIOSD_SOCKET, legacyJson);
    }

    public static boolean ping() {
        return sendV2("{\"op\":\"ping\"}") != null;
    }

    public static String probeCapabilities() {
        String data = sendV2("{\"op\":\"dios_hw_probe_capabilities\"}");
        if (data != null) {
            return data;
        }
        return sendLegacyDiosd("{\"cmd\":\"GetHwCapabilities\"}");
    }

    public static String getTelemetry() {
        String data = sendV2("{\"op\":\"get_telemetry\"}");
        if (data != null) {
            return data;
        }
        return sendLegacyDiosd("{\"cmd\":\"GetTelemetry\"}");
    }

    public static boolean setPowerPolicy(
            Boolean bypassCharging,
            Integer chargeLimitPct,
            Boolean slowCharge,
            String thermalProfile) {
        StringBuilder sb = new StringBuilder("{\"op\":\"dios_hw_set_power_policy\"");
        if (bypassCharging != null) {
            sb.append(",\"bypass_charging\":").append(bypassCharging);
        }
        if (chargeLimitPct != null) {
            sb.append(",\"charge_limit_pct\":").append(chargeLimitPct);
        }
        if (slowCharge != null) {
            sb.append(",\"slow_charge\":").append(slowCharge);
        }
        if (thermalProfile != null) {
            sb.append(",\"thermal_profile\":").append(escapeJsonString(thermalProfile));
        }
        sb.append('}');
        return sendV2(sb.toString()) != null;
    }

    public static boolean setDisplayPolicy(
            Integer minHz,
            Integer maxHz,
            Boolean dcDimming,
            String hdrMode,
            String colorProfile,
            Integer kelvin,
            Boolean extraDim) {
        StringBuilder sb = new StringBuilder("{\"op\":\"dios_hw_set_display_policy\"");
        if (minHz != null) {
            sb.append(",\"min_hz\":").append(minHz);
        }
        if (maxHz != null) {
            sb.append(",\"max_hz\":").append(maxHz);
        }
        if (dcDimming != null) {
            sb.append(",\"dc_dimming\":").append(dcDimming);
        }
        if (hdrMode != null) {
            sb.append(",\"hdr_mode\":").append(escapeJsonString(hdrMode));
        }
        if (colorProfile != null) {
            sb.append(",\"color_profile\":").append(escapeJsonString(colorProfile));
        }
        if (kelvin != null) {
            sb.append(",\"kelvin\":").append(kelvin);
        }
        if (extraDim != null) {
            sb.append(",\"extra_dim\":").append(extraDim);
        }
        sb.append('}');
        return sendV2(sb.toString()) != null;
    }

    public static boolean setTouchFeature(String feature, boolean enabled) {
        String payload = "{\"op\":\"dios_hw_set_touch_feature\",\"feature\":"
                + escapeJsonString(feature)
                + ",\"enabled\":" + enabled + "}";
        return sendV2(payload) != null;
    }

    public static boolean setLedPulse(boolean enabled, int strengthPct) {
        String payload = "{\"op\":\"dios_hw_set_led_pulse\",\"enabled\":" + enabled
                + ",\"strength_pct\":" + Math.max(1, Math.min(5, strengthPct)) + "}";
        return sendV2(payload) != null;
    }

    public static boolean setDeviceMode(String mode) {
        String payload = "{\"op\":\"dios_hw_set_device_mode\",\"mode\":"
                + escapeJsonString(mode) + "}";
        return sendV2(payload) != null;
    }

    public static String syncThemeAccentWithResponse(
            String accentHex, String themeId, String locale) {
        String payload = "{\"op\":\"dios_theme_sync_accent\",\"accent_hex\":"
                + escapeJsonString(accentHex)
                + ",\"theme_id\":" + escapeJsonString(themeId)
                + ",\"locale\":" + escapeJsonString(locale) + "}";
        return sendV2(payload);
    }

    public static boolean syncThemeAccent(String accentHex, String themeId, String locale) {
        return syncThemeAccentWithResponse(accentHex, themeId, locale) != null;
    }

    /** Builds a protocol_version=2 envelope JSON string for {@code aurad}. */
    static String buildAuradEnvelopeV2(long requestId, String payloadJson) {
        return "{\"protocol_version\":" + AURAD_PROTOCOL_VERSION
                + ",\"request_id\":" + requestId
                + ",\"payload\":" + payloadJson + "}";
    }

    /**
     * Validates an {@code aurad} response envelope and returns the raw JSON of
     * {@code payload.data} when {@code status == "ok"}, or {@code null} on error.
     */
    static String extractAuradOkData(String envelopeJson) {
        if (envelopeJson == null || envelopeJson.isEmpty()) {
            return null;
        }
        if (!envelopeJson.contains("\"status\":\"ok\"")
                && !envelopeJson.contains("\"status\": \"ok\"")) {
            return null;
        }
        int idx = envelopeJson.indexOf("\"data\":");
        if (idx < 0) {
            return "{}";
        }
        int start = idx + 7;
        while (start < envelopeJson.length() && Character.isWhitespace(envelopeJson.charAt(start))) {
            start++;
        }
        if (start >= envelopeJson.length()) {
            return null;
        }
        char open = envelopeJson.charAt(start);
        if (open != '{' && open != '[') {
            int end = start;
            while (end < envelopeJson.length()
                    && envelopeJson.charAt(end) != ','
                    && envelopeJson.charAt(end) != '}') {
                end++;
            }
            return envelopeJson.substring(start, end).trim();
        }
        char close = open == '{' ? '}' : ']';
        int depth = 0;
        boolean inStr = false;
        boolean escaped = false;
        for (int i = start; i < envelopeJson.length(); i++) {
            char c = envelopeJson.charAt(i);
            if (inStr) {
                if (escaped) {
                    escaped = false;
                } else if (c == '\\') {
                    escaped = true;
                } else if (c == '"') {
                    inStr = false;
                }
                continue;
            }
            if (c == '"') {
                inStr = true;
            } else if (c == open) {
                depth++;
            } else if (c == close) {
                depth--;
                if (depth == 0) {
                    return envelopeJson.substring(start, i + 1);
                }
            }
        }
        return null;
    }

    static String escapeJsonString(String s) {
        StringBuilder sb = new StringBuilder();
        sb.append('"');
        if (s != null) {
            for (int i = 0; i < s.length(); i++) {
                char c = s.charAt(i);
                switch (c) {
                    case '"' -> sb.append("\\\"");
                    case '\\' -> sb.append("\\\\");
                    case '\b' -> sb.append("\\b");
                    case '\f' -> sb.append("\\f");
                    case '\n' -> sb.append("\\n");
                    case '\r' -> sb.append("\\r");
                    case '\t' -> sb.append("\\t");
                    default -> {
                        if (c < 0x20) {
                            sb.append(String.format("\\u%04x", (int) c));
                        } else {
                            sb.append(c);
                        }
                    }
                }
            }
        }
        sb.append('"');
        return sb.toString();
    }

    private static String exchange(String socketPath, String jsonRequest) {
        try (LocalSocket sock = new LocalSocket()) {
            sock.connect(new LocalSocketAddress(socketPath, LocalSocketAddress.Namespace.FILESYSTEM));
            sock.setSoTimeout(TIMEOUT_MS);
            byte[] req = jsonRequest.getBytes(StandardCharsets.UTF_8);
            byte[] hdr = new byte[]{
                    (byte) ((req.length >>> 24) & 0xFF),
                    (byte) ((req.length >>> 16) & 0xFF),
                    (byte) ((req.length >>> 8) & 0xFF),
                    (byte) (req.length & 0xFF)
            };
            OutputStream os = sock.getOutputStream();
            os.write(hdr);
            os.write(req);
            os.flush();

            InputStream is = sock.getInputStream();
            byte[] respHdr = readExact(is, 4);
            if (respHdr == null) {
                return null;
            }
            int len = ((respHdr[0] & 0xFF) << 24)
                    | ((respHdr[1] & 0xFF) << 16)
                    | ((respHdr[2] & 0xFF) << 8)
                    | (respHdr[3] & 0xFF);
            if (len <= 0 || len > MAX_RESP_BYTES) {
                return null;
            }
            byte[] body = readExact(is, len);
            return body != null ? new String(body, StandardCharsets.UTF_8) : null;
        } catch (IOException e) {
            Log.d(TAG, "socket " + socketPath + " unavailable: " + e.getMessage());
            return null;
        }
    }

    private static byte[] readExact(InputStream is, int count) throws IOException {
        byte[] buf = new byte[count];
        int off = 0;
        while (off < count) {
            int n = is.read(buf, off, count - off);
            if (n < 0) {
                return null;
            }
            off += n;
        }
        return buf;
    }
}
