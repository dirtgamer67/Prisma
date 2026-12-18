# Graph Report - Prisma  (2026-12-18)

## Corpus Check
- 104 files · ~45,892 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 1302 nodes · 2428 edges · 69 communities (59 shown, 10 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 75 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ccb9a454`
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
- types.ts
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
- app_info.rs
- vitest
- nowPlaying.svelte.ts
- MediaWidget.svelte
- PreviewPanel.svelte
- SceneVideos.svelte
- coverColor.ts
- createPreviewHover
- window_filter.rs
- compilerOptions
- lib.rs
- magnify.ts
- queue.test.ts
- paths.rs
- lyrics_offset.rs
- YoutubeLyrics
- videoMatch.js
- default.json
- send
- Prisma – YT-Music-Brücke (Firefox)
- accept
- background.js
- ssr
- prisma
- Incoming
- ytLyrics.test.ts
- appbar_data
- primary_monitor
- apply
- Activation
- describe_windows

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 24 edges
2. `AppState` - 20 edges
3. `logged()` - 18 edges
4. `vitest` - 18 edges
5. `createNowPlaying()` - 17 edges
6. `positionAt()` - 14 edges
7. `run()` - 14 edges
8. `MediaInfo` - 12 edges
9. `Settings` - 12 edges
10. `svelte` - 12 edges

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

## Communities (69 total, 10 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.05
Nodes (52): active_track(), start(), time_until_stale(), get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME (+44 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.06
Nodes (30): BarRect, create_glass_window(), DOCK_HEIGHT, DOCK_LABEL, dock_window(), forward_appbar_messages(), GLASS_LABEL, GLASS_TINT (+22 more)

### Community 3 - "icons.rs"
Cohesion: 0.08
Nodes (9): bitmap_to_rgba(), encode_png(), explorer_icon_is_a_png(), extract(), icon_data_url(), ICON_SIZE, icon_to_rgba(), missing_file_is_an_error() (+1 more)

### Community 4 - "wallpaper.rs"
Cohesion: 0.08
Nodes (11): attach_behind_icons(), BROWSER_ARGS, cover_primary_monitor(), create(), find_icons_host(), make_child_style(), raise_within_wallpaper(), set_visible() (+3 more)

### Community 5 - "audio_capture.rs"
Cohesion: 0.09
Nodes (24): feed(), LEVELS_EVENT, Message, Levels, Stop, open(), run(), RUNNING (+16 more)

### Community 6 - "createDockMotion"
Cohesion: 0.24
Nodes (7): createDockMotion(), kick(), loop(), DockMotionOptions, MotionFrame, stepStrength(), setup()

### Community 7 - "package.json"
Cohesion: 0.06
Nodes (36): dependencies, @tauri-apps/plugin-log@^2.10.2, description, devDependencies, svelte@^5.56.3, svelte-check@^4.6.0, @sveltejs/adapter-static@^3.0.10, @sveltejs/kit@^2.65.1 (+28 more)

### Community 8 - "guard.rs"
Cohesion: 0.07
Nodes (13): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, guard_log(), MAX_RESTARTS, restore_taskbar(), run_guard() (+5 more)

### Community 9 - "appbar.rs"
Cohesion: 0.09
Nodes (8): APP, APPBAR_HWND, CALLBACK_MSG, DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT, handle_message(), request_fullscreen_check()

### Community 10 - "taskbar.rs"
Cohesion: 0.10
Nodes (6): EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, REPLACING, RESERVED_PX, RESHOW_COUNT

### Community 11 - "fullscreen.rs"
Cohesion: 0.10
Nodes (13): check_now(), covers(), covers_primary_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), is_fullscreen_app(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.10
Nodes (8): activate(), bring_to_front(), launch(), minimize_all(), open_start_menu(), tap_key(), open_start_menu(), from_raw()

### Community 13 - "bridge.rs"
Cohesion: 0.09
Nodes (15): check_origin(), CLIENTS, is_allowed_origin(), Latest, LATEST, MAX_CLIENTS, MAX_MESSAGE_BYTES, NEXT_ID (+7 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.07
Nodes (34): setDockLayout(), extraOf(), groupDividerShift, groups, hover, iconElements, icons, items (+26 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.11
Nodes (12): set_fullscreen(), css_rect_is_scaled_to_physical_pixels(), describe(), hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.07
Nodes (32): onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active, gameMode, hide() (+24 more)

### Community 17 - "api.ts"
Cohesion: 0.08
Nodes (20): AudioLevels, getDockState(), getIcon(), getLyrics(), getLyricsOffsets(), getMedia(), getQueue(), onDockReset() (+12 more)

### Community 18 - "commands.rs"
Cohesion: 0.13
Nodes (30): close_all(), activate_app(), close_window(), DockState, focus_window(), get_dock_state(), get_icon(), get_lyrics() (+22 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.09
Nodes (9): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, run(), RunningApp, RunningState, SharedRunning, start() (+1 more)

### Community 20 - "settings.rs"
Cohesion: 0.16
Nodes (11): app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp, save(), save_and_load_roundtrip() (+3 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.11
Nodes (20): mediaSeek(), clock, dragFraction, elapsed, extend(), fractionAt(), media, { now, musicMode, lyrics, element = $bindable(), onlayout, onclose } (+12 more)

### Community 22 - "types.ts"
Cohesion: 0.18
Nodes (13): previewIndex, { item, icon, scale, shift, launching, element = $bindable(), onactivate, onmenu, onhover }, Props, Props, buildDockItems(), normalizePath(), BarRect, DockItem (+5 more)

### Community 23 - "lyrics.rs"
Cohesion: 0.15
Nodes (19): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+11 more)

### Community 24 - "queue.rs"
Cohesion: 0.15
Nodes (15): get_queue(), APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS (+7 more)

### Community 25 - "Projektplan: Prisma – eigenes Glas-Dock für Windows"
Cohesion: 0.11
Nodes (16): Aktueller Stand, Befehle, Bekannte Grenzen, Code-Regeln, Ordnerstruktur, Prisma, Technik, Architektur (+8 more)

### Community 26 - "content.js"
Cohesion: 0.13
Nodes (29): APP_CLIENT, connect(), findAll(), findMusicVideo(), joinRuns(), loadLyrics(), lookUpExtras(), lookUpNextVideo() (+21 more)

### Community 27 - "win32.rs"
Cohesion: 0.09
Nodes (9): is_top_level(), process_path(), to_raw(), top_level_windows(), uwp_app_pid(), window_info(), on_event(), Tracker (+1 more)

### Community 28 - "MediaWidget.svelte"
Cohesion: 0.14
Nodes (17): progress, progress, Props, current, { lines, index, media }, next, playing, Props (+9 more)

### Community 29 - "run"
Cohesion: 0.17
Nodes (3): KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin()

### Community 30 - "tauri.conf.json"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 31 - "manifest.json"
Cohesion: 0.12
Nodes (16): background, scripts, browser_specific_settings, gecko, content_scripts, required, description, data_collection_permissions (+8 more)

### Community 32 - "reportError"
Cohesion: 0.11
Nodes (18): @tauri-apps/api@^2, @tauri-apps/api, activateApp(), mediaControl(), openStartMenu(), reportError(), activate(), control() (+10 more)

### Community 33 - "app_info.rs"
Cohesion: 0.23
Nodes (7): display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query(), to_wide()

### Community 34 - "vitest"
Cohesion: 0.15
Nodes (5): Aufbau des Docks, pick(), vitest, Candidate, VideoMatch

### Community 35 - "nowPlaying.svelte.ts"
Cohesion: 0.49
Nodes (7): lineAt(), LyricLine, msUntilNext(), offsetKey(), parseLrc(), shiftLines(), createNowPlaying()

### Community 36 - "MediaWidget.svelte"
Cohesion: 0.17
Nodes (10): { now }, offsetLabel, lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, Props, video, accentCss() (+2 more)

### Community 37 - "PreviewPanel.svelte"
Cohesion: 0.20
Nodes (9): describeWindows(), showThumbnails(), { item, icon, anchorX, element = $bindable(), onlayout, onfocus, onclosewindow, onpointerenter, onpointerleave }, left, place(), placeholders, previews, windowsKey (+1 more)

### Community 38 - "SceneVideos.svelte"
Cohesion: 0.26
Nodes (10): { media, videoId, nextVideoId, onshowing }, plan, preloadFor, EMPTY_PLAN, other(), planSlots(), PRELOAD_LEAD_MS, preloadDelay() (+2 more)

### Community 39 - "coverColor.ts"
Cohesion: 0.29
Nodes (6): accentFromImage(), accentFromPixels(), luminance(), MIN_TEXT_LUMINANCE, readable(), Rgb

### Community 40 - "createPreviewHover"
Cohesion: 0.23
Nodes (4): createPreviewHover(), later(), DEFAULT_PREVIEW_DELAYS, PreviewHoverOptions

### Community 41 - "window_filter.rs"
Cohesion: 0.32
Nodes (11): hidden_cloaked_untitled_and_own_windows_are_skipped(), is_app_window(), normal(), normal_window_counts(), SHELL_CLASSES, taskbar_is_skipped(), tool_windows_and_dialogs_are_skipped_unless_appwindow(), WindowInfo (+3 more)

### Community 42 - "compilerOptions"
Cohesion: 0.17
Nodes (11): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+3 more)

### Community 44 - "magnify.ts"
Cohesion: 0.33
Nodes (8): transformsFor(), DEFAULT_MAGNIFY, IconTransform, magnify(), MagnifyOptions, scaleAt(), centers, withStrength()

### Community 45 - "queue.test.ts"
Cohesion: 0.33
Nodes (7): toItem(), upcoming(), data(), Entry, entry(), Item, runs()

### Community 46 - "paths.rs"
Cohesion: 0.33
Nodes (6): logs_dir(), normalize(), prisma_dir(), same_path(), same_path_ignores_case_and_slashes(), settings_file()

### Community 48 - "YoutubeLyrics"
Cohesion: 0.32
Nodes (6): store_youtube_lyrics(), youtube_lyrics(), pick(), youtube_plain_text_fills_gaps_but_never_beats_timestamps(), youtube_timestamps_win_over_lrclib(), YoutubeLyrics

### Community 49 - "videoMatch.js"
Cohesion: 0.44
Nodes (7): artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo(), titleKeys()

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
Cohesion: 0.70
Nodes (4): accept(), handle_text(), Notify, serve()

### Community 54 - "background.js"
Cohesion: 0.67
Nodes (3): ensureSocket(), sendToDock(), tabs

### Community 62 - "Incoming"
Cohesion: 0.33
Nodes (5): Incoming, Gone, Lyrics, Queue, State

### Community 63 - "ytLyrics.test.ts"
Cohesion: 0.21
Nodes (6): findAll(), lrcTime(), readTimedLyrics(), sourceText(), ReadResult, YtLyrics

### Community 64 - "appbar_data"
Cohesion: 0.43
Nodes (5): appbar_data(), current(), is_registered(), register(), reserve()

### Community 65 - "primary_monitor"
Cohesion: 0.53
Nodes (5): remove(), default_work_area(), primary_monitor(), restore(), set_work_area()

### Community 66 - "apply"
Cohesion: 0.53
Nodes (5): apply(), hide(), is_replacing(), on_window_shown(), tray_window()

### Community 67 - "Activation"
Cohesion: 0.50
Nodes (4): Activation, Focused, Launched, Minimized

## Knowledge Gaps
- **17 isolated node(s):** `Empty`, `Bar`, `Expanded`, `Focused`, `Launched` (+12 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 521 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `MusicVideo.svelte`, `nowPlaying.svelte.ts`, `createDockMotion`, `coverColor.ts`, `package.json`, `createPreviewHover`, `SceneVideos.svelte`, `magnify.ts`, `queue.test.ts`, `MusicScene.svelte`, `types.ts`, `MediaWidget.svelte`, `ytLyrics.test.ts`?**
  _High betweenness centrality (0.023) - this node is a cross-community bridge._
- **What connects `Empty`, `Bar`, `Expanded` to the rest of the system?**
  _17 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.054414414414414414 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `content.js` to `MusicVideo.svelte`, `PreviewPanel.svelte`, `SceneVideos.svelte`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `api.ts`, `MiniPlayer.svelte`, `MediaWidget.svelte`?**
  _High betweenness centrality (0.014) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `AppState` connect `commands.rs` to `window_tracker.rs`, `lib.rs`, `settings.rs`?**
  _High betweenness centrality (0.011) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05555555555555555 - nodes in this community are weakly interconnected._