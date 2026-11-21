<p align="center">
  <img src="assets/icon.png" width="120" alt="Jondo">
</p>

<h1 align="center">Jondo</h1>

<p align="center">
  A native Rust rebuild of <a href="https://github.com/Jota-Music/jota">Jota</a> —
  <em>your music, your rules</em>.
</p>

> [!WARNING]
> ## Experimental rebuild. Not Jota, not finished.
>
> Jondo is a personal experiment: porting [Jota](https://github.com/Jota-Music/jota)
> from Go and a webview to Rust and GPUI. It inherits Jota's visual language, its
> `jota.backup.json` document and its relay rooms, but it is a different codebase
> with different bugs. Treat it as a workbench, not a product.
>
> - **Expect breakage.** Spotify's private endpoints, YouTube's InnerTube client
>   and browser cookie jars change without notice. A feature that works today can
>   stop working tomorrow, and nothing here promises otherwise.
> - **Keep a backup.** `jota.backup.json` holds your playlists, follows, shelf
>   order and sessions. Copy it somewhere safe before the first run and before
>   every update.
> - **Files are rewritten.** The local state and the backup document change as the
>   code evolves. Writes are atomic and an unreadable state is kept as
>   `state.bad`, but a format change still means an older build cannot read the
>   file.
> - **No support.** No stability guarantees, no SLAs, no migration promises. If you
>   want the app that is meant to work, use
>   [Jota](https://github.com/Jota-Music/jota).
> - **Your accounts, your risk.** Signing in uses your own accounts and cookies.
>   Automating a service can conflict with its terms and can get an account
>   limited. Read the [disclaimer](#disclaimer) before using this.

## What this is

Jondo reimplements Jota natively: stone surfaces, a 672px content column, the
same Lucide icons, the vinyl disc, cover-derived accent colour and the responsive
compact player, rendered by GPUI instead of a webview, with a small streaming
audio engine behind it.

The parts that matter for living alongside Jota are inherited on purpose:

- **The same backup document.** `jota.backup.json` keeps Jota's shape — shared
  `songs`/`albums`/`artists` maps, tombstones, per-record timestamps and its merge
  rules — so both apps can read and write one folder.
- **The same sessions.** Jondo stores the account and credential blob Jota keeps,
  and carries the encrypted YouTube/Spotify sessions through the backup untouched.
- **The same relay rooms.** It speaks the relay protocol used by
  [`Jota-Music/relay`](https://github.com/Jota-Music/relay).

## What works

- **Spotify sign-in** with PKCE and the librespot desktop client id, exchanged at
  the accesspoint for the reusable credentials Jota stores; no developer app,
  client secret or OAuth refresh token.
- **Spotify library** through the private metadata endpoints Jota uses: rootlist,
  playlists, tracks, albums, artists and public playlists.
- **YouTube search and playback** through InnerTube: anonymous first, signed only
  when YouTube asks for it, using the session imported from a supported browser
  (Chromium and Firefox families) or pasted cookies.
- **The YouTube session is never lost to a bad answer.** Same rules as Jota,
  adapted to this app: a rejection only marks the session (`youtube_expired`,
  the cookies stay and only *Sign out* drops them, which travels through the
  backup); the evidence is the `401`/expired answer of a real request — the
  account's library or a signed stream, never a homepage probe and never a
  transport failure — and a load that answers clears the mark; a partial set
  never replaces a full one; the browser the session came from is remembered and
  asked first (at startup and on expiry, Google refreshes it there), then a jar
  that continues the same account, never one for another account; and the session
  the document carries is applied by the pass when it is newer.
- **Local playlists**: create, rename, delete, add tracks from search, drag to
  reorder.
- **Rooms**: join a relay room, share queue and transport, save rooms, configure
  the relay from Settings.
- **Backup sync**: autosave to a folder, direct reads on desktop, SAF on Android,
  manual export/import, encrypted sessions under a shared pass.
- **Settings**: accounts, language (English and Spanish), Discord rich presence,
  relay, backups, logs, About with update check.
- **Player**: seek, volume, shuffle, repeat, queue, dominant-colour accent,
  current-track highlight, resume after a restart.
- **Responsive UI**: full player at wide widths; compact bottom bar and a
  full-player sheet below 768px.
- **Low memory**: AAC streamed with an eight-second buffer and 512KB chunks, so a
  track is never downloaded whole; covers live in a bounded in-memory cache and
  never on disk.

**Spotify playback is deliberately not implemented.** Spotify supplies metadata;
the audio always comes from YouTube.

## What is not here

Everything not listed above, and specifically:

- Spotify audio. Do not expect it, now or later.
- Jota's Wails/TypeScript code and its auto-updater plumbing. Jondo has its own
  updater and its own build pipeline.
- Parity with every Jota screen. The port is broad but unfinished; edges differ.

## Compatibility with Jota

What Jondo shares with Jota, reproduces, or deliberately does differently:

| Area | Status | Notes |
|---|---|---|
| `jota.backup.json` | Shared | Reads and writes version 1 with Jota's sections, merge rules and tombstones. |
| Encrypted sessions | Shared | Carried through the backup untouched; the same passphrase opens them. |
| Relay rooms | Shared | Speaks the [`Jota-Music/relay`](https://github.com/Jota-Music/relay) protocol, so both apps can join one room. |
| Cache layout | Same shape | One file per entity with Jota's envelope and naming, rebuilt by each app. |
| App state (`state.json`) | Separate | Jondo keeps its own file under `~/.config/jondo/`; Jota's state is not read. |
| Spotify sign-in and library | Same | The librespot client id and the private rootlist, playlist, album, artist and user endpoints. |
| Spotify audio | Not supported | Deliberate in both apps: Spotify supplies metadata, YouTube the audio. |
| YouTube search and playback | Same | InnerTube, browser cookie import or pasted cookies. |
| Song radio | Same | Turns a Spotify track into a station of similar songs. |
| Local playlists | Same | Mixed sources, drag to reorder, mosaic cover, broken tracks flagged. |
| Following | Partial | Spotify follows and YouTube channels merge into one shelf; Jota's local friend profiles are not here. |
| Liked Songs | Same | Surfaced on the shelf when Spotify is connected. |
| Queue and preload | Same | Reorder, prune, preload upcoming tracks and resume after a restart. |
| Rooms | Same | Save, join, and sync queue, transport, shuffle and repeat. |
| Share links | Same | Copy a Spotify or YouTube link from a track's menu. |
| Media controls | Same | Media keys and lock-screen controls on desktop and Android. |
| Idle reload | Different | Jota reloads its webview when idle; Jondo trims caches instead. |
| Language and Discord | Same | English and Spanish, plus optional rich presence. |
| Updater and packaging | Same | AppImage, deb, rpm, Arch, Flatpak, a universal `.dmg` and the Windows installer; only the AppImage and the APK replace themselves, the packaged installs open the release page. |

## Assets inherited from Jota

<p align="center">
  <img src="assets/banner.png" alt="The original Jota — the interface and brand this rebuild inherits">
</p>

The icon, the banner and the visual design come from the original Jota (GPL-3.0).
The screenshots below are **the original app**, not this rebuild: they are here to
show the interface Jondo reproduces.

<p align="center">
  <img src="assets/screenshot-home.png" width="640" alt="Home — saved playlists from Spotify and YouTube (original Jota)">
</p>
<p align="center">
  <img src="assets/screenshot-search.png" width="640" alt="Search across Spotify and YouTube (original Jota)">
</p>
<p align="center">
  <img src="assets/screenshot-rooms.png" width="640" alt="Rooms — sync queue and play/pause across devices (original Jota)">
</p>

## Build

```bash
cargo run --release
```

Rust 1.88 or newer (the code uses let chains). Linux needs ALSA, Vulkan and the
usual GPUI development packages:

```bash
# Debian/Ubuntu
sudo apt install libasound2-dev libxkbcommon-dev libwayland-dev libx11-dev \
  libfontconfig-dev libfreetype-dev libvulkan-dev
```

For the edit/run loop:

```bash
cargo dev
```

That is an alias for `cargo watch --no-vcs-ignores -w src -w assets -w Cargo.toml -x run`,
defined in `.cargo/config.toml`, and needs `cargo install cargo-watch` once. The
flags are not optional: this crate lives inside a large git repo, and plain
`cargo watch` spends minutes walking it (every `node_modules` and `.pnpm-store`)
to discover `.gitignore` files before it runs anything.

The release profile pays for fat LTO and a single codegen unit, so it is slow
to build. When the optimized binary is what matters but the build time is not,
the `quick` profile keeps the release optimizations with thin LTO and 16 codegen
units:

```bash
cargo build --profile quick
```

The Android build takes the same two shapes, plus the ABI to build:

```bash
./android/build.sh --release --abi arm64-v8a   # one ABI, signed release APK
./android/build.sh --release --quick           # thin LTO, minutes instead of quarters
```

Every build packages one APK per ABI. A universal package would carry the
libraries of every architecture, so it downloads half of them unused and weighs
twice as much for the phone that installs it:

| Package | Runs on | Size |
|---|---|---|
| `jondo-arm64-v8a.apk` | 64-bit ARM phones and tablets | 13.3 MB |
| `jondo-x86_64.apk` | emulators and x86-64 devices | 14.9 MB |

The in-app update picks the one the device can run.

Tests and lints match CI:

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Platforms

| Platform | Status |
|---|---|
| Linux | Primary target; the release publishes an `.AppImage` and deb, rpm, Arch and Flatpak packages for 64-bit desktop processors. |
| Android | Built from `android/` (a GPUI mobile activity) and published as one APK per processor. |
| macOS | The release publishes an `.app` per processor and one universal `.dmg`. |
| Windows | The release publishes the NSIS installer and the portable executable. |

The release pipeline publishes a package per processor — `jondo-arm64-v8a.apk`,
`jondo-x86_64.apk`, `jondo-x86_64.AppImage`, `jondo-amd64.deb`,
`jondo-x86_64.rpm`, `jondo-x86_64.pkg.tar.zst`, `jondo-x86_64.flatpak`,
`jondo-macos-aarch64.zip`, `jondo-macos-x86_64.zip` — plus
`jondo-macos-universal.dmg`, the Windows installer, the portable Windows
executable and a `SHA256SUMS` next to them; the updater picks the package its
processor runs and verifies the checksum before installing. The disc carries
both processors, so it installs on an Apple Silicon Mac and on an Intel one.

## Data

Environment variables: `DISCORD_CLIENT_ID` overrides the Discord application used
for rich presence (Jota's by default), `JONDO_HOME` pins the state folder (a
portable install), and `JONDO_REPO` (`owner/name`) enables the release check in
About — without it the panel only links to the repository.

State lives in `~/.config/jondo/state.json` with mode `0600`. Next to it,
`cache/` holds everything the sources answer again: one file per entity under the
name it is addressed by, with the same envelope, naming and layout as Jota.

- `cache/spotify/playlists/` caches track lists, so entering a playlist already
  seen is instant; `cache/spotify/library/` holds the playlists of an account, so
  the shelf paints before the network answers. `albums/`, `artists/`,
  `discography/`, `users/`, `follows/`, `friends/`, `contexts/` and `tracks/`
  keep the rest of the catalog the same way.
- `cache/youtube/streams/` keeps one resolved URL per video, for as long as its
  signature lives. `links/` keeps the video a search settled on, one file per
  song, and the session next to them the visitor token and the client that last
  played. `channels/`, `videos/`, `playlists/`, `ids/`, `library/` and `page/`
  cache the pages the same way: `page/` is the shelf snapshot the next launch
  paints from.
- `cache/queue.json` holds the queue, the biggest thing the app keeps.

Every folder that grows has a ceiling, and startup sweeps the entries that
outlived their link and the temporary files a crash left behind. A write lands
through `tmp` + `rename`, so a reader never sees half an entry.

`state.json` keeps local playlists, volume, the Spotify session and the saved
relay and rooms, grouped into sections (`youtube`, `spotify`, `sync`, `relay`,
`rooms`, `filters`, and the `order`/`follows`/`saved` lists with their `at`). The `youtube`
section keeps only the pins the user fixed by hand; a learned pick is cache.
Values equal to their default are not written. Delete it to reset the app; a file
that cannot be read is kept as `state.bad` instead of being overwritten.

## Backup and sync

The library travels in `jota.backup.json`, the document Jota autosaves:
`playlists` (with the shared `songs`/`albums`/`artists` maps), `follows`, `saved`,
`order`, `settings` and `sessions`.

- Desktop reads the folder directly and settles with a `stat` while nothing
  changed.
- Android picks the document with SAF (a folder through the tree picker, a cloud
  file one document at a time). The provider's copy is staged as
  `filesDir/sync/incoming.json`, merged here, and written back from
  `filesDir/sync/outgoing.json` with a truncating stream.
- A provider that serves a cached copy is not written over: the pass marks itself
  stale, reads once more and writes the union. The write baseline only moves once
  the commit confirmed the bytes, so a failed write is retried instead of being
  believed.
- Every pass runs off the UI thread; only the ones you asked for report a status.
- `sessions` (the encrypted YouTube cookies and Spotify credentials) is carried
  through untouched: Jondo does not stage them, so a document written by Jota
  keeps them.
- The source each shelf shows and the order each list keeps travel inside
  `settings` with the time they were chosen, so the newest pick is the one every
  device shows.

## Project layout

`app` is the composition root and owns the routes; a feature is a concept and
knows nothing about pages. The dependency direction is `app → features →
shared`: no feature imports another one, and none of them imports `app`.
`domain` never depends on gpui, tokio or an adapter, and a feature's `app`
module holds the data it owns and the use cases that read it.

```
src/
  app/                  the application: composition, routes and pages
    core/               Core and its cases: boot, navigation, jobs, events,
                        clock pump, models, store and setup
    domain/             routes, link targets, commands, gestures and app types
    pages.rs            the state each route keeps: search, shelf, following...
    catalog/            search, album/artist/user/channel loading and rows
    library/            shelf, follows, playlists, saved lists and rows
    player.rs           play, pause, seek and enqueue against the player
    rooms/              room events, the panel and the snapshot sync
    settings/           sessions, sync, update, presence and preferences
    views/
      root/             the window: App, its frame state and the clock
      pages/            one per route: search, home, album, artist, channel,
                        user, playlist, playlists, following, rooms, settings
      header/ menu/     chrome around the page
      sheet/ layouts/   overlays, the screen and the toast
      player/ track/    the bar, song rows, credits and the YouTube editor
  music/                the product concepts
    catalog/            the Catalog entity
    library/            the Library entity
    player/             the Player entity, audio engine, queue and resolution
    rooms/              the Rooms entity, relay websocket and room messages
    track/              the editor and preview entities
  settings/
    domain/             Spotify sign-in state
    app/                the Settings entity, backup and update mechanics
  shared/               kernel, adapters and the UI kit
    browser/app/        browser cookie jars and secrets
    crypto/app/         session encryption and the login foreground hold
    i18n/
      domain/           Locale value object
      app/              English and Spanish copy and active locale
    kernel/app/         clock, duration formatting, loading state and lock helpers
    logs/app/           logging install and capture
    music/
      domain/           Song, Playlist, Album, Artist, Channel, Follow, media and search
      app/              cover cache, Discord presence, Spotify, YouTube and list tables
      views/            cover artwork, mosaics and localized labels
    platform/app/       desktop and Android bridges, heap trimming
    storage/
      domain/           local store, playlist, session and sync report types
      app/              state file, playlist cache and library cache
    ui/
      views/            generic components and design tokens
```

## Release

- Android: `./android/build.sh --release` builds both ABIs and packages a signed
  APK per ABI. Set `ANDROID_KEYSTORE_FILE`, `ANDROID_KEYSTORE_PASSWORD`,
  `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD`, or add a gitignored
  `android/keystore.properties`. The release build refuses to run without them.
- CI (`.github/workflows/ci.yml`) checks format, clippy, tests and the Android
  build. Pushing a `vX.Y.Z` tag runs `.github/workflows/release.yml` and
  publishes a package per processor, the universal `.dmg`, the Windows
  installer and portable executable, and `SHA256SUMS`. Every artifact has a
  size budget, so a dependency that quietly adds megabytes fails the release
  instead of reaching every machine.
- The Linux packages are described once in `packaging/`: `nfpm.yaml` writes the
  deb, the rpm and the Arch package from the release binary, and
  `flatpak/io.github.jota_music.jondo.yml` wraps the same binary in the
  freedesktop runtime. Both share the `.desktop`, the AppStream metadata and
  the 512px icon with the AppImage.
- Build with `JONDO_REPO=Jota-Music/jondo` so the release check points at this
  repository.
- GitHub secrets for the Android release: `ANDROID_KEYSTORE_BASE64`,
  `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD`.

## Credits

- [Jota](https://github.com/Jota-Music/jota) by
  [salvadorsru](https://github.com/salvadorsru) — the app, its design, its assets,
  its backup format and its relay protocol. Jondo is a rebuild of that work under
  the same licence.
- Icons from [Lucide](https://lucide.dev) (ISC), rendered from the exact SVG
  sources.
- Inter, bundled under the SIL Open Font Licence (`assets/fonts/OFL.txt`).
- Spotify metadata through Spotify's private spclient, using the subset Jota and
  go-librespot rely on.

## Disclaimer

Jondo is an independent, unofficial client and an experiment. It is not
affiliated with, endorsed or sponsored by Spotify AB, Google LLC or any music
label; "Spotify" and "YouTube" are used only to describe interoperability and
remain the property of their owners. It is not the official Jota and does not
speak for it: the original project is the supported one.

It signs into Spotify through the platform's OAuth flow, reads metadata over its
private Connect protocol and plays audio through YouTube's undocumented client
API. It does not bypass Spotify's access controls or play its audio streams, and it
never stores, redistributes or monetizes content: everything is fetched at runtime
from your own session, and streamed audio belongs to its rights holders.

This is a rebuild in progress, built for personal use and shared as-is. It may
stop working, lose data or break your setup at any time; there is no warranty of
any kind, express or implied. By using it you are responsible for complying with
the terms of service and the laws that apply to the platforms you reach through
it. Spotify and Google may restrict, modify or revoke access at any time.

If you want the maintained application, use
[Jota](https://github.com/Jota-Music/jota).

## Licence

GPL-3.0-only. See [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE). As a derivative
work it keeps Jota's licence, and the assets inherited from Jota stay under
GPL-3.0.
