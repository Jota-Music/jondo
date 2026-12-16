package dev.gpui.mobile;

import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.os.Build;
import android.support.v4.media.MediaMetadataCompat;
import android.support.v4.media.session.MediaSessionCompat;
import android.support.v4.media.session.PlaybackStateCompat;
import android.util.Log;

import androidx.core.app.NotificationCompat;
import androidx.core.content.ContextCompat;

/**
 * Manages an Android MediaSession for audio/video playback.
 *
 * Provides:
 * - System media notification with playback controls
 * - Lock screen and system panel playback info
 * - Media button handling (headphone buttons, car controls)
 * - Volume key integration
 *
 * All methods are static and called from Rust via JNI.
 */
public class GpuiMediaSession {

    private static final String TAG = "GpuiMediaSession";
    private static final String CHANNEL_ID = "gpui_media_playback";
    static final int NOTIFICATION_ID = 1001;

    private static String sTitle = "Jondo";
    private static String sArtist = "";
    private static String sAlbum = "";
    private static long sDurationMs = 0;
    private static long sPositionMs = 0;
    private static float sSpeed = 0f;
    private static Bitmap sArtwork;
    /** The cover the card already shows, so the same URL is not fetched twice. */
    private static volatile String sArtworkUrl = "";
    /** A cover on its way, so a repeated update does not start a second fetch. */
    private static volatile String sPendingArtworkUrl = "";
    private static boolean sPlaying;
    /** A stream is on its way: the card says so instead of showing "paused". */
    private static boolean sBuffering;
    /** Whether there is anywhere to skip to. A button that answers with silence
     *  reads as a broken card, so it is only offered when it exists. */
    private static boolean sHasNext = true;
    /** The word for "on its way", in the app's language. */
    private static String sLoadingLabel = "Loading";
    private static boolean sNotificationPermissionRequested;
    /** The last card content, so a position update never rebuilds it. */
    private static String sShownContent = "";
    /** The last metadata, keyed on the bitmap itself so a new cover republishes. */
    private static String sShownMetadata = "";

    private static MediaSessionCompat sSession;
    private static NotificationManager sNotificationManager;
    private static Activity sActivity;

    private static boolean sPauseOnDisconnect = true;
    private static boolean sPauseOnFocus = true;
    private static boolean sFocusHeld;
    private static boolean sPausedByFocus;
    private static boolean sResumeOnGain;
    private static AudioManager sAudioManager;
    private static AudioFocusRequest sFocusRequest;
    private static BroadcastReceiver sNoisyReceiver;
    private static android.os.Handler sCallbackHandler;

    /**
     * Initialize the media session. Call once when playback starts.
     *
     * @param activity The current Activity.
     */
    public static void init(Activity activity) {
        // A recreated activity keeps the card alive: point it at the new host
        // instead of building a second session over the old one.
        if (sSession != null) {
            if (sActivity != activity) {
                sActivity = activity;
                sAudioManager = (AudioManager) activity.getSystemService(Context.AUDIO_SERVICE);
                registerNoisy(activity);
            }
            return;
        }

        sActivity = activity;
        sAudioManager = (AudioManager) activity.getSystemService(Context.AUDIO_SERVICE);
        try {
        sSession = new MediaSessionCompat(activity, "GpuiMediaSession");
        sSession.setFlags(
                MediaSessionCompat.FLAG_HANDLES_MEDIA_BUTTONS |
                MediaSessionCompat.FLAG_HANDLES_TRANSPORT_CONTROLS
        );

        // The session builds its own Handler, and the Rust side calls this from
        // a native thread without a Looper. Pin the callbacks to the UI thread.
        sCallbackHandler = new android.os.Handler(android.os.Looper.getMainLooper());
        sSession.setCallback(new MediaSessionCompat.Callback() {
            @Override
            public void onPlay() {
                Log.i(TAG, "MediaSession callback: onPlay");
                sPausedByFocus = false;
                sResumeOnGain = false;
                nativeMediaAction("play");
            }

            @Override
            public void onPause() {
                Log.i(TAG, "MediaSession callback: onPause");
                sPausedByFocus = false;
                sResumeOnGain = false;
                abandonFocus();
                nativeMediaAction("pause");
            }

            @Override
            public void onStop() {
                Log.i(TAG, "MediaSession callback: onStop");
                sPausedByFocus = false;
                sResumeOnGain = false;
                abandonFocus();
                nativeMediaAction("stop");
            }

            @Override
            public void onSkipToNext() {
                Log.i(TAG, "MediaSession callback: onSkipToNext");
                nativeMediaAction("next");
            }

            @Override
            public void onSkipToPrevious() {
                Log.i(TAG, "MediaSession callback: onSkipToPrevious");
                nativeMediaAction("previous");
            }

            @Override
            public void onSeekTo(long pos) {
                Log.i(TAG, "MediaSession callback: onSeekTo " + pos);
                // The system keeps extrapolating from the old position until
                // the page answers, and the seek takes a while to land: move
                // the state here first so the bar stays where the finger left
                // it.
                sPositionMs = Math.max(0, pos);
                pushState();
                nativeMediaSeek(pos);
            }
        }, sCallbackHandler);

        sSession.setActive(true);

        sNoisyReceiver = new BroadcastReceiver() {
            @Override
            public void onReceive(Context context, Intent intent) {
                if (sPauseOnDisconnect
                        && sPlaying
                        && AudioManager.ACTION_AUDIO_BECOMING_NOISY.equals(intent.getAction())) {
                    sPausedByFocus = false;
                    sResumeOnGain = false;
                    nativeMediaAction("pause");
                }
            }
        };
        registerNoisy(activity);

        // Create notification channel (API 26+)
        sNotificationManager = (NotificationManager) activity.getSystemService(Context.NOTIFICATION_SERVICE);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationChannel channel = new NotificationChannel(
                    CHANNEL_ID,
                    "Media Playback",
                    NotificationManager.IMPORTANCE_LOW
            );
            channel.setDescription("Controls for audio and video playback");
            channel.setShowBadge(false);
            sNotificationManager.createNotificationChannel(channel);
        }

        Log.i(TAG, "MediaSession initialized");
        } catch (Throwable error) {
            Log.e(TAG, "MediaSession init failed", error);
        }
    }

    /**
     * Hears the headset or sink going away. Registration is per activity, so
     * a recreated host asks for it again.
     */
    private static void registerNoisy(Activity activity) {
        activity.runOnUiThread(() -> {
            if (sNoisyReceiver == null) return;
            try {
                ContextCompat.registerReceiver(
                        activity,
                        sNoisyReceiver,
                        new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY),
                        ContextCompat.RECEIVER_NOT_EXPORTED
                );
            } catch (Throwable error) {
                Log.e(TAG, "Failed to register the noisy receiver", error);
            }
        });
    }

    /**
     * Apply the user's interruption preferences. Disabling focus handling also
     * gives the focus back, so another app can take over without waiting.
     */
    public static void setPreferences(boolean pauseOnDisconnect, boolean pauseOnFocus) {
        sPauseOnDisconnect = pauseOnDisconnect;
        sPauseOnFocus = pauseOnFocus;
        if (!sPauseOnFocus) {
            sPausedByFocus = false;
            sResumeOnGain = false;
            abandonFocus();
        } else if (sPlaying) {
            requestFocus();
        }
    }

    private static boolean requestFocus() {
        if (!sPauseOnFocus || sFocusHeld) {
            return true;
        }
        if (sAudioManager == null || sCallbackHandler == null) {
            return true;
        }

        AudioAttributes attributes = new AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_MEDIA)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                .build();
        sFocusRequest = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(attributes)
                .setOnAudioFocusChangeListener(GpuiMediaSession::onFocusChange, sCallbackHandler)
                .build();
        sFocusHeld = sAudioManager.requestAudioFocus(sFocusRequest)
                == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
        if (!sFocusHeld) {
            Log.w(TAG, "Audio focus was denied");
        }
        return sFocusHeld;
    }

    private static void abandonFocus() {
        if (sAudioManager != null && sFocusRequest != null && sFocusHeld) {
            sAudioManager.abandonAudioFocusRequest(sFocusRequest);
        }
        sFocusHeld = false;
        sFocusRequest = null;
    }

    private static void onFocusChange(int change) {
        switch (change) {
            case AudioManager.AUDIOFOCUS_LOSS:
                sPausedByFocus = true;
                sResumeOnGain = false;
                abandonFocus();
                if (sPlaying) {
                    nativeMediaAction("pause");
                }
                break;

            case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT:
                sPausedByFocus = true;
                sResumeOnGain = sPlaying;
                if (sPlaying) {
                    nativeMediaAction("pause");
                }
                break;

            case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK:
                break;

            case AudioManager.AUDIOFOCUS_GAIN: {
                boolean resume = sResumeOnGain;
                sPausedByFocus = false;
                sResumeOnGain = false;
                if (resume) {
                    nativeMediaAction("play");
                }
                break;
            }
        }
    }

    /**
     * Update the media metadata (title, artist, duration).
     *
     * @param title     Track/video title.
     * @param artist    Artist name (or app name).
     * @param album     Album title (may be empty).
     * @param durationMs Duration in milliseconds.
     */
    public static void setMetadata(String title, String artist, String album, long durationMs) {
        if (sSession == null) return;

        sTitle = title != null ? title : "Unknown";
        sArtist = artist != null ? artist : "Jondo";
        sAlbum = album != null ? album : "";
        sDurationMs = durationMs;
        updateSession();
    }

    /**
     * Attach the cover the source named, by URL. It is fetched and decoded off
     * the UI thread so a slow image never stalls playback, and nothing is
     * written to the user's disk. A newer request wins over one still in
     * flight, so skipping tracks cannot show an older cover, and the same URL
     * is never fetched twice. An empty URL clears the card: a track without a
     * cover must not keep the last one.
     */
    public static void setArtwork(String url) {
        if (sSession == null) return;

        if (url == null || url.isEmpty()) {
            sArtwork = null;
            sArtworkUrl = "";
            sPendingArtworkUrl = "";
            updateSession();
            return;
        }

        if (url.equals(sArtworkUrl)) {
            // Already on the card: a metadata-only update needs no refetch.
            updateSession();
            return;
        }
        if (url.equals(sPendingArtworkUrl)) return;

        final String source = url;
        sPendingArtworkUrl = source;
        new Thread(() -> {
            Bitmap decoded;
            try {
                java.net.URLConnection connection = new java.net.URL(source).openConnection();
                // a cover that never answers must not hold a thread for the
                // rest of the session
                connection.setConnectTimeout(8000);
                connection.setReadTimeout(8000);
                try (java.io.InputStream in = connection.getInputStream()) {
                    decoded = BitmapFactory.decodeStream(in);
                }
            } catch (Exception error) {
                Log.w(TAG, "artwork failed: " + error);
                decoded = null;
            }
            if (decoded == null) {
                if (source.equals(sPendingArtworkUrl)) sPendingArtworkUrl = "";
                return;
            }
            final Bitmap cover = decoded;
            if (sActivity == null) {
                if (source.equals(sPendingArtworkUrl)) sPendingArtworkUrl = "";
                return;
            }
            sActivity.runOnUiThread(() -> {
                if (!source.equals(sPendingArtworkUrl)) return;
                sPendingArtworkUrl = "";
                sArtwork = cover;
                sArtworkUrl = source;
                updateSession();
            });
        }, "jondo-artwork").start();
    }

    private static void pushMetadata() {
        if (sSession == null) return;

        String key = sTitle
                + "\n"
                + sArtist
                + "\n"
                + sAlbum
                + "\n"
                + sDurationMs
                + "\n"
                + System.identityHashCode(sArtwork);
        if (key.equals(sShownMetadata)) return;
        sShownMetadata = key;

        MediaMetadataCompat.Builder builder = new MediaMetadataCompat.Builder()
                .putString(MediaMetadataCompat.METADATA_KEY_TITLE, sTitle)
                .putString(MediaMetadataCompat.METADATA_KEY_ARTIST, sArtist)
                .putString(MediaMetadataCompat.METADATA_KEY_ALBUM, sAlbum)
                .putLong(MediaMetadataCompat.METADATA_KEY_DURATION, sDurationMs);
        if (sArtwork != null) {
            builder.putBitmap(MediaMetadataCompat.METADATA_KEY_ALBUM_ART, sArtwork);
            builder.putBitmap(MediaMetadataCompat.METADATA_KEY_ART, sArtwork);
        }
        sSession.setMetadata(builder.build());
        Log.i(TAG, "Metadata updated: " + sTitle + " by " + sArtist + " (" + sDurationMs + "ms) art=" + (sArtwork != null));
    }

    /**
     * Publishes the state and the card. The position rides on the session
     * state alone: rebuilding the notification for it re-binds the seek bar
     * under the finger, so only content does.
     */
    private static void updateSession() {
        if (sSession == null) return;

        pushMetadata();
        pushState();

        String content = sPlaying
                + "\n"
                + sBuffering
                + "\n"
                + sHasNext
                + "\n"
                + sTitle
                + "\n"
                + sArtist
                + "\n"
                + sAlbum
                + "\n"
                + System.identityHashCode(sArtwork)
                + "\n"
                + sDurationMs;
        if (content.equals(sShownContent)) return;
        sShownContent = content;
        updateNotification();
    }

    private static void pushState() {
        if (sSession == null) return;

        long actions = PlaybackStateCompat.ACTION_PLAY
                | PlaybackStateCompat.ACTION_PAUSE
                | PlaybackStateCompat.ACTION_PLAY_PAUSE
                | PlaybackStateCompat.ACTION_STOP
                | PlaybackStateCompat.ACTION_SEEK_TO
                | PlaybackStateCompat.ACTION_SKIP_TO_PREVIOUS
                | (sHasNext ? PlaybackStateCompat.ACTION_SKIP_TO_NEXT : 0);

        int state = sBuffering
                ? PlaybackStateCompat.STATE_BUFFERING
                : sPlaying ? PlaybackStateCompat.STATE_PLAYING : PlaybackStateCompat.STATE_PAUSED;

        PlaybackStateCompat playbackState = new PlaybackStateCompat.Builder()
                .setActions(actions)
                .setState(state, sPositionMs, sSpeed)
                .build();

        sSession.setPlaybackState(playbackState);
    }

    /**
     * The word the card shows while a stream is on its way.
     */
    public static void setLoadingLabel(String label) {
        if (label != null && !label.isEmpty()) {
            sLoadingLabel = label;
        }
    }

    /** How long a card may promise sound before the load is declared dead. */
    private static final long LOADING_TIMEOUT_MS = 15000;

    /**
     * The loader belongs to a load, not to the card: one that never lands (no
     * network, a stream that will not resolve) must go back to paused instead
     * of promising sound forever.
     */
    private static final Runnable sLoadingTimeout = () -> {
        if (!sBuffering || sSession == null) return;
        sBuffering = false;
        updateSession();
    };

    /**
     * Update the playback state.
     *
     * @param isPlaying  Whether playback is active.
     * @param positionMs Current playback position in milliseconds.
     * @param speed      Playback speed (1.0 = normal).
     * @param buffering  A stream is being fetched: the card shows "loading".
     * @param hasNext    Whether there is anywhere to skip to.
     */
    public static void setPlaybackState(
            boolean isPlaying, long positionMs, float speed, boolean buffering, boolean hasNext) {
        if (sSession == null) return;

        sPlaying = isPlaying;
        sPositionMs = Math.max(0, positionMs);
        sSpeed = speed;
        sBuffering = buffering;
        sHasNext = hasNext;

        if (isPlaying) {
            sPausedByFocus = false;
            if (!requestFocus()) {
                sPlaying = false;
                nativeMediaAction("pause");
                return;
            }
        } else if (!sPausedByFocus) {
            sResumeOnGain = false;
            abandonFocus();
        }

        // The loader belongs to a load, not to the card: one that never lands
        // must go back to paused instead of promising sound forever.
        if (sCallbackHandler != null) {
            sCallbackHandler.removeCallbacks(sLoadingTimeout);
            if (buffering) {
                sCallbackHandler.postDelayed(sLoadingTimeout, LOADING_TIMEOUT_MS);
            }
        }

        updateSession();
    }

    /**
     * Show or update the media notification with playback controls.
     */
    private static void updateNotification() {
        if (sActivity == null || sSession == null || sNotificationManager == null) return;

        try {
            // Android 13+ hides the notification (and with it every transport
            // button) until the user grants POST_NOTIFICATIONS. The request has
            // to be made from the UI thread, and the state setters arrive on
            // the app's own thread.
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
                    && !sNotificationPermissionRequested
                    && sActivity.checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS)
                            != android.content.pm.PackageManager.PERMISSION_GRANTED) {
                sNotificationPermissionRequested = true;
                sActivity.runOnUiThread(() -> sActivity.requestPermissions(
                        new String[]{android.Manifest.permission.POST_NOTIFICATIONS}, 1004));
            }

            // Intent to reopen the app when notification is tapped
            Intent openIntent = sActivity.getPackageManager()
                    .getLaunchIntentForPackage(sActivity.getPackageName());
            PendingIntent contentIntent = PendingIntent.getActivity(
                    sActivity, 0, openIntent,
                    PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
            );

            MediaMetadataCompat metadata = sSession.getController().getMetadata();
            String title = metadata != null
                    ? metadata.getString(MediaMetadataCompat.METADATA_KEY_TITLE)
                    : "Jondo";
            String artist = metadata != null
                    ? metadata.getString(MediaMetadataCompat.METADATA_KEY_ARTIST)
                    : "";

            // Use MediaStyle for system panel integration
            androidx.media.app.NotificationCompat.MediaStyle mediaStyle =
                    new androidx.media.app.NotificationCompat.MediaStyle()
                            .setMediaSession(sSession.getSessionToken())
                            .setShowActionsInCompactView(sHasNext ? new int[]{0, 1, 2} : new int[]{0, 1});

            NotificationCompat.Builder builder = new NotificationCompat.Builder(sActivity, CHANNEL_ID)
                    .setContentTitle(title)
                    .setContentText(sBuffering ? sLoadingLabel : artist)
                    .setSmallIcon(android.R.drawable.ic_media_play)
                    .setLargeIcon(sArtwork)
                    .setContentIntent(contentIntent)
                    .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
                    .setOngoing(sPlaying)
                    .setOnlyAlertOnce(true)
                    .setShowWhen(false)
                    .setStyle(mediaStyle)
                    // Previous
                    .addAction(new NotificationCompat.Action(
                            android.R.drawable.ic_media_previous,
                            "Previous",
                            actionIntent("previous")
                    ))
                    // Play / Pause
                    .addAction(new NotificationCompat.Action(
                            sPlaying ? android.R.drawable.ic_media_pause : android.R.drawable.ic_media_play,
                            sPlaying ? "Pause" : "Play",
                            actionIntent(sPlaying ? "pause" : "play")
                    ));

            if (sHasNext) {
                builder.addAction(new NotificationCompat.Action(
                        android.R.drawable.ic_media_next,
                        "Next",
                        actionIntent("next")
                ));
            }

            android.app.Notification card = builder.build();
            sNotificationManager.notify(NOTIFICATION_ID, card);
            PlaybackService.update(sActivity, card, sPlaying || sBuffering);
        } catch (Exception e) {
            Log.e(TAG, "Failed to update notification", e);
        }
    }

    /**
     * A notification button that reports the action through {@link GpuiMediaAction}.
     */
    private static PendingIntent actionIntent(String action) {
        Intent intent = new Intent(sActivity, GpuiMediaAction.class);
        intent.putExtra(GpuiMediaAction.EXTRA, action);
        return PendingIntent.getBroadcast(
                sActivity,
                action.hashCode(),
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );
    }

    /**
     * Called by {@link GpuiMediaAction} when a notification button is pressed.
     */
    static void dispatch(String action) {
        if (sSession == null) return;
        nativeMediaAction(action);
    }

    /**
     * Release the media session and dismiss the notification.
     */
    public static void release() {
        if (sActivity != null) PlaybackService.stop(sActivity);
        abandonFocus();
        if (sCallbackHandler != null) {
            sCallbackHandler.removeCallbacks(sLoadingTimeout);
        }
        if (sNoisyReceiver != null && sActivity != null) {
            try {
                sActivity.unregisterReceiver(sNoisyReceiver);
            } catch (Exception error) {
                Log.w(TAG, "Failed to unregister the noisy receiver", error);
            }
        }
        sNoisyReceiver = null;
        if (sSession != null) {
            sSession.setActive(false);
            sSession.release();
            sSession = null;
        }
        if (sNotificationManager != null) {
            sNotificationManager.cancel(NOTIFICATION_ID);
            sNotificationManager = null;
        }
        sArtworkUrl = "";
        sPendingArtworkUrl = "";
        sPlaying = false;
        sBuffering = false;
        sHasNext = true;
        sPositionMs = 0;
        sSpeed = 0f;
        sPausedByFocus = false;
        sResumeOnGain = false;
        sAlbum = "";
        sArtwork = null;
        sShownContent = "";
        sShownMetadata = "";
        sAudioManager = null;
        sCallbackHandler = null;
        sActivity = null;
        Log.i(TAG, "MediaSession released");
    }

    /**
     * Get the MediaSessionCompat token for volume routing.
     * Returns null if not initialized.
     */
    public static MediaSessionCompat.Token getSessionToken() {
        return sSession != null ? sSession.getSessionToken() : null;
    }

    /**
     * Whether a card is on screen. The battery prompt asks only when playback
     * already has one, which is when the system can freeze it.
     */
    public static boolean isLive() {
        return sSession != null;
    }

    /**
     * JNI callback: notify Rust of a media action from system controls.
     * Actions: "play", "pause", "stop", "next", "previous"
     */
    private static native void nativeMediaAction(String action);

    /**
     * JNI callback: notify Rust of a seek request from system controls.
     */
    private static native void nativeMediaSeek(long positionMs);
}
