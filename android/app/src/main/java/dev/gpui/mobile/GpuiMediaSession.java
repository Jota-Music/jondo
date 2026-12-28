package dev.gpui.mobile;

import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.support.v4.media.MediaMetadataCompat;
import android.support.v4.media.session.MediaSessionCompat;
import android.support.v4.media.session.PlaybackStateCompat;
import android.util.Log;

import androidx.core.app.NotificationCompat;
import androidx.core.content.ContextCompat;

import java.lang.ref.WeakReference;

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

    /** Serialises native callers, session callbacks and the artwork worker. */
    private static final Object LOCK = new Object();
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    /** How long a card may promise sound before the load is declared dead. */
    private static final long LOADING_TIMEOUT_MS = 15000;

    private static String sTitle = "Jondo";
    private static String sArtist = "";
    private static String sAlbum = "";
    private static long sDurationMs = 0;
    private static long sPositionMs = 0;
    private static float sSpeed = 0f;
    private static Bitmap sArtwork;
    /** The cover the card already shows, so the same URL is not fetched twice. */
    private static String sArtworkUrl = "";
    /** A cover on its way, so a repeated update does not start a second fetch. */
    private static String sPendingArtworkUrl = "";
    /** Invalidates a fetch that finished after release or a newer request. */
    private static long sArtworkGeneration;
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
    private static volatile WeakReference<Activity> sActivity;
    private static Context sContext;

    private static boolean sPauseOnDisconnect = true;
    private static boolean sPauseOnFocus = true;
    private static boolean sFocusHeld;
    private static boolean sPausedByFocus;
    private static boolean sResumeOnGain;
    private static AudioManager sAudioManager;
    private static AudioFocusRequest sFocusRequest;
    private static BroadcastReceiver sNoisyReceiver;

    /**
     * Initialize the media session. Call once when playback starts.
     *
     * @param activity The current Activity.
     */
    public static void init(Activity activity) {
        if (activity == null) return;
        Context app = activity.getApplicationContext();
        synchronized (LOCK) {
            sActivity = new WeakReference<>(activity);
            // A recreated activity keeps the card alive: point it at the new host
            // instead of building a second session over the old one.
            if (sSession != null) return;

            sContext = app != null ? app : activity;
            sAudioManager = (AudioManager) sContext.getSystemService(Context.AUDIO_SERVICE);
            try {
                sSession = new MediaSessionCompat(sContext, "GpuiMediaSession");
                sSession.setFlags(
                        MediaSessionCompat.FLAG_HANDLES_MEDIA_BUTTONS |
                        MediaSessionCompat.FLAG_HANDLES_TRANSPORT_CONTROLS
                );

                // The session builds its own Handler, and the Rust side calls this
                // from a native thread without a Looper. Pin the callbacks to the
                // UI thread so MediaSessionCompat never posts to a dead looper.
                sSession.setCallback(new MediaSessionCompat.Callback() {
                    @Override
                    public void onPlay() {
                        try {
                            synchronized (LOCK) {
                                if (sSession == null) return;
                                Log.i(TAG, "MediaSession callback: onPlay");
                                sPausedByFocus = false;
                                sResumeOnGain = false;
                            }
                            sendAction("play");
                        } catch (Throwable error) {
                            Log.e(TAG, "onPlay failed", error);
                        }
                    }

                    @Override
                    public void onPause() {
                        try {
                            synchronized (LOCK) {
                                if (sSession == null) return;
                                Log.i(TAG, "MediaSession callback: onPause");
                                sPausedByFocus = false;
                                sResumeOnGain = false;
                                abandonFocusLocked();
                            }
                            sendAction("pause");
                        } catch (Throwable error) {
                            Log.e(TAG, "onPause failed", error);
                        }
                    }

                    @Override
                    public void onStop() {
                        try {
                            synchronized (LOCK) {
                                if (sSession == null) return;
                                Log.i(TAG, "MediaSession callback: onStop");
                                sPausedByFocus = false;
                                sResumeOnGain = false;
                                abandonFocusLocked();
                            }
                            sendAction("stop");
                        } catch (Throwable error) {
                            Log.e(TAG, "onStop failed", error);
                        }
                    }

                    @Override
                    public void onSkipToNext() {
                        try {
                            synchronized (LOCK) {
                                if (sSession == null) return;
                                Log.i(TAG, "MediaSession callback: onSkipToNext");
                            }
                            sendAction("next");
                        } catch (Throwable error) {
                            Log.e(TAG, "onSkipToNext failed", error);
                        }
                    }

                    @Override
                    public void onSkipToPrevious() {
                        try {
                            synchronized (LOCK) {
                                if (sSession == null) return;
                                Log.i(TAG, "MediaSession callback: onSkipToPrevious");
                            }
                            sendAction("previous");
                        } catch (Throwable error) {
                            Log.e(TAG, "onSkipToPrevious failed", error);
                        }
                    }

                    @Override
                    public void onSeekTo(long pos) {
                        try {
                            synchronized (LOCK) {
                                if (sSession == null) return;
                                Log.i(TAG, "MediaSession callback: onSeekTo " + pos);
                                // The system keeps extrapolating from the old position
                                // until the page answers, and the seek takes a while to
                                // land: move the state here first so the bar stays where
                                // the finger left it.
                                sPositionMs = Math.max(0, pos);
                                pushStateLocked();
                            }
                            sendSeek(pos);
                        } catch (Throwable error) {
                            Log.e(TAG, "onSeekTo failed", error);
                        }
                    }
                }, MAIN);

                sSession.setActive(true);

                sNoisyReceiver = new BroadcastReceiver() {
                    @Override
                    public void onReceive(Context context, Intent intent) {
                        try {
                            if (intent == null) return;
                            if (!AudioManager.ACTION_AUDIO_BECOMING_NOISY.equals(intent.getAction())) {
                                return;
                            }
                            boolean pause = false;
                            synchronized (LOCK) {
                                if (sPauseOnDisconnect && sPlaying) {
                                    sPausedByFocus = false;
                                    sResumeOnGain = false;
                                    pause = true;
                                }
                            }
                            if (pause) sendAction("pause");
                        } catch (Throwable error) {
                            Log.e(TAG, "noisy receiver failed", error);
                        }
                    }
                };
                registerNoisyLocked();

                // Create notification channel (API 26+)
                sNotificationManager = (NotificationManager) sContext.getSystemService(Context.NOTIFICATION_SERVICE);
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && sNotificationManager != null) {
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
                cleanupLocked();
            }
        }
    }

    /**
     * Hears the headset or sink going away. The receiver lives on the application
     * context so a recreated Activity does not register it twice.
     */
    private static void registerNoisyLocked() {
        if (sContext == null || sNoisyReceiver == null) return;
        try {
            ContextCompat.registerReceiver(
                    sContext,
                    sNoisyReceiver,
                    new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY),
                    ContextCompat.RECEIVER_NOT_EXPORTED
            );
        } catch (Throwable error) {
            Log.e(TAG, "Failed to register the noisy receiver", error);
        }
    }

    /**
     * Apply the user's interruption preferences. Disabling focus handling also
     * gives the focus back, so another app can take over without waiting.
     */
    public static void setPreferences(boolean pauseOnDisconnect, boolean pauseOnFocus) {
        try {
            synchronized (LOCK) {
                sPauseOnDisconnect = pauseOnDisconnect;
                sPauseOnFocus = pauseOnFocus;
                if (!sPauseOnFocus) {
                    sPausedByFocus = false;
                    sResumeOnGain = false;
                    abandonFocusLocked();
                } else if (sPlaying) {
                    requestFocusLocked();
                }
            }
        } catch (Throwable error) {
            Log.e(TAG, "setPreferences failed", error);
        }
    }

    private static boolean requestFocusLocked() {
        if (!sPauseOnFocus || sFocusHeld) {
            return true;
        }
        if (sAudioManager == null) {
            return true;
        }

        try {
            AudioAttributes attributes = new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build();
            sFocusRequest = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                    .setAudioAttributes(attributes)
                    .setOnAudioFocusChangeListener(GpuiMediaSession::onFocusChange, MAIN)
                    .build();
            sFocusHeld = sAudioManager.requestAudioFocus(sFocusRequest)
                    == AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
            if (!sFocusHeld) {
                Log.w(TAG, "Audio focus was denied");
                sFocusRequest = null;
            }
        } catch (Throwable error) {
            Log.w(TAG, "Audio focus request failed", error);
            sFocusHeld = false;
            sFocusRequest = null;
        }
        return sFocusHeld;
    }

    private static void abandonFocusLocked() {
        try {
            if (sAudioManager != null && sFocusRequest != null && sFocusHeld) {
                sAudioManager.abandonAudioFocusRequest(sFocusRequest);
            }
        } catch (Throwable error) {
            Log.w(TAG, "Audio focus abandon failed", error);
        }
        sFocusHeld = false;
        sFocusRequest = null;
    }

    private static void onFocusChange(int change) {
        try {
            boolean pause = false;
            boolean resume = false;
            synchronized (LOCK) {
                switch (change) {
                    case AudioManager.AUDIOFOCUS_LOSS:
                        sPausedByFocus = true;
                        sResumeOnGain = false;
                        abandonFocusLocked();
                        if (sPlaying) pause = true;
                        break;

                    case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT:
                        sPausedByFocus = true;
                        sResumeOnGain = sPlaying;
                        if (sPlaying) pause = true;
                        break;

                    case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK:
                        break;

                    case AudioManager.AUDIOFOCUS_GAIN:
                        resume = sResumeOnGain;
                        sPausedByFocus = false;
                        sResumeOnGain = false;
                        break;
                }
            }
            if (pause) sendAction("pause");
            if (resume) sendAction("play");
        } catch (Throwable error) {
            Log.e(TAG, "onFocusChange failed", error);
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
        try {
            synchronized (LOCK) {
                if (sSession == null) return;

                sTitle = title != null ? title : "Unknown";
                sArtist = artist != null ? artist : "Jondo";
                sAlbum = album != null ? album : "";
                sDurationMs = durationMs;
                updateSessionLocked();
            }
        } catch (Throwable error) {
            Log.e(TAG, "setMetadata failed", error);
        }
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
        final String source;
        final long generation;
        boolean start = false;
        try {
            synchronized (LOCK) {
                if (sSession == null) return;

                if (url == null || url.isEmpty()) {
                    sArtworkGeneration++;
                    sArtwork = null;
                    sArtworkUrl = "";
                    sPendingArtworkUrl = "";
                    updateSessionLocked();
                    return;
                }

                if (url.equals(sArtworkUrl)) {
                    // Already on the card: a metadata-only update needs no refetch.
                    updateSessionLocked();
                    return;
                }
                if (url.equals(sPendingArtworkUrl)) return;

                source = url;
                generation = ++sArtworkGeneration;
                sPendingArtworkUrl = source;
                start = true;
            }
        } catch (Throwable error) {
            Log.e(TAG, "setArtwork failed", error);
            return;
        }
        if (!start) return;

        try {
            new Thread(() -> fetchArtwork(source, generation), "jondo-artwork").start();
        } catch (Throwable error) {
            Log.w(TAG, "artwork worker failed to start: " + error);
            synchronized (LOCK) {
                if (generation == sArtworkGeneration && source.equals(sPendingArtworkUrl)) {
                    sPendingArtworkUrl = "";
                }
            }
        }
    }

    private static void fetchArtwork(String source, long generation) {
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
        } catch (Throwable error) {
            Log.w(TAG, "artwork failed: " + error);
            decoded = null;
        }

        if (decoded == null) {
            synchronized (LOCK) {
                if (generation == sArtworkGeneration && source.equals(sPendingArtworkUrl)) {
                    sPendingArtworkUrl = "";
                }
            }
            return;
        }

        final Bitmap cover = decoded;
        MAIN.post(() -> {
            try {
                synchronized (LOCK) {
                    if (generation != sArtworkGeneration
                            || !source.equals(sPendingArtworkUrl)) {
                        return;
                    }
                    sPendingArtworkUrl = "";
                    sArtwork = cover;
                    sArtworkUrl = source;
                    updateSessionLocked();
                }
            } catch (Throwable error) {
                Log.e(TAG, "Failed to apply artwork", error);
            }
        });
    }

    private static void pushMetadataLocked() {
        if (sSession == null) return;

        try {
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
        } catch (Throwable error) {
            Log.e(TAG, "Failed to update metadata", error);
        }
    }

    /**
     * Publishes the state and the card. The position rides on the session
     * state alone: rebuilding the notification for it re-binds the seek bar
     * under the finger, so only content does.
     */
    private static void updateSessionLocked() {
        if (sSession == null) return;

        pushMetadataLocked();
        pushStateLocked();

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
        updateNotificationLocked();
    }

    private static void pushStateLocked() {
        if (sSession == null) return;

        try {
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
        } catch (Throwable error) {
            Log.e(TAG, "Failed to update playback state", error);
        }
    }

    /**
     * The word the card shows while a stream is on its way.
     */
    public static void setLoadingLabel(String label) {
        try {
            synchronized (LOCK) {
                if (label != null && !label.isEmpty()) {
                    sLoadingLabel = label;
                }
            }
        } catch (Throwable error) {
            Log.e(TAG, "setLoadingLabel failed", error);
        }
    }

    /**
     * The loader belongs to a load, not to the card: one that never lands (no
     * network, a stream that will not resolve) must go back to paused instead
     * of promising sound forever.
     */
    private static final Runnable sLoadingTimeout = () -> {
        try {
            synchronized (LOCK) {
                if (!sBuffering || sSession == null) return;
                sBuffering = false;
                updateSessionLocked();
            }
        } catch (Throwable error) {
            Log.e(TAG, "loading timeout failed", error);
        }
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
        boolean pause = false;
        try {
            synchronized (LOCK) {
                if (sSession == null) return;

                sPlaying = isPlaying;
                sPositionMs = Math.max(0, positionMs);
                sSpeed = speed;
                sBuffering = buffering;
                sHasNext = hasNext;

                if (isPlaying) {
                    sPausedByFocus = false;
                    if (!requestFocusLocked()) {
                        sPlaying = false;
                        pause = true;
                    }
                } else if (!sPausedByFocus) {
                    sResumeOnGain = false;
                    abandonFocusLocked();
                }

                // The loader belongs to a load, not to the card: one that never lands
                // must go back to paused instead of promising sound forever.
                MAIN.removeCallbacks(sLoadingTimeout);
                if (sBuffering) {
                    MAIN.postDelayed(sLoadingTimeout, LOADING_TIMEOUT_MS);
                }

                updateSessionLocked();
            }
        } catch (Throwable error) {
            Log.e(TAG, "setPlaybackState failed", error);
        }
        if (pause) sendAction("pause");
    }

    /**
     * Show or update the media notification with playback controls.
     */
    private static void updateNotificationLocked() {
        if (sSession == null || sContext == null || sNotificationManager == null) return;

        try {
            boolean live = sPlaying || sBuffering;
            // A paused card with no foreground service would be an orphan after
            // the process dies: the system keeps it, but nothing can answer it.
            if (!live && !PlaybackService.isActive()) {
                sNotificationManager.cancel(NOTIFICATION_ID);
                return;
            }

            // Android 13+ hides the notification (and with it every transport
            // button) until the user grants POST_NOTIFICATIONS. The request has
            // to be made from the UI thread, and the state setters arrive on
            // the app's own thread.
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
                    && !sNotificationPermissionRequested) {
                WeakReference<Activity> ref = sActivity;
                Activity activity = ref != null ? ref.get() : null;
                if (activity != null && activity.checkSelfPermission(
                        android.Manifest.permission.POST_NOTIFICATIONS)
                        != android.content.pm.PackageManager.PERMISSION_GRANTED) {
                    sNotificationPermissionRequested = true;
                    MAIN.post(() -> {
                        try {
                            WeakReference<Activity> currentRef = sActivity;
                            Activity current = currentRef != null ? currentRef.get() : null;
                            if (current == null || current.isFinishing() || current.isDestroyed()) {
                                return;
                            }
                            if (current.checkSelfPermission(
                                    android.Manifest.permission.POST_NOTIFICATIONS)
                                    != android.content.pm.PackageManager.PERMISSION_GRANTED) {
                                current.requestPermissions(
                                        new String[]{android.Manifest.permission.POST_NOTIFICATIONS},
                                        1004);
                            }
                        } catch (Throwable error) {
                            Log.w(TAG, "Notification permission request failed", error);
                        }
                    });
                }
            }

            // Use MediaStyle for system panel integration
            androidx.media.app.NotificationCompat.MediaStyle mediaStyle =
                    new androidx.media.app.NotificationCompat.MediaStyle()
                            .setMediaSession(sSession.getSessionToken())
                            .setShowActionsInCompactView(sHasNext ? new int[]{0, 1, 2} : new int[]{0, 1});

            NotificationCompat.Builder builder = new NotificationCompat.Builder(sContext, CHANNEL_ID)
                    .setContentTitle(sTitle)
                    .setContentText(sBuffering ? sLoadingLabel : sArtist)
                    .setSmallIcon(android.R.drawable.ic_media_play)
                    .setLargeIcon(sArtwork)
                    .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
                    .setOngoing(sPlaying)
                    .setOnlyAlertOnce(true)
                    .setShowWhen(false)
                    .setStyle(mediaStyle)
                    // Previous
                    .addAction(new NotificationCompat.Action(
                            android.R.drawable.ic_media_previous,
                            "Previous",
                            actionIntentLocked("previous")
                    ))
                    // Play / Pause
                    .addAction(new NotificationCompat.Action(
                            sPlaying ? android.R.drawable.ic_media_pause : android.R.drawable.ic_media_play,
                            sPlaying ? "Pause" : "Play",
                            actionIntentLocked(sPlaying ? "pause" : "play")
                    ));

            if (sHasNext) {
                builder.addAction(new NotificationCompat.Action(
                        android.R.drawable.ic_media_next,
                        "Next",
                        actionIntentLocked("next")
                ));
            }

            // Intent to reopen the app when notification is tapped
            Intent openIntent = sContext.getPackageManager()
                    .getLaunchIntentForPackage(sContext.getPackageName());
            if (openIntent != null) {
                PendingIntent contentIntent = PendingIntent.getActivity(
                        sContext, 0, openIntent,
                        PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
                );
                builder.setContentIntent(contentIntent);
            }

            Notification card = builder.build();
            sNotificationManager.notify(NOTIFICATION_ID, card);
            PlaybackService.update(sContext, card, live);
        } catch (Throwable error) {
            Log.e(TAG, "Failed to update notification", error);
        }
    }

    /**
     * A notification button that reports the action through {@link GpuiMediaAction}.
     */
    private static PendingIntent actionIntentLocked(String action) {
        Intent intent = new Intent(sContext, GpuiMediaAction.class);
        intent.putExtra(GpuiMediaAction.EXTRA, action);
        return PendingIntent.getBroadcast(
                sContext,
                action.hashCode(),
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );
    }

    /**
     * Called by {@link GpuiMediaAction} when a notification button is pressed.
     */
    static void dispatch(String action) {
        if (action == null) return;
        boolean live;
        try {
            synchronized (LOCK) {
                live = sSession != null;
            }
        } catch (Throwable error) {
            Log.e(TAG, "dispatch failed", error);
            return;
        }
        if (live) sendAction(action);
    }

    /**
     * Dismisses a card left behind by a process that no longer has a session.
     */
    static void dismiss(Context context) {
        if (context == null) return;
        Context app = context.getApplicationContext();
        try {
            PlaybackService.stop(app);
        } catch (Throwable error) {
            Log.w(TAG, "Failed to stop playback service", error);
        }
        try {
            NotificationManager manager = app.getSystemService(NotificationManager.class);
            if (manager != null) manager.cancel(NOTIFICATION_ID);
        } catch (Throwable error) {
            Log.w(TAG, "Failed to dismiss media notification", error);
        }
    }

    private static void sendAction(String action) {
        try {
            nativeMediaAction(action);
        } catch (Throwable error) {
            Log.e(TAG, "media action failed: " + action, error);
        }
    }

    private static void sendSeek(long positionMs) {
        try {
            nativeMediaSeek(positionMs);
        } catch (Throwable error) {
            Log.e(TAG, "media seek failed", error);
        }
    }

    private static void cleanupLocked() {
        try {
            if (sNoisyReceiver != null && sContext != null) {
                sContext.unregisterReceiver(sNoisyReceiver);
            }
        } catch (Throwable error) {
            Log.w(TAG, "Failed to unregister the noisy receiver", error);
        }
        sNoisyReceiver = null;
        if (sSession != null) {
            try {
                sSession.setActive(false);
                sSession.release();
            } catch (Throwable error) {
                Log.w(TAG, "Failed to release the media session", error);
            }
            sSession = null;
        }
        sNotificationManager = null;
        sAudioManager = null;
        sContext = null;
        sActivity = null;
        sFocusHeld = false;
        sFocusRequest = null;
    }

    /**
     * Release the media session and dismiss the notification.
     */
    public static void release() {
        Context app;
        try {
            synchronized (LOCK) {
                app = sContext;
                sArtworkGeneration++;
                sPendingArtworkUrl = "";
                sArtworkUrl = "";
                abandonFocusLocked();
                MAIN.removeCallbacks(sLoadingTimeout);
                if (sNotificationManager != null) {
                    try {
                        sNotificationManager.cancel(NOTIFICATION_ID);
                    } catch (Throwable error) {
                        Log.w(TAG, "Failed to cancel the media notification", error);
                    }
                }
                cleanupLocked();
                sTitle = "Jondo";
                sArtist = "";
                sAlbum = "";
                sDurationMs = 0;
                sPlaying = false;
                sBuffering = false;
                sHasNext = true;
                sPositionMs = 0;
                sSpeed = 0f;
                sPausedByFocus = false;
                sResumeOnGain = false;
                sArtwork = null;
                sShownContent = "";
                sShownMetadata = "";
            }
        } catch (Throwable error) {
            Log.e(TAG, "release failed", error);
            return;
        }
        if (app != null) {
            try {
                PlaybackService.stop(app);
            } catch (Throwable error) {
                Log.w(TAG, "Failed to stop playback service", error);
            }
        }
        Log.i(TAG, "MediaSession released");
    }

    /**
     * Get the MediaSessionCompat token for volume routing.
     * Returns null if not initialized.
     */
    public static MediaSessionCompat.Token getSessionToken() {
        try {
            synchronized (LOCK) {
                return sSession != null ? sSession.getSessionToken() : null;
            }
        } catch (Throwable error) {
            Log.e(TAG, "getSessionToken failed", error);
            return null;
        }
    }

    /**
     * Whether a card is on screen. The battery prompt asks only when playback
     * already has one, which is when the system can freeze it.
     */
    public static boolean isLive() {
        try {
            synchronized (LOCK) {
                return sSession != null;
            }
        } catch (Throwable error) {
            Log.e(TAG, "isLive failed", error);
            return false;
        }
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
