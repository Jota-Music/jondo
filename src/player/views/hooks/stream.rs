use futures_util::StreamExt;

use crate::catalog::domain::{Song, Source};
use crate::catalog::views::adapters::youtube::candidates;
use crate::player::views::adapters::resolve::resolve;
use crate::settings::views::storage::links;
use crate::shell::{Event, views::App};

/// How many tracks in line are resolved in the background, like Jota's
/// PRELOAD_AHEAD: an already-resolved URL keeps playing while YouTube is slow,
/// blocked or rate limited.
const AHEAD: usize = 4;

/// How many of those resolve at once. Each one holds a player answer in memory
/// while it is parsed, so a handful in flight is a few megabytes of JSON.
const PARALLEL: usize = 2;

impl App {
    pub fn identify(&mut self, song: &Song) {
        if song.source != Source::Spotify || song.video().is_some_and(|id| !id.is_empty()) {
            return;
        }

        if links::read(&song.id).is_some() || !self.probes.insert(song.id.clone()) {
            return;
        }

        let youtube = self.youtube.clone();
        let id = song.id.clone();
        let song = song.clone();
        self.jobs.spawn(async move {
            let video = candidates(&youtube, &song)
                .await
                .ok()
                .and_then(|videos| videos.first().map(|video| video.id.clone()));
            Event::YouTubeLink { id, video }
        });
    }

    /// The tracks in line, as the queue would play them.
    fn ahead(&self, cx: &gpui::App, count: usize) -> Vec<Song> {
        let player = self.player.read(cx);
        player
            .queue
            .ahead(player.repeat, count)
            .into_iter()
            .cloned()
            .collect()
    }

    /// Warms the streams of the tracks in line, so skipping does not wait for
    /// the player call. A song whose video is not linked yet is left to
    /// `identify`: its link arrives as an event and warms the stream then. Best
    /// effort, a failed prefetch costs nothing.
    pub(crate) fn prefetch(&self, cx: &gpui::App) {
        if self.rooms.read(cx).live() {
            return;
        }

        let mut videos: Vec<String> = Vec::new();
        for song in self.ahead(cx, AHEAD) {
            let video = song
                .video()
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .or_else(|| links::read(&song.id));
            if let Some(video) = video
                && !videos.contains(&video)
                && self.youtube.cached(&video).is_none()
            {
                videos.push(video);
            }
        }

        if videos.is_empty() {
            return;
        }

        let youtube = self.youtube.clone();
        self.jobs.run(async move {
            // Only the URLs are warmed, never the audio: a prefetched stream is
            // two short strings in `Youtube::streams`. The bound is on the
            // player answers in flight while they are parsed.
            futures_util::stream::iter(videos)
                .map(|video| {
                    let youtube = youtube.clone();
                    async move {
                        if let Err(error) = youtube.stream(&video).await {
                            log::debug!("prefetch {video}: {error}");
                        }
                    }
                })
                .buffer_unordered(PARALLEL)
                .for_each(|()| async {})
                .await;
        });
    }

    pub fn play_current(&mut self, cx: &mut gpui::App) {
        if self.rooms.read(cx).live() {
            self.start_round(cx);
        } else {
            self.play_current_at(0.0, cx);
        }
    }

    pub fn play_current_at(&mut self, start: f64, cx: &mut gpui::App) {
        self.load_current(start, true, false, cx);
    }

    pub fn load_current_at(&mut self, start: f64, play: bool, cx: &mut gpui::App) {
        self.load_current(start, play, false, cx);
    }

    /// A stream died mid-track. The same song is resolved again with fresh URLs
    /// and untried candidates once; skipping is only for a load that fails on
    /// its own, which surfaces the error instead of quietly moving on.
    pub(crate) fn recover(&mut self, error: String, cx: &mut gpui::App) {
        // The URL that just died is the cached one, and it would die the same
        // way on the next play: drop it before asking for a fresh one.
        let video = self
            .player
            .read(cx)
            .current()
            .and_then(|song| song.video().map(str::to_owned));
        if let Some(video) = video {
            self.youtube.forget(&video);
        }

        if !self.player.update(cx, |player, _| player.retry()) {
            self.player
                .update(cx, |player, _| player.fail(error.clone()));
            self.fail(error);
            return;
        }

        // A room replays the round on the shared clock: retrying the stream
        // alone would put this member's position out of step with the rest.
        if self.rooms.read(cx).live() {
            self.play_current(cx);
            return;
        }

        let (play, start) = {
            let player = self.player.read(cx);
            (player.playing, player.progress)
        };
        self.load_current(start, play, true, cx);
    }

    fn load_current(&mut self, start: f64, play: bool, fresh: bool, cx: &mut gpui::App) {
        let Some(song) = self.player.read(cx).current().cloned() else {
            return;
        };

        self.player.update(cx, |player, _| {
            player.stop();
            if !fresh {
                player.retried = false;
            }
            player.loading = true;
            player.error = None;
            player.progress = start.max(0.0);
            player.duration = song.duration as f64;
        });
        self.play_token += 1;
        let token = self.play_token;

        let youtube = self.youtube.clone();
        let known = links::read(&song.id);
        self.jobs.spawn(async move {
            let (resolved, result) = resolve(youtube, song, known, fresh).await;
            Event::YouTubeStream {
                token,
                song: resolved,
                start,
                play,
                result,
            }
        });

        for song in self.ahead(cx, AHEAD) {
            self.identify(&song);
        }
        self.prefetch(cx);
    }
}
