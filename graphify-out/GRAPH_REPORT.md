# Graph Report - Prisma  (2026-12-18)

## Corpus Check
- 100 files · ~43,383 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 1263 nodes · 2358 edges · 62 communities (53 shown, 9 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 73 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `72a54ce8`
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
- PreviewPanel.svelte
- nowPlaying.svelte.ts
- .on_event
- SceneLyrics.svelte
- createDockMotion
- sceneIntro.ts
- createPreviewHover
- window_filter.rs
- compilerOptions
- lib.rs
- svelte
- motion
- magnify.ts
- lyrics_offset.rs
- YoutubeLyrics
- dockItems.ts
- default.json
- send
- Prisma – YT-Music-Brücke (Firefox)
- accept
- background.js
- ssr
- prisma

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 24 edges
2. `AppState` - 20 edges
3. `logged()` - 18 edges
4. `vitest` - 17 edges
5. `createNowPlaying()` - 17 edges
6. `run()` - 14 edges
7. `run()` - 13 edges
8. `positionAt()` - 13 edges
9. `setup()` - 12 edges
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
- 4-file cycle: `src-tauri/src/app_info.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/app_info.rs`
- 4-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/win32.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`

## Communities (62 total, 9 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.06
Nodes (34): active_track(), start(), time_until_stale(), get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME (+26 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.08
Nodes (47): logInfo(), applyPlayState(), collectStats(), drifts, failed, frame, isCurrent(), loadVideo() (+39 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.07
Nodes (27): is_fullscreen(), BarRect, create_glass_window(), DOCK_HEIGHT, DOCK_LABEL, dock_window(), forward_appbar_messages(), GLASS_LABEL (+19 more)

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
Cohesion: 0.07
Nodes (23): toItem(), upcoming(), artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo() (+15 more)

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
Nodes (15): check_origin(), CLIENTS, is_allowed_origin(), Latest, LATEST, MAX_CLIENTS, MAX_MESSAGE_BYTES, NEXT_ID (+7 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.07
Nodes (28): getDockState(), getIcon(), onDockReset(), onRunningAppsChanged(), extraOf(), groupDividerShift, groups, iconElements (+20 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.10
Nodes (12): set_fullscreen(), css_rect_is_scaled_to_physical_pixels(), describe(), hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.08
Nodes (25): @tauri-apps/api@^2, @tauri-apps/api, onAudioLevels(), onGameMode(), setVideoVisible(), accent, active, gameMode (+17 more)

### Community 17 - "api.ts"
Cohesion: 0.10
Nodes (18): AudioLevels, getLyrics(), getLyricsOffsets(), getMedia(), getQueue(), onLyricsOffsets(), onMediaChanged(), onQueueChanged() (+10 more)

### Community 18 - "commands.rs"
Cohesion: 0.16
Nodes (21): close_all(), activate_app(), close_window(), describe_windows(), DockState, get_dock_state(), get_icon(), get_lyrics() (+13 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.08
Nodes (6): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, RunningApp, RunningState, TRACKER_THREAD

### Community 20 - "settings.rs"
Cohesion: 0.13
Nodes (12): same_path(), same_path_ignores_case_and_slashes(), app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp (+4 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.10
Nodes (21): mediaSeek(), { now }, offsetLabel, clock, dragFraction, elapsed, extend(), fractionAt() (+13 more)

### Community 22 - "media_merge.rs"
Cohesion: 0.17
Nodes (23): Incoming, Gone, Lyrics, Queue, State, at(), broken_numbers_do_not_crash(), cover_of_another_song_is_not_used() (+15 more)

### Community 23 - "lyrics.rs"
Cohesion: 0.16
Nodes (19): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+11 more)

### Community 24 - "queue.rs"
Cohesion: 0.14
Nodes (15): get_queue(), APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS (+7 more)

### Community 25 - "Projektplan: Prisma – eigenes Glas-Dock für Windows"
Cohesion: 0.10
Nodes (18): Aktueller Stand, Aufbau des Docks, Befehle, Bekannte Grenzen, Code-Regeln, Ordnerstruktur, Prisma, Technik (+10 more)

### Community 26 - "content.js"
Cohesion: 0.22
Nodes (21): APP_CLIENT, connect(), findAll(), findMusicVideo(), joinRuns(), loadLyrics(), lookUpExtras(), MEDIA_EVENTS (+13 more)

### Community 27 - "win32.rs"
Cohesion: 0.11
Nodes (3): is_top_level(), top_level_windows(), uwp_app_pid()

### Community 28 - "MediaWidget.svelte"
Cohesion: 0.14
Nodes (16): lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, progress, Props, video, progress, Props (+8 more)

### Community 29 - "run"
Cohesion: 0.14
Nodes (8): run(), install_panic_hook(), KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin(), logs_dir(), prisma_dir(), settings_file()

### Community 30 - "tauri.conf.json"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 31 - "manifest.json"
Cohesion: 0.12
Nodes (16): background, scripts, browser_specific_settings, gecko, content_scripts, required, description, data_collection_permissions (+8 more)

### Community 32 - "reportError"
Cohesion: 0.15
Nodes (13): mediaControl(), openStartMenu(), pinApp(), quitApp(), reportError(), unpinApp(), openMenu(), control() (+5 more)

### Community 33 - "logged"
Cohesion: 0.20
Nodes (12): focus_window(), hide_video_later(), logged(), media_control(), media_seek(), set_dock_layout(), set_lyrics_offset(), set_lyrics_visible() (+4 more)

### Community 34 - "PreviewPanel.svelte"
Cohesion: 0.15
Nodes (13): describeWindows(), showThumbnails(), { item, icon, scale, shift, launching, element = $bindable(), onactivate, onmenu, onhover }, Props, { item, icon, anchorX, element = $bindable(), onlayout, onfocus, onclosewindow, onpointerenter, onpointerleave }, left, place(), placeholders (+5 more)

### Community 35 - "nowPlaying.svelte.ts"
Cohesion: 0.30
Nodes (9): accentFromImage(), accentFromPixels(), Rgb, lineAt(), msUntilNext(), offsetKey(), parseLrc(), shiftLines() (+1 more)

### Community 36 - ".on_event"
Cohesion: 0.24
Nodes (9): process_path(), to_raw(), window_info(), on_event(), run(), SharedRunning, start(), Tracker (+1 more)

### Community 37 - "SceneLyrics.svelte"
Cohesion: 0.22
Nodes (10): current, { lines, index, media }, next, playing, Props, words, LyricLine, LyricToken (+2 more)

### Community 38 - "createDockMotion"
Cohesion: 0.24
Nodes (7): createDockMotion(), kick(), loop(), DockMotionOptions, MotionFrame, stepStrength(), setup()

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

### Community 45 - "motion"
Cohesion: 0.24
Nodes (10): setDockLayout(), hover, motion, onPointerEnter(), onPointerLeave(), panelRects(), resetHover(), sendLayout() (+2 more)

### Community 46 - "magnify.ts"
Cohesion: 0.33
Nodes (8): transformsFor(), DEFAULT_MAGNIFY, IconTransform, magnify(), MagnifyOptions, scaleAt(), centers, withStrength()

### Community 48 - "YoutubeLyrics"
Cohesion: 0.32
Nodes (6): store_youtube_lyrics(), youtube_lyrics(), pick(), youtube_plain_text_fills_gaps_but_never_beats_timestamps(), youtube_timestamps_win_over_lrclib(), YoutubeLyrics

### Community 49 - "dockItems.ts"
Cohesion: 0.38
Nodes (5): activateApp(), activate(), previewIndex, buildDockItems(), normalizePath()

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

## Knowledge Gaps
- **17 isolated node(s):** `prisma`, `Launched`, `Focused`, `Minimized`, `Levels` (+12 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 507 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **9 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `MusicVideo.svelte`, `nowPlaying.svelte.ts`, `SceneLyrics.svelte`, `createDockMotion`, `package.json`, `createPreviewHover`, `sceneIntro.ts`, `magnify.ts`, `dockItems.ts`, `Projektplan: Prisma – eigenes Glas-Dock für Windows`, `MediaWidget.svelte`?**
  _High betweenness centrality (0.020) - this node is a cross-community bridge._
- **What connects `prisma`, `Launched`, `Focused` to the rest of the system?**
  _17 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06464646464646465 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `svelte` to `MusicVideo.svelte`, `PreviewPanel.svelte`, `SceneLyrics.svelte`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `api.ts`, `MiniPlayer.svelte`?**
  _High betweenness centrality (0.016) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.07918552036199095 - nodes in this community are weakly interconnected._
- **Why does `run()` connect `run` to `media.rs`, `dock_window.rs`, `wallpaper.rs`, `.on_event`, `guard.rs`, `taskbar.rs`, `lib.rs`, `settings.rs`, `queue.rs`?**
  _High betweenness centrality (0.011) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07183673469387755 - nodes in this community are weakly interconnected._