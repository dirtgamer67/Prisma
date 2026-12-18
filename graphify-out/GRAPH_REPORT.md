# Graph Report - Prisma  (2026-12-18)

## Corpus Check
- 103 files · ~45,072 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 1284 nodes · 2407 edges · 64 communities (55 shown, 9 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 73 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `71285b92`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- media.rs
- MusicVideo.svelte
- dock_window.rs
- icons.rs
- wallpaper.rs
- audio_capture.rs
- vitest
- package.json
- guard.rs
- appbar.rs
- taskbar.rs
- fullscreen.rs
- app_actions.rs
- bridge.rs
- Dock.svelte
- thumbnails.rs
- MusicScene.svelte
- api.ts
- commands.rs
- window_tracker.rs
- settings.rs
- MiniPlayer.svelte
- media_merge.rs
- lyrics.rs
- queue.rs
- Projektplan: Prisma – eigenes Glas-Dock für Windows
- content.js
- win32.rs
- MediaWidget.svelte
- run
- tauri.conf.json
- manifest.json
- reportError
- logged
- media_info.rs
- nowPlaying.svelte.ts
- .on_event
- setup
- SceneVideos.svelte
- sceneIntro.ts
- createPreviewHover
- window_filter.rs
- compilerOptions
- lib.rs
- svelte
- Signal
- paths.rs
- lyrics_offset.rs
- YoutubeLyrics
- RegionShape
- default.json
- send
- Prisma – YT-Music-Brücke (Firefox)
- accept
- background.js
- ssr
- prisma
- Incoming
- ytLyrics.js

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 24 edges
2. `AppState` - 20 edges
3. `logged()` - 18 edges
4. `vitest` - 18 edges
5. `createNowPlaying()` - 17 edges
6. `positionAt()` - 14 edges
7. `run()` - 14 edges
8. `run()` - 13 edges
9. `MediaInfo` - 12 edges
10. `Settings` - 12 edges

## Surprising Connections (you probably didn't know these)
- `Bekannte Grenzen` --references--> `report()`  [INFERRED]
  CLAUDE.md → extension/firefox/content.js
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Aufbau des Docks` --references--> `shiftLines()`  [INFERRED]
  CLAUDE.md → src/lib/lyrics.ts
- `Aufbau des Docks` --references--> `pick()`  [INFERRED]
  CLAUDE.md → extension/firefox/playingId.js
- `place()` --calls--> `tick()`  [INFERRED]
  src/lib/components/PreviewPanel.svelte → extension/firefox/content.js

## Import Cycles
- 3-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 4-file cycle: `src-tauri/src/app_info.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/app_info.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/win32.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`

## Communities (64 total, 9 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.13
Nodes (13): active_track(), get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME, LAST, EXTENSION_SOURCE (+5 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (51): logInfo(), applyPlayState(), driftStats, failed, frame, hideCaptions(), hideNow(), isCurrent() (+43 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.09
Nodes (10): BarRect, DOCK_HEIGHT, DOCK_LABEL, GLASS_LABEL, GLASS_TINT, LAST_LAYOUT, LAST_REGION, MAGNIFY_ZONE (+2 more)

### Community 3 - "icons.rs"
Cohesion: 0.06
Nodes (16): display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query(), bitmap_to_rgba(), encode_png() (+8 more)

### Community 4 - "wallpaper.rs"
Cohesion: 0.08
Nodes (11): attach_behind_icons(), BROWSER_ARGS, cover_primary_monitor(), create(), find_icons_host(), make_child_style(), raise_within_wallpaper(), set_visible() (+3 more)

### Community 5 - "audio_capture.rs"
Cohesion: 0.09
Nodes (24): feed(), LEVELS_EVENT, Message, Levels, Stop, open(), run(), RUNNING (+16 more)

### Community 6 - "vitest"
Cohesion: 0.06
Nodes (28): toItem(), upcoming(), artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo() (+20 more)

### Community 7 - "package.json"
Cohesion: 0.06
Nodes (35): dependencies, @tauri-apps/plugin-log@^2.10.2, description, devDependencies, svelte-check@^4.6.0, @sveltejs/adapter-static@^3.0.10, @sveltejs/kit@^2.65.1, @sveltejs/vite-plugin-svelte@^7.1.2 (+27 more)

### Community 8 - "guard.rs"
Cohesion: 0.07
Nodes (13): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, guard_log(), MAX_RESTARTS, restore_taskbar(), run_guard() (+5 more)

### Community 9 - "appbar.rs"
Cohesion: 0.09
Nodes (14): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+6 more)

### Community 10 - "taskbar.rs"
Cohesion: 0.10
Nodes (15): apply(), default_work_area(), EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, hide(), is_replacing(), on_window_shown() (+7 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.10
Nodes (11): check_now(), covers(), covers_primary_monitor(), fullscreen_window_covers_monitor(), is_fullscreen_app(), maximized_window_does_not_cover_monitor(), MONITOR, on_foreground() (+3 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.08
Nodes (12): activate(), Activation, Focused, Launched, Minimized, bring_to_front(), launch(), minimize_all() (+4 more)

### Community 13 - "bridge.rs"
Cohesion: 0.09
Nodes (16): check_origin(), CLIENTS, is_allowed_origin(), Latest, LATEST, MAX_CLIENTS, MAX_MESSAGE_BYTES, NEXT_ID (+8 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.06
Nodes (49): activateApp(), setDockLayout(), activate(), extraOf(), groupDividerShift, groups, hover, iconElements (+41 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.10
Nodes (12): set_fullscreen(), css_rect_is_scaled_to_physical_pixels(), describe(), hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.09
Nodes (24): onAudioLevels(), onGameMode(), setVideoVisible(), accent, active, gameMode, hide(), layers (+16 more)

### Community 17 - "api.ts"
Cohesion: 0.06
Nodes (36): AudioLevels, describeWindows(), getDockState(), getIcon(), getLyrics(), getLyricsOffsets(), getMedia(), getQueue() (+28 more)

### Community 18 - "commands.rs"
Cohesion: 0.18
Nodes (18): close_all(), activate_app(), close_window(), describe_windows(), DockState, get_dock_state(), get_icon(), get_lyrics() (+10 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.08
Nodes (6): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, RunningApp, RunningState, TRACKER_THREAD

### Community 20 - "settings.rs"
Cohesion: 0.14
Nodes (10): app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp, save_and_load_roundtrip(), save_logged() (+2 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.11
Nodes (19): mediaSeek(), clock, dragFraction, elapsed, extend(), fractionAt(), media, { now, musicMode, lyrics, element = $bindable(), onlayout, onclose } (+11 more)

### Community 22 - "media_merge.rs"
Cohesion: 0.26
Nodes (18): at(), broken_numbers_do_not_crash(), cover_of_another_song_is_not_used(), DRIFT_MS, ext(), extension_wins_and_borrows_the_matching_cover(), ExtensionTrack, is_significant() (+10 more)

### Community 23 - "lyrics.rs"
Cohesion: 0.14
Nodes (19): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+11 more)

### Community 24 - "queue.rs"
Cohesion: 0.16
Nodes (15): get_queue(), APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS (+7 more)

### Community 25 - "Projektplan: Prisma – eigenes Glas-Dock für Windows"
Cohesion: 0.10
Nodes (18): Aktueller Stand, Aufbau des Docks, Befehle, Bekannte Grenzen, Code-Regeln, Ordnerstruktur, Prisma, Technik (+10 more)

### Community 26 - "content.js"
Cohesion: 0.22
Nodes (22): APP_CLIENT, connect(), findAll(), findMusicVideo(), joinRuns(), loadLyrics(), lookUpExtras(), lookUpNextVideo() (+14 more)

### Community 27 - "win32.rs"
Cohesion: 0.11
Nodes (3): is_top_level(), top_level_windows(), uwp_app_pid()

### Community 28 - "MediaWidget.svelte"
Cohesion: 0.09
Nodes (25): { now }, offsetLabel, lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, progress, Props, video (+17 more)

### Community 29 - "run"
Cohesion: 0.17
Nodes (5): run(), install_panic_hook(), KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin()

### Community 30 - "tauri.conf.json"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 31 - "manifest.json"
Cohesion: 0.12
Nodes (16): background, scripts, browser_specific_settings, gecko, content_scripts, required, description, data_collection_permissions (+8 more)

### Community 32 - "reportError"
Cohesion: 0.17
Nodes (11): @tauri-apps/api@^2, @tauri-apps/api, mediaControl(), openStartMenu(), reportError(), control(), control(), open() (+3 more)

### Community 33 - "logged"
Cohesion: 0.18
Nodes (15): focus_window(), hide_video_later(), logged(), media_control(), media_seek(), pin_app(), set_dock_layout(), set_lyrics_offset() (+7 more)

### Community 34 - "media_info.rs"
Cohesion: 0.16
Nodes (12): data_url(), data_url_keeps_image_types_and_defaults_to_jpeg(), filetime_becomes_unix_time(), filetime_to_unix_ms(), is_not_ready(), MAX_COVER_BYTES, MediaInfo, read() (+4 more)

### Community 35 - "nowPlaying.svelte.ts"
Cohesion: 0.16
Nodes (12): setLyricsOffset(), accentFromImage(), accentFromPixels(), Rgb, lineAt(), msUntilNext(), offsetKey(), parseLrc() (+4 more)

### Community 36 - ".on_event"
Cohesion: 0.24
Nodes (9): process_path(), to_raw(), window_info(), on_event(), run(), SharedRunning, start(), Tracker (+1 more)

### Community 37 - "setup"
Cohesion: 0.24
Nodes (12): is_fullscreen(), create_glass_window(), dock_window(), forward_appbar_messages(), glass_window(), keep_active_look(), make_tool_window(), place_at_bottom() (+4 more)

### Community 38 - "SceneVideos.svelte"
Cohesion: 0.26
Nodes (10): { media, videoId, nextVideoId, onshowing }, plan, preloadFor, EMPTY_PLAN, other(), planSlots(), PRELOAD_LEAD_MS, preloadDelay() (+2 more)

### Community 39 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 40 - "createPreviewHover"
Cohesion: 0.23
Nodes (4): createPreviewHover(), later(), DEFAULT_PREVIEW_DELAYS, PreviewHoverOptions

### Community 41 - "window_filter.rs"
Cohesion: 0.32
Nodes (11): hidden_cloaked_untitled_and_own_windows_are_skipped(), is_app_window(), normal(), normal_window_counts(), SHELL_CLASSES, taskbar_is_skipped(), tool_windows_and_dialogs_are_skipped_unless_appwindow(), WindowInfo (+3 more)

### Community 42 - "compilerOptions"
Cohesion: 0.17
Nodes (11): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+3 more)

### Community 44 - "svelte"
Cohesion: 0.20
Nodes (8): svelte@^5.56.3, svelte, date, now, time, date, now, time

### Community 45 - "Signal"
Cohesion: 0.29
Nodes (7): Signal, Extension, Properties, Session, State, subscribe(), Watched

### Community 46 - "paths.rs"
Cohesion: 0.36
Nodes (5): logs_dir(), normalize(), prisma_dir(), same_path(), same_path_ignores_case_and_slashes()

### Community 48 - "YoutubeLyrics"
Cohesion: 0.38
Nodes (6): store_youtube_lyrics(), youtube_lyrics(), pick(), youtube_plain_text_fills_gaps_but_never_beats_timestamps(), youtube_timestamps_win_over_lrclib(), YoutubeLyrics

### Community 49 - "RegionShape"
Cohesion: 0.29
Nodes (5): Rect, RegionShape, Bar, Empty, Expanded

### Community 50 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 51 - "send"
Cohesion: 0.33
Nodes (5): send(), send_command(), send_seek(), control(), seek()

### Community 52 - "Prisma – YT-Music-Brücke (Firefox)"
Cohesion: 0.40
Nodes (4): Aufbau, Einbauen (zum Ausprobieren), Prisma – YT-Music-Brücke (Firefox), Prüfen

### Community 53 - "accept"
Cohesion: 0.53
Nodes (5): accept(), handle_text(), Notify, serve(), start()

### Community 54 - "background.js"
Cohesion: 0.67
Nodes (3): ensureSocket(), sendToDock(), tabs

### Community 62 - "Incoming"
Cohesion: 0.33
Nodes (5): Incoming, Gone, Lyrics, Queue, State

### Community 63 - "ytLyrics.js"
Cohesion: 0.70
Nodes (4): findAll(), lrcTime(), readTimedLyrics(), sourceText()

## Knowledge Gaps
- **17 isolated node(s):** `Extension`, `Properties`, `Session`, `State`, `Focused` (+12 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 514 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `MusicVideo.svelte`, `nowPlaying.svelte.ts`, `SceneVideos.svelte`, `package.json`, `createPreviewHover`, `sceneIntro.ts`, `Dock.svelte`, `Projektplan: Prisma – eigenes Glas-Dock für Windows`, `MediaWidget.svelte`?**
  _High betweenness centrality (0.031) - this node is a cross-community bridge._
- **What connects `Extension`, `Properties`, `Session` to the rest of the system?**
  _17 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12666666666666668 - nodes in this community are weakly interconnected._
- **Why does `run()` connect `run` to `media.rs`, `logged`, `wallpaper.rs`, `setup`, `.on_event`, `guard.rs`, `taskbar.rs`, `lib.rs`, `settings.rs`, `queue.rs`?**
  _High betweenness centrality (0.018) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.07393483709273183 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `svelte` to `MusicVideo.svelte`, `SceneVideos.svelte`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `api.ts`, `MiniPlayer.svelte`, `MediaWidget.svelte`?**
  _High betweenness centrality (0.015) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08615384615384615 - nodes in this community are weakly interconnected._