package com.jondo.jondo;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import android.os.Build;
import android.os.PowerManager;
import android.provider.Settings;
import android.util.Log;

/**
 * The activity Jondo launches with.
 *
 * <p>Extending {@link dev.gpui.mobile.GpuiActivity} keeps the splash hold, the
 * native library loading and the IME bridge; overriding {@code onActivityResult}
 * is what lets a SAF picker answer Rust, because {@code NativeActivity} drops
 * that callback.
 */
public class MainActivity extends dev.gpui.mobile.GpuiActivity {
    private static final String TAG = "Jondo";

    @Override
    protected void onResume() {
        super.onResume();
        if (dev.gpui.mobile.GpuiMediaSession.isLive()) requestBatteryExemption();
    }

    /**
     * MIUI and HyperOS kill or freeze the app once it stops playing, media card
     * or not: the card stays, its controls answer nothing, and the only way
     * back is opening the app. That is exactly when this asks -- the user is
     * here because playback died -- and once, for the device-idle whitelist
     * their battery manager honours. Nothing here can override that manager;
     * this is the switch it listens to.
     */
    public void requestBatteryExemption() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.M) return;
        SharedPreferences prefs = getSharedPreferences("jondo", MODE_PRIVATE);
        if (prefs.getBoolean("battery-exemption-asked", false)) return;
        PowerManager pm = (PowerManager) getSystemService(Context.POWER_SERVICE);
        if (pm == null || pm.isIgnoringBatteryOptimizations(getPackageName())) return;
        try {
            startActivity(new Intent(
                    Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,
                    Uri.parse("package:" + getPackageName())));
            prefs.edit().putBoolean("battery-exemption-asked", true).apply();
        } catch (Exception error) {
            Log.w(TAG, "battery exemption prompt failed", error);
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        SyncDocuments.picked(this, requestCode, resultCode, data);
    }

    /**
     * Leaves the app from its first page the way the system back gesture does.
     *
     * <p>GPUI consumes every key event, so the back press never reaches
     * {@code onBackPressed}; Rust calls this instead of finishing the task, so
     * playback keeps running and the task stays in recents.
     */
    public static String background(Activity activity) {
        if (activity == null) return "no activity";
        activity.runOnUiThread(() -> activity.moveTaskToBack(true));
        return "";
    }

    public static String preferences(Activity activity, String pauseOnDisconnect, String pauseOnFocus) {
        dev.gpui.mobile.GpuiMediaSession.setPreferences(
                "1".equals(pauseOnDisconnect),
                "1".equals(pauseOnFocus)
        );
        return "";
    }
}
