package org.dios.bridge;

import android.app.Notification;
import android.app.RemoteInput;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;

import java.text.SimpleDateFormat;
import java.util.ArrayList;
import java.util.Date;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Headless {@link NotificationListenerService} forwarding active Android notifications,
 * dismissals, and inline {@link RemoteInput} replies to {@link DIOSBridgeHub}.
 */
public final class DIOSNotificationService extends NotificationListenerService {
    private static volatile DIOSNotificationService activeInstance;
    private static final Map<Long, StatusBarNotification> BY_ID = new ConcurrentHashMap<>();

    @Override
    public void onListenerConnected() {
        super.onListenerConnected();
        activeInstance = this;
        syncAllNotifications();
    }

    @Override
    public void onListenerDisconnected() {
        if (activeInstance == this) {
            activeInstance = null;
        }
        super.onListenerDisconnected();
    }

    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        if (sbn == null || isSelfForegroundNotice(sbn)) {
            return;
        }
        DIOSBridgeProtocol.NotificationRecord rec = toRecord(sbn);
        BY_ID.put(rec.id, sbn);
        DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
        if (hub != null) {
            hub.onNotificationPosted(rec);
        }
    }

    @Override
    public void onNotificationRemoved(StatusBarNotification sbn) {
        if (sbn != null) {
            BY_ID.remove(computeStableId(sbn.getKey()));
        }
        syncAllNotifications();
    }

    public static void dismissById(long id) {
        DIOSNotificationService svc = activeInstance;
        StatusBarNotification sbn = BY_ID.get(id);
        if (svc != null && sbn != null) {
            try {
                svc.cancelNotification(sbn.getKey());
            } catch (Exception ignored) {
            }
        }
    }

    public static void clearAll() {
        DIOSNotificationService svc = activeInstance;
        if (svc != null) {
            try {
                svc.cancelAllNotifications();
            } catch (Exception ignored) {
            }
        }
    }

    public static void clearSilent() {
        DIOSNotificationService svc = activeInstance;
        if (svc == null) {
            return;
        }
        try {
            StatusBarNotification[] active = svc.getActiveNotifications();
            if (active == null) {
                return;
            }
            for (StatusBarNotification sbn : active) {
                if (sbn != null && "Silent".equals(classifySilo(sbn))) {
                    svc.cancelNotification(sbn.getKey());
                }
            }
        } catch (Exception ignored) {
        }
    }

    private static String classifySilo(StatusBarNotification sbn) {
        Notification n = sbn.getNotification();
        if (n == null) {
            return "Silent";
        }
        if (Notification.CATEGORY_MESSAGE.equals(n.category)
                || Notification.CATEGORY_CALL.equals(n.category)) {
            return "Direct";
        }
        if (sbn.isOngoing() || n.priority >= Notification.PRIORITY_DEFAULT) {
            return "Live";
        }
        return "Silent";
    }

    public static void sendInlineReply(long id, String text) {
        StatusBarNotification sbn = BY_ID.get(id);
        DIOSNotificationService svc = activeInstance;
        if (svc == null || sbn == null || sbn.getNotification() == null
                || sbn.getNotification().actions == null) {
            return;
        }
        for (Notification.Action action : sbn.getNotification().actions) {
            if (action.getRemoteInputs() == null || action.getRemoteInputs().length == 0) {
                continue;
            }
            try {
                Intent fill = new Intent();
                Bundle bundle = new Bundle();
                for (RemoteInput ri : action.getRemoteInputs()) {
                    bundle.putCharSequence(ri.getResultKey(), text);
                }
                RemoteInput.addResultsToIntent(action.getRemoteInputs(), fill, bundle);
                action.actionIntent.send(svc, 0, fill);
                return;
            } catch (Exception ignored) {
            }
        }
    }

    private void syncAllNotifications() {
        try {
            StatusBarNotification[] active = getActiveNotifications();
            BY_ID.clear();
            List<DIOSBridgeProtocol.NotificationRecord> list = new ArrayList<>();
            if (active != null) {
                for (StatusBarNotification sbn : active) {
                    if (sbn == null || isSelfForegroundNotice(sbn)) {
                        continue;
                    }
                    DIOSBridgeProtocol.NotificationRecord rec = toRecord(sbn);
                    BY_ID.put(rec.id, sbn);
                    list.add(rec);
                }
            }
            DIOSBridgeHub hub = DIOSBridgeHub.getIfCreated();
            if (hub != null) {
                hub.replaceNotifications(list);
            }
        } catch (Exception ignored) {
        }
    }

    private boolean isSelfForegroundNotice(StatusBarNotification sbn) {
        return getPackageName().equals(sbn.getPackageName());
    }

    private DIOSBridgeProtocol.NotificationRecord toRecord(StatusBarNotification sbn) {
        DIOSBridgeProtocol.NotificationRecord rec = new DIOSBridgeProtocol.NotificationRecord();
        rec.id = computeStableId(sbn.getKey());
        rec.appName = resolveAppLabel(sbn.getPackageName());
        rec.groupKey = sbn.getGroupKey();
        rec.ongoing = sbn.isOngoing();
        rec.silo = classifySilo(sbn);
        Notification n = sbn.getNotification();
        if (n != null) {
            rec.category = n.category;
            rec.visibility = n.visibility;
            if (n.publicVersion != null && n.publicVersion.extras != null) {
                CharSequence pubTitle = n.publicVersion.extras.getCharSequence(Notification.EXTRA_TITLE);
                CharSequence pubBody = n.publicVersion.extras.getCharSequence(Notification.EXTRA_TEXT);
                rec.publicTitle = pubTitle != null ? pubTitle.toString() : null;
                rec.publicBody = pubBody != null ? pubBody.toString() : null;
            }
        }
        if (n != null && n.extras != null) {
            CharSequence title = n.extras.getCharSequence(Notification.EXTRA_TITLE);
            CharSequence text = n.extras.getCharSequence(Notification.EXTRA_TEXT);
            rec.title = title != null ? title.toString() : rec.appName;
            rec.body = text != null ? text.toString() : "";
            if (n.actions != null) {
                for (Notification.Action act : n.actions) {
                    if (act.title != null) {
                        rec.actions.add(act.title.toString().toUpperCase(Locale.US));
                    }
                }
            }
        }
        rec.timestamp = new SimpleDateFormat("HH:mm", Locale.US)
                .format(new Date(sbn.getPostTime()));
        return rec;
    }

    private String resolveAppLabel(String pkg) {
        try {
            PackageManager pm = getPackageManager();
            return pm.getApplicationLabel(pm.getApplicationInfo(pkg, 0)).toString();
        } catch (Exception e) {
            return pkg == null ? "System" : pkg;
        }
    }

    private static long computeStableId(String key) {
        if (key == null) {
            return 0L;
        }
        long h = 1125899906842597L;
        for (int i = 0; i < key.length(); i++) {
            h = 31L * h + key.charAt(i);
        }
        return h & 0x7FFF_FFFF_FFFF_FFFFL;
    }
}
