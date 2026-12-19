package dev.gpui.mobile;

import android.app.Notification;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
import android.util.Log;

/** Keeps the native player runnable while the screen is off. */
public final class PlaybackService extends Service {
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static Notification current;
    private static PlaybackService running;
    private PowerManager.WakeLock cpu;

    private static final Runnable pause = () -> {
        if (running != null) stopNow(running, false);
    };

    static void update(Context context, Notification card, boolean active) {
        Context app = context.getApplicationContext();
        MAIN.post(() -> {
            MAIN.removeCallbacks(pause);
            boolean starting = current == null;
            if (!starting) current = card;
            if (!active) {
                // A track change can briefly publish a paused state.
                if (!starting) MAIN.postDelayed(pause, 5000);
                return;
            }
            if (!starting) return;
            current = card;
            try {
                app.startForegroundService(new Intent(app, PlaybackService.class));
            } catch (RuntimeException error) {
                current = null;
                Log.w("PlaybackService", "Cannot start foreground playback", error);
            }
        });
    }

    static void stop(Context context) {
        Context app = context.getApplicationContext();
        MAIN.post(() -> stopNow(app, true));
    }

    private static void stopNow(Context app, boolean remove) {
        MAIN.removeCallbacks(pause);
        current = null;
        if (running != null) {
            running.stopForeground(remove ? STOP_FOREGROUND_REMOVE : STOP_FOREGROUND_DETACH);
        }
        app.stopService(new Intent(app, PlaybackService.class));
    }

    @Override public int onStartCommand(Intent intent, int flags, int startId) {
        if (current == null) {
            stopSelf(startId);
            return START_NOT_STICKY;
        }
        running = this;
        startForeground(GpuiMediaSession.NOTIFICATION_ID, current);
        if (cpu == null) {
            PowerManager power = getSystemService(PowerManager.class);
            cpu = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "Jondo:Playback");
            cpu.acquire();
        }
        return START_NOT_STICKY;
    }

    @Override public void onTaskRemoved(Intent rootIntent) {
        GpuiMediaSession.release();
        stopSelf();
        super.onTaskRemoved(rootIntent);
    }

    @Override public void onDestroy() {
        if (cpu != null && cpu.isHeld()) cpu.release();
        running = null;
        super.onDestroy();
    }

    @Override public IBinder onBind(Intent intent) {
        return null;
    }
}
