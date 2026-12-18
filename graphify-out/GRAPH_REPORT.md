# Graph Report - Prisma  (2026-12-18)

## Corpus Check
- 129 files · ~55,414 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 1590 nodes · 3027 edges · 80 communities (71 shown, 9 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 83 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4aa20470`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- media.rs
- MusicVideo.svelte
- dock_window.rs
- icons.rs
- wallpaper.rs
- audio_capture.rs
- createDockMotion
- package.json
- guard.rs
- search_index.rs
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
- results.ts
- lyrics.rs
- queue.rs
- search_window.rs
- content.js
- .on_event
- SceneLyrics.svelte
- run
- tauri.conf.json
- manifest.json
- SearchPanel.svelte
- setup
- ytLyrics.test.ts
- nowPlaying.svelte.ts
- ControlCenter.svelte
- audio_volume.rs
- SceneVideos.svelte
- stay_visible.rs
- MediaWidget.svelte
- window_filter.rs
- compilerOptions
- lib.rs
- VolumeSlider.svelte
- createPreviewHover
- paths.rs
- lyrics_offset.rs
- YoutubeLyrics
- network.rs
- default.json
- send
- Prisma – YT-Music-Brücke (Firefox)
- accept
- background.js
- ssr
- prisma
- Incoming
- vitest
- positionAt
- coverColor.ts
- svelte
- Activation
- search_commands.rs
- magnify.ts
- outside_click.rs
- queue.test.ts
- videoMatch.js
- scripts
- win32.rs
- sceneIntro.ts
- app_info.rs
- guard_log
- svelte.config.js
- types.ts

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 34 edges
2. `AppState` - 20 edges
3. `vitest` - 20 edges
4. `logged()` - 18 edges
5. `createNowPlaying()` - 17 edges
6. `svelte` - 15 edges
7. `positionAt()` - 14 edges
8. `run()` - 14 edges
9. `calculate()` - 12 edges
10. `MediaInfo` - 12 edges

## Surprising Connections (you probably didn't know these)
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Bekannte Grenzen` --references--> `report()`  [INFERRED]
  CLAUDE.md → extension/firefox/content.js
- `Aufbau des Docks` --references--> `shiftLines()`  [INFERRED]
  CLAUDE.md → src/lib/lyrics.ts
- `Aufbau des Docks` --references--> `pick()`  [INFERRED]
  CLAUDE.md → extension/firefox/playingId.js
- `place()` --calls--> `tick()`  [INFERRED]
  src/lib/components/PreviewPanel.svelte → extension/firefox/content.js

## Import Cycles
- 1-file cycle: `src-tauri/src/search_commands.rs -> src-tauri/src/search_commands.rs`
- 3-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 4-file cycle: `src-tauri/src/app_info.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/app_info.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/win32.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`

## Communities (80 total, 9 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.06
Nodes (50): DeviceCallback, get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME, data_url(), data_url_keeps_image_types_and_defaults_to_jpeg() (+42 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.08
Nodes (14): BarRect, DOCK_HEIGHT, GLASS_LABEL, GLASS_TINT, LAST_LAYOUT, LAST_REGION, MAGNIFY_ZONE, MAX_PANELS (+6 more)

### Community 3 - "icons.rs"
Cohesion: 0.08
Nodes (9): bitmap_to_rgba(), encode_png(), explorer_icon_is_a_png(), extract(), icon_data_url(), ICON_SIZE, icon_to_rgba(), missing_file_is_an_error() (+1 more)

### Community 4 - "wallpaper.rs"
Cohesion: 0.08
Nodes (12): run(), attach_behind_icons(), BROWSER_ARGS, cover_primary_monitor(), create(), find_icons_host(), make_child_style(), raise_within_wallpaper() (+4 more)

### Community 5 - "audio_capture.rs"
Cohesion: 0.09
Nodes (24): feed(), LEVELS_EVENT, Message, Levels, Stop, open(), run(), RUNNING (+16 more)

### Community 6 - "createDockMotion"
Cohesion: 0.24
Nodes (7): createDockMotion(), kick(), loop(), DockMotionOptions, MotionFrame, stepStrength(), setup()

### Community 7 - "package.json"
Cohesion: 0.10
Nodes (23): dependencies, @tauri-apps/plugin-log@^2.10.2, description, devDependencies, svelte@^5.56.3, svelte-check@^4.6.0, @sveltejs/kit@^2.65.1, @sveltejs/vite-plugin-svelte@^7.1.2 (+15 more)

### Community 8 - "guard.rs"
Cohesion: 0.08
Nodes (8): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, MAX_RESTARTS, spawn_guard(), start(), wait_for_exit()

### Community 9 - "search_index.rs"
Cohesion: 0.12
Nodes (18): all(), apps(), dedupe(), deinstallieren_und_hilfe_werden_ausgeblendet(), doppelte_apps_nach_name_und_dateien_nach_pfad(), entry(), FILE_ATTRIBUTE_HIDDEN, file_name() (+10 more)

### Community 10 - "taskbar.rs"
Cohesion: 0.05
Nodes (28): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+20 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.12
Nodes (13): check_now(), covers(), covers_primary_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), is_fullscreen_app(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.11
Nodes (7): activate(), bring_to_front(), minimize_all(), open_start_menu(), tap_key(), open_start_menu(), from_raw()

### Community 13 - "bridge.rs"
Cohesion: 0.09
Nodes (17): active_track(), check_origin(), CLIENTS, is_allowed_origin(), Latest, LATEST, MAX_CLIENTS, MAX_MESSAGE_BYTES (+9 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (46): activateApp(), setDockLayout(), activate(), control, controlElement, controlOpen, controlRight, extraOf() (+38 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.11
Nodes (12): set_fullscreen(), css_rect_is_scaled_to_physical_pixels(), describe(), hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.08
Nodes (25): onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active, gameMode, hide() (+17 more)

### Community 17 - "api.ts"
Cohesion: 0.06
Nodes (34): @tauri-apps/api@^2, @tauri-apps/api, AudioLevels, getDockState(), getMasterVolume(), getNetworkState(), getQueue(), mediaControl() (+26 more)

### Community 18 - "commands.rs"
Cohesion: 0.13
Nodes (31): close_all(), activate_app(), close_window(), describe_windows(), DockState, focus_window(), get_dock_state(), get_lyrics() (+23 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.10
Nodes (6): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, RunningApp, RunningState, TRACKER_THREAD

### Community 20 - "settings.rs"
Cohesion: 0.15
Nodes (10): app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp, save_and_load_roundtrip(), save_logged() (+2 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.11
Nodes (19): mediaSeek(), clock, dragFraction, elapsed, extend(), fractionAt(), media, { now, musicMode, lyrics, element = $bindable(), onlayout, onclose } (+11 more)

### Community 22 - "results.ts"
Cohesion: 0.14
Nodes (25): calculate(), peek(), power(), primary(), product(), sum(), take(), unary() (+17 more)

### Community 23 - "lyrics.rs"
Cohesion: 0.14
Nodes (19): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+11 more)

### Community 24 - "queue.rs"
Cohesion: 0.15
Nodes (15): get_queue(), APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS (+7 more)

### Community 25 - "search_window.rs"
Cohesion: 0.13
Nodes (10): create(), HEIGHT, hide(), HOTKEY_ID, SEARCH_LABEL, SEARCH_OPENED_EVENT, start_hotkey(), toggle() (+2 more)

### Community 26 - "content.js"
Cohesion: 0.08
Nodes (40): Aktueller Stand, Aufbau des Docks, Befehle, Bekannte Grenzen, Code-Regeln, Ordnerstruktur, Prisma, Technik (+32 more)

### Community 27 - ".on_event"
Cohesion: 0.28
Nodes (7): to_raw(), on_event(), run(), SharedRunning, start(), Tracker, with_tracker()

### Community 28 - "SceneLyrics.svelte"
Cohesion: 0.26
Nodes (8): current, { lines, index, media }, next, playing, words, LyricToken, singDuration(), splitLyric()

### Community 29 - "run"
Cohesion: 0.17
Nodes (3): KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin()

### Community 30 - "tauri.conf.json"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 31 - "manifest.json"
Cohesion: 0.12
Nodes (16): background, scripts, browser_specific_settings, gecko, content_scripts, required, description, data_collection_permissions (+8 more)

### Community 32 - "SearchPanel.svelte"
Cohesion: 0.12
Nodes (18): getIcon(), hideSearch(), onSearchOpened(), openSearchResult(), searchEntries(), searchWeb(), loadIcons(), activate() (+10 more)

### Community 33 - "setup"
Cohesion: 0.26
Nodes (12): create_glass_window(), dock_window(), forward_appbar_messages(), glass_window(), keep_active_look(), make_tool_window(), place_at_bottom(), set_visible() (+4 more)

### Community 34 - "ytLyrics.test.ts"
Cohesion: 0.21
Nodes (6): findAll(), lrcTime(), readTimedLyrics(), sourceText(), ReadResult, YtLyrics

### Community 35 - "nowPlaying.svelte.ts"
Cohesion: 0.24
Nodes (13): getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset(), lineAt(), LyricLine (+5 more)

### Community 36 - "ControlCenter.svelte"
Cohesion: 0.08
Nodes (22): getAppVolumes(), setAppVolume(), apps, appVolume(), { control, right, element = $bindable(), onlayout }, extend(), icons, net (+14 more)

### Community 37 - "audio_volume.rs"
Cohesion: 0.06
Nodes (27): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+19 more)

### Community 38 - "SceneVideos.svelte"
Cohesion: 0.26
Nodes (10): { media, videoId, nextVideoId, onshowing }, plan, preloadFor, EMPTY_PLAN, other(), planSlots(), PRELOAD_LEAD_MS, preloadDelay() (+2 more)

### Community 39 - "stay_visible.rs"
Cohesion: 0.14
Nodes (3): MSG_RESTORE, restore_if_minimized(), SUBCLASS_ID

### Community 40 - "MediaWidget.svelte"
Cohesion: 0.15
Nodes (11): { now }, offsetLabel, lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, Props, video, accentCss() (+3 more)

### Community 41 - "window_filter.rs"
Cohesion: 0.28
Nodes (12): window_info(), hidden_cloaked_untitled_and_own_windows_are_skipped(), is_app_window(), normal(), normal_window_counts(), SHELL_CLASSES, taskbar_is_skipped(), tool_windows_and_dialogs_are_skipped_unless_appwindow() (+4 more)

### Community 42 - "compilerOptions"
Cohesion: 0.17
Nodes (11): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+3 more)

### Community 44 - "VolumeSlider.svelte"
Cohesion: 0.18
Nodes (8): dragging, oninput(), Props, send, shown, { value, label, disabled = false, onchange }, throttle(), Throttled

### Community 45 - "createPreviewHover"
Cohesion: 0.23
Nodes (4): createPreviewHover(), later(), DEFAULT_PREVIEW_DELAYS, PreviewHoverOptions

### Community 46 - "paths.rs"
Cohesion: 0.29
Nodes (7): get_icon(), logs_dir(), normalize(), prisma_dir(), same_path(), same_path_ignores_case_and_slashes(), settings_file()

### Community 48 - "YoutubeLyrics"
Cohesion: 0.38
Nodes (6): store_youtube_lyrics(), youtube_lyrics(), pick(), youtube_plain_text_fills_gaps_but_never_beats_timestamps(), youtube_timestamps_win_over_lrclib(), YoutubeLyrics

### Community 49 - "network.rs"
Cohesion: 0.09
Nodes (20): get_app_volumes(), get_master_volume(), get_network_state(), set_app_volume(), set_master_volume(), set_radio(), watch_outside_clicks(), current() (+12 more)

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

### Community 63 - "vitest"
Cohesion: 0.18
Nodes (4): vitest@^5.1.2, vitest, Candidate, VideoMatch

### Community 64 - "positionAt"
Cohesion: 0.24
Nodes (9): progress, progress, Props, Props, Props, formatTime(), positionAt(), base (+1 more)

### Community 65 - "coverColor.ts"
Cohesion: 0.29
Nodes (6): accentFromImage(), accentFromPixels(), luminance(), MIN_TEXT_LUMINANCE, readable(), Rgb

### Community 66 - "svelte"
Cohesion: 0.22
Nodes (7): svelte, date, now, time, date, now, time

### Community 67 - "Activation"
Cohesion: 0.50
Nodes (4): Activation, Focused, Launched, Minimized

### Community 68 - "search_commands.rs"
Cohesion: 0.36
Nodes (7): hide_search(), kodiert_leerzeichen_umlaute_und_sonderzeichen(), open_search_result(), percent_encode(), search_entries(), search_web(), toggle_search()

### Community 69 - "magnify.ts"
Cohesion: 0.33
Nodes (8): transformsFor(), DEFAULT_MAGNIFY, IconTransform, magnify(), MagnifyOptions, scaleAt(), centers, withStrength()

### Community 70 - "outside_click.rs"
Cohesion: 0.09
Nodes (9): handle_message(), DOCK_LABEL, APP, hits_dock(), on_mouse(), OUTSIDE_CLICK_EVENT, run(), set_watching() (+1 more)

### Community 71 - "queue.test.ts"
Cohesion: 0.33
Nodes (7): toItem(), upcoming(), data(), Entry, entry(), Item, runs()

### Community 72 - "videoMatch.js"
Cohesion: 0.44
Nodes (7): artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo(), titleKeys()

### Community 73 - "scripts"
Cohesion: 0.22
Nodes (9): scripts, build, check, check:watch, dev, prepare, preview, tauri (+1 more)

### Community 74 - "win32.rs"
Cohesion: 0.10
Nodes (4): is_top_level(), process_path(), top_level_windows(), uwp_app_pid()

### Community 75 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 76 - "app_info.rs"
Cohesion: 0.23
Nodes (9): launch(), open_uri(), display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query() (+1 more)

### Community 77 - "guard_log"
Cohesion: 0.53
Nodes (5): guard_log(), restore_taskbar(), run_guard(), run_launcher(), wait_loop()

### Community 78 - "svelte.config.js"
Cohesion: 0.40
Nodes (3): @sveltejs/adapter-static@^3.0.10, @sveltejs/adapter-static, config

### Community 81 - "types.ts"
Cohesion: 0.13
Nodes (18): describeWindows(), showThumbnails(), { item, icon, scale, shift, launching, element = $bindable(), onactivate, onmenu, onhover }, Props, { item, icon, anchorX, element = $bindable(), onlayout, onfocus, onclosewindow, onpointerenter, onpointerleave }, left, place(), placeholders (+10 more)

## Knowledge Gaps
- **17 isolated node(s):** `Extension`, `Properties`, `Session`, `State`, `Bar` (+12 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 598 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `positionAt`, `coverColor.ts`, `MusicVideo.svelte`, `nowPlaying.svelte.ts`, `ytLyrics.test.ts`, `magnify.ts`, `createDockMotion`, `package.json`, `queue.test.ts`, `SceneVideos.svelte`, `sceneIntro.ts`, `VolumeSlider.svelte`, `createPreviewHover`, `Dock.svelte`, `results.ts`, `content.js`, `SceneLyrics.svelte`?**
  _High betweenness centrality (0.025) - this node is a cross-community bridge._
- **What connects `Extension`, `Properties`, `Session` to the rest of the system?**
  _17 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.061381074168797956 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `svelte` to `SearchPanel.svelte`, `MusicVideo.svelte`, `ControlCenter.svelte`, `SceneVideos.svelte`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `types.ts`, `api.ts`, `MiniPlayer.svelte`, `SceneLyrics.svelte`?**
  _High betweenness centrality (0.018) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `tick()` connect `content.js` to `SearchPanel.svelte`, `types.ts`, `svelte`, `ControlCenter.svelte`?**
  _High betweenness centrality (0.009) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08262108262108261 - nodes in this community are weakly interconnected._