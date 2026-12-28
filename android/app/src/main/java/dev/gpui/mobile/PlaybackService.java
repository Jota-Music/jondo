package dev.gpui.mobile;

import android.app.Notification;
import android.app.NotificationManager;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
import android.util.Log;

/** Keeps the native player runnable while the screen is off. */
public final class PlaybackService extends Service {
    private static final String TAG = "PlaybackService";
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static Notification current;
    private static volatile PlaybackService running;
    private static volatile boolean starting;
    private PowerManager.WakeLock cpu;

    /** Whether a service is running or about to own the media card. */
    static boolean isActive() {
        return running != null || starting;
    }

    static void update(Context context, Notification card, boolean active) {
        Context app = context.getApplicationContext();
        MAIN.post(() -> {
            if (active) {
                current = card;
                PlaybackService service = running;
                if (service != null) {
                    acquireWakeLock(app, service);
                    return;
                }
                if (starting) return;
                starting = true;
                try {
                    app.startForegroundService(new Intent(app, PlaybackService.class));
                } catch (RuntimeException error) {
                    starting = false;
                    current = null;
                    Log.w(TAG, "Cannot start foreground playback", error);
                }
            } else if (current != null) {
                // Keep the paused card inside the foreground service: a detached
                // or plain notification survives the process and its buttons stop
                // answering once the native player is gone.
                current = card;
                releaseWakeLock(running);
            }
        });
    }

    static void stop(Context context) {
        Context app = context.getApplicationContext();
        if (Looper.myLooper() == Looper.getMainLooper()) {
            stopNow(app);
        } else {
            MAIN.post(() -> stopNow(app));
        }
    }

    private static void stopNow(Context app) {
        starting = false;
        current = null;
        PlaybackService service = running;
        if (service != null) {
            try {
                service.stopForeground(STOP_FOREGROUND_REMOVE);
            } catch (Throwable error) {
                Log.w(TAG, "Failed to remove the foreground notification", error);
            }
        }
        try {
            app.stopService(new Intent(app, PlaybackService.class));
        } catch (RuntimeException error) {
            Log.w(TAG, "Failed to stop playback service", error);
        }
    }

    private static void acquireWakeLock(Context app, PlaybackService service) {
        if (service == null) return;
        try {
            if (service.cpu == null) {
                PowerManager power = app.getSystemService(PowerManager.class);
                if (power == null) return;
                service.cpu = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "Jondo:Playback");
            }
            if (!service.cpu.isHeld()) service.cpu.acquire();
        } catch (RuntimeException error) {
            Log.w(TAG, "Cannot acquire playback wake lock", error);
        }
    }

    private static void releaseWakeLock(PlaybackService service) {
        if (service == null) return;
        try {
            if (service.cpu != null && service.cpu.isHeld()) service.cpu.release();
        } catch (RuntimeException error) {
            Log.w(TAG, "Cannot release playback wake lock", error);
        }
    }

    @Override public int onStartCommand(Intent intent, int flags, int startId) {
        starting = false;
        Notification card = current;
        if (card == null) {
            stopSelf(startId);
            return START_NOT_STICKY;
        }
        running = this;
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                startForeground(
                        GpuiMediaSession.NOTIFICATION_ID,
                        card,
                        ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
            } else {
                startForeground(GpuiMediaSession.NOTIFICATION_ID, card);
            }
        } catch (Throwable error) {
            Log.e(TAG, "Cannot enter foreground", error);
            releaseWakeLock(this);
            running = null;
            current = null;
            stopSelf(startId);
            return START_NOT_STICKY;
        }
        acquireWakeLock(getApplicationContext(), this);
        return START_NOT_STICKY;
    }

    @Override public void onTaskRemoved(Intent rootIntent) {
        GpuiMediaSession.release();
        stopSelf();
        super.onTaskRemoved(rootIntent);
    }

    @Override public void onDestroy() {
        releaseWakeLock(this);
        try {
            stopForeground(STOP_FOREGROUND_REMOVE);
        } catch (Throwable error) {
            Log.w(TAG, "Failed to remove the foreground notification", error);
        }
        NotificationManager manager = getSystemService(NotificationManager.class);
        if (manager != null) manager.cancel(GpuiMediaSession.NOTIFICATION_ID);
        if (running == this) running = null;
        starting = false;
        current = null;
        cpu = null;
        super.onDestroy();
    }

    @Override public IBinder onBind(Intent intent) {
        return null;
    }
}
