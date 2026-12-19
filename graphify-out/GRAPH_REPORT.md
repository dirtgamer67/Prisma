# Graph Report - Prisma  (2026-12-20)

## Corpus Check
- 220 files · ~102,565 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 2581 nodes · 5242 edges · 118 communities (103 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 150 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3d5de98b`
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
- mod.rs
- fullscreen.rs
- app_actions.rs
- bridge.rs
- Dock.svelte
- thumbnails.rs
- MusicScene.svelte
- api.ts
- taskbar.rs
- window_tracker.rs
- settings.rs
- MiniPlayer.svelte
- ControlCenter.svelte
- appbar.rs
- control_commands.rs
- search_window.rs
- content.js
- tray_data.rs
- tray_host.rs
- window_glass.rs
- tauri.conf.json
- manifest.json
- glassMerge.ts
- SettingsWindow.svelte
- app_info.rs
- layered.rs
- ThemeSettings.svelte
- AppState
- TimerAlert.svelte
- tray_click.rs
- popup_window.rs
- window_filter.rs
- compilerOptions
- network.rs
- capture.rs
- SceneClock.svelte
- commands.rs
- queue.rs
- glass_theme.rs
- theme.rs
- default.json
- CalendarView.svelte
- Prisma – YT-Music-Brücke (Firefox)
- wifi.rs
- background.js
- ssr
- prisma
- docks.rs
- timer.rs
- morph.ts
- monitors.rs
- media_merge.rs
- svelte
- search_commands.rs
- audio_volume.rs
- outside_click.rs
- TrayOverflow.svelte
- WifiList.svelte
- videoMatch.js
- stay_visible.rs
- window_proc
- SceneLyrics.svelte
- start_commands.rs
- bluetooth.rs
- ytLyrics.test.ts
- .on_event
- start
- queue.test.ts
- media_info.rs
- paint.rs
- hashmap
- types.ts
- StartMenu.svelte
- dock_glass.rs
- MediaWidget.svelte
- glassShape
- sceneIntro.ts
- SceneVideos.svelte
- createPreviewHover
- neckFlow.ts
- createDockPanels
- Signal
- results.ts
- settings_window.rs
- coverColor.ts
- vitest
- dockPulse
- hashmap
- glassRefract.ts
- TrayIcon
- PanelNeck.svelte
- panel_glass.rs
- nowPlaying.svelte.ts
- HWND
- power.rs
- dockJelly.ts
- IconKey
- screens.rs
- watch_outside_clicks
- Incoming
- Capture

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 63 edges
2. `vitest` - 35 edges
3. `AppState` - 28 edges
4. `svelte` - 20 edges
5. `bubble()` - 18 edges
6. `logged()` - 18 edges
7. `createNowPlaying()` - 17 edges
8. `to_wide()` - 17 edges
9. `Aufbau des Docks` - 16 edges
10. `createTimerState()` - 15 edges

## Surprising Connections (you probably didn't know these)
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Aufbau des Docks` --references--> `jelly()`  [INFERRED]
  CLAUDE.md → src/lib/morph.ts
- `Aufbau des Docks` --references--> `pendingMorph()`  [INFERRED]
  CLAUDE.md → src/lib/morph.ts
- `Aufbau des Docks` --references--> `trackMorph()`  [INFERRED]
  CLAUDE.md → src/lib/morph.ts
- `Aufbau des Docks` --references--> `setMorphProgress()`  [INFERRED]
  CLAUDE.md → src/lib/morph.ts

## Import Cycles
- 1-file cycle: `src-tauri/src/hyperglass/mod.rs -> src-tauri/src/hyperglass/mod.rs`
- 1-file cycle: `src-tauri/src/search_commands.rs -> src-tauri/src/search_commands.rs`
- 1-file cycle: `src-tauri/src/shortcut.rs -> src-tauri/src/shortcut.rs`
- 2-file cycle: `src-tauri/src/dock_window.rs -> src-tauri/src/docks.rs -> src-tauri/src/dock_window.rs`
- 2-file cycle: `src-tauri/src/hyperglass/mod.rs -> src-tauri/src/hyperglass/render.rs -> src-tauri/src/hyperglass/mod.rs`
- 3-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 4-file cycle: `src-tauri/src/app_info.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/app_info.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/win32.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 5-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/monitors.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/taskbar.rs -> src-tauri/src/monitors.rs -> src-tauri/src/lib.rs`

## Communities (118 total, 15 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.13
Nodes (13): get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME, LAST, EXTENSION_SOURCE, next_batch() (+5 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.12
Nodes (20): BarRect, DOCK_HEIGHT, forward_appbar_messages(), glass_window(), LAST_LAYOUT, LAST_REGION, Layout, MAGNIFY_ZONE (+12 more)

### Community 3 - "icons.rs"
Cohesion: 0.12
Nodes (11): bitmap_to_rgba(), encode_png(), explorer_icon_is_a_png(), extract(), extract_at(), hicon_data_url(), icon_data_url(), ICON_SIZE (+3 more)

### Community 4 - "wallpaper.rs"
Cohesion: 0.10
Nodes (12): attach_behind_icons(), BROWSER_ARGS, cover_primary_monitor(), create(), find_icons_host(), make_child_style(), raise_within_wallpaper(), refit() (+4 more)

### Community 5 - "audio_capture.rs"
Cohesion: 0.08
Nodes (34): DOCK_ENABLED, dock_wants(), feed(), GAME_MODE, LEVELS_EVENT, Message, Levels, Stop (+26 more)

### Community 6 - "createDockMotion"
Cohesion: 0.12
Nodes (9): createDockMotion(), kick(), loop(), DockMotionOptions, MotionFrame, stepStrength(), setup(), createGlassFollow() (+1 more)

### Community 7 - "package.json"
Cohesion: 0.06
Nodes (36): dependencies, @tauri-apps/plugin-log@^2.10.2, description, devDependencies, svelte@^5.56.3, svelte-check@^4.6.0, @sveltejs/adapter-static@^3.0.10, @sveltejs/kit@^2.65.1 (+28 more)

### Community 8 - "guard.rs"
Cohesion: 0.09
Nodes (13): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, guard_log(), MAX_RESTARTS, restore_taskbar(), run_guard() (+5 more)

### Community 9 - "search_index.rs"
Cohesion: 0.06
Nodes (27): all(), apps(), dedupe(), deinstallieren_und_hilfe_werden_ausgeblendet(), doppelte_apps_nach_name_und_dateien_nach_pfad(), entry(), FILE_ATTRIBUTE_HIDDEN, file_name() (+19 more)

### Community 10 - "mod.rs"
Cohesion: 0.10
Nodes (16): NEXT_ID, YT_LYRICS_ARRIVED, ACTIVE, BAR_RADIUS, configure(), GAP_MS, gap_ms(), glaeser_aller_docks_und_popups() (+8 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.14
Nodes (13): check_now(), covered_monitor(), covers(), fullscreen_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.08
Nodes (15): activate(), Activation, Focused, Launched, Minimized, bring_to_front(), close_all(), launch() (+7 more)

### Community 13 - "bridge.rs"
Cohesion: 0.05
Nodes (46): accept(), active_track(), check_origin(), handle_text(), is_allowed_origin(), Latest, LATEST, MAX_CLIENTS (+38 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (55): onRunningAppsChanged(), onTimerDone(), setDockLayout(), control, extraOf(), glassFollow, groupDividerShift, groups (+47 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.11
Nodes (12): css_rect_is_scaled_to_physical_pixels(), describe(), DEST, hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.11
Nodes (17): onGameMode(), setVideoVisible(), accent, accentText, active, gameMode, hide(), layers (+9 more)

### Community 17 - "api.ts"
Cohesion: 0.04
Nodes (53): activateApp(), AppSettings, AudioLevels, getDockState(), getMasterVolume(), getNetworkState(), getQueue(), getTimer() (+45 more)

### Community 18 - "taskbar.rs"
Cohesion: 0.10
Nodes (21): apply(), default_work_area(), EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, explorer_tray(), hide(), is_autohide() (+13 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.10
Nodes (7): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, on_event(), RunningApp, RunningState, TRACKER_THREAD

### Community 20 - "settings.rs"
Cohesion: 0.05
Nodes (22): KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin(), MAX_OFFSET_MS, MAX_SONGS, logs_dir(), normalize(), prisma_dir() (+14 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.12
Nodes (18): mediaSeek(), clock, dragFraction, elapsed, fractionAt(), media, { now, musicMode, lyrics, element = $bindable(), onlayout, onclose }, onSeekDown() (+10 more)

### Community 22 - "ControlCenter.svelte"
Cohesion: 0.07
Nodes (27): getAppVolumes(), setAppVolume(), apps, appVolume(), { control, timer, request, right, element = $bindable(), onlayout }, icons, Props, senders (+19 more)

### Community 23 - "appbar.rs"
Cohesion: 0.09
Nodes (14): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+6 more)

### Community 24 - "control_commands.rs"
Cohesion: 0.13
Nodes (13): blocking(), bluetooth_devices(), bluetooth_pair(), get_app_volumes(), get_master_volume(), get_network_state(), set_app_volume(), set_master_volume() (+5 more)

### Community 25 - "search_window.rs"
Cohesion: 0.20
Nodes (5): create(), HOTKEY_ID, SEARCH, start_hotkey(), toggle()

### Community 26 - "content.js"
Cohesion: 0.08
Nodes (42): Aktueller Stand, Befehle, Bekannte Grenzen, Code-Regeln, Ordnerstruktur, Prisma, Technik, APP_CLIENT (+34 more)

### Community 27 - "tray_data.rs"
Cohesion: 0.13
Nodes (24): apply(), data(), guid_ist_der_schluessel_wenn_gesetzt(), hinzufuegen_aendern_verstecken_loeschen(), liest_nachricht_und_prueft_die_signatur(), NIF_GUID, NIF_ICON, NIF_MESSAGE (+16 more)

### Community 28 - "tray_host.rs"
Cohesion: 0.08
Nodes (9): BROADCASTING, CHANGED, COPYDATA_TRAY, FORWARD_TIMEOUT_MS, OWN, run(), start(), TASKBAR_CREATED (+1 more)

### Community 29 - "window_glass.rs"
Cohesion: 0.12
Nodes (19): hide(), apply(), apply_acrylic(), create_for_popup(), current_theme(), ENABLED, glass_label(), glass_labels() (+11 more)

### Community 30 - "tauri.conf.json"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 31 - "manifest.json"
Cohesion: 0.12
Nodes (16): background, scripts, browser_specific_settings, gecko, content_scripts, required, description, data_collection_permissions (+8 more)

### Community 32 - "glassMerge.ts"
Cohesion: 0.12
Nodes (18): Blob, blobDistance(), boxDistance(), EMPTY, join(), key(), next(), march() (+10 more)

### Community 33 - "SettingsWindow.svelte"
Cohesion: 0.10
Nodes (20): @tauri-apps/api@^2, @tauri-apps/api, closeSettingsWindow(), getAppSettings(), setAppSetting(), close(), lyricsShown, musicMode (+12 more)

### Community 34 - "app_info.rs"
Cohesion: 0.26
Nodes (8): open_uri(), display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query(), to_wide()

### Community 36 - "ThemeSettings.svelte"
Cohesion: 0.06
Nodes (35): getTheme(), onThemeChanged(), setTheme(), { label, hint, checked, onchange }, active, change(), CORNERS, send (+27 more)

### Community 37 - "AppState"
Cohesion: 0.20
Nodes (16): activate_app(), get_dock_state(), get_icon(), get_lyrics(), get_lyrics_offsets(), get_lyrics_visible(), get_music_video_enabled(), hide_video_later() (+8 more)

### Community 38 - "TimerAlert.svelte"
Cohesion: 0.13
Nodes (17): Props, { timer, durationMs, element = $bindable(), onlayout, onclose }, progress, { timer, onclick }, minutes, progress, shown, { timer } (+9 more)

### Community 39 - "tray_click.rs"
Cohesion: 0.12
Nodes (3): click(), NIN_SELECT, notify_changed()

### Community 40 - "popup_window.rs"
Cohesion: 0.21
Nodes (12): create(), hide(), just_hidden(), LAST_HIDE, Placement, AboveAt, Center, Popup (+4 more)

### Community 41 - "window_filter.rs"
Cohesion: 0.32
Nodes (11): hidden_cloaked_untitled_and_own_windows_are_skipped(), is_app_window(), normal(), normal_window_counts(), SHELL_CLASSES, taskbar_is_skipped(), tool_windows_and_dialogs_are_skipped_unless_appwindow(), WindowInfo (+3 more)

### Community 42 - "compilerOptions"
Cohesion: 0.17
Nodes (11): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+3 more)

### Community 43 - "network.rs"
Cohesion: 0.16
Nodes (12): current(), kind_follows_windows_flags(), kind_of(), LAST, NETWORK_EVENT, NetworkState, radio_on(), RADIOS (+4 more)

### Community 44 - "capture.rs"
Cohesion: 0.08
Nodes (3): FORMAT, LEVEL, Textures

### Community 45 - "SceneClock.svelte"
Cohesion: 0.17
Nodes (17): box, date, height, mapUrl, now, pull, time, vb (+9 more)

### Community 46 - "commands.rs"
Cohesion: 0.13
Nodes (17): close_window(), describe_windows(), DockState, focus_window(), get_queue(), logged(), LYRICS_OFFSETS_EVENT, LYRICS_VISIBLE_EVENT (+9 more)

### Community 47 - "queue.rs"
Cohesion: 0.19
Nodes (14): APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS, only_youtube_images_over_https() (+6 more)

### Community 48 - "glass_theme.rs"
Cohesion: 0.15
Nodes (6): apply(), apply_label(), apply_to(), set_corners(), set_opacity(), prepare()

### Community 49 - "theme.rs"
Cohesion: 0.11
Nodes (13): bringt_kaputte_werte_in_ordnung(), clamp01(), Corners, Round, Small, Square, GlassVariant, Clear (+5 more)

### Community 50 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 51 - "CalendarView.svelte"
Cohesion: 0.15
Nodes (21): CalendarDay, CalendarWeek, dayKey(), easterSunday(), germanHolidays(), fromEaster(), isoWeek(), monthGrid() (+13 more)

### Community 52 - "Prisma – YT-Music-Brücke (Firefox)"
Cohesion: 0.40
Nodes (4): Aufbau, Einbauen (zum Ausprobieren), Prisma – YT-Music-Brücke (Firefox), Prüfen

### Community 53 - "wifi.rs"
Cohesion: 0.15
Nodes (10): ADAPTER, connect(), ConnectOutcome, Connected, Failed, NeedsPassword, ein_eintrag_pro_netz_verbundenes_zuerst(), merge() (+2 more)

### Community 54 - "background.js"
Cohesion: 0.67
Nodes (3): ensureSocket(), sendToDock(), tabs

### Community 62 - "docks.rs"
Cohesion: 0.13
Nodes (23): set_fullscreen_monitors(), CLIENTS, DOCK_LABEL, GLASS_LABEL, RESERVED_HEIGHT, CHANGES, create_secondary(), Dock (+15 more)

### Community 63 - "timer.rs"
Cohesion: 0.18
Nodes (15): change(), emit(), get_timer(), grenzen(), laeuft_ab_und_ist_dann_weg(), laeuft_pausiert_und_laeuft_weiter(), MAX_MS, MIN (+7 more)

### Community 64 - "morph.ts"
Cohesion: 0.13
Nodes (30): bubble(), BUBBLE_FOLLOW_MS, placeBody(), spring(), cancelPendingMorph(), clamp01(), clippedShape(), DONE() (+22 more)

### Community 65 - "monitors.rs"
Cohesion: 0.19
Nodes (12): all(), collect(), hauptbildschirm_zuerst_dann_von_links(), Monitor, monitor(), order(), platz_unten_freihalten(), PRIMARY_FLAG (+4 more)

### Community 66 - "media_merge.rs"
Cohesion: 0.25
Nodes (17): at(), broken_numbers_do_not_crash(), cover_of_another_song_is_not_used(), DRIFT_MS, ext(), extension_wins_and_borrows_the_matching_cover(), is_significant(), merge() (+9 more)

### Community 67 - "svelte"
Cohesion: 0.09
Nodes (22): svelte, bluetoothDevices(), bluetoothPair(), openSettings(), { bluetoothOn }, busy, devices, load() (+14 more)

### Community 68 - "search_commands.rs"
Cohesion: 0.39
Nodes (6): kodiert_leerzeichen_umlaute_und_sonderzeichen(), open_search_result(), percent_encode(), search_entries(), search_web(), toggle_search()

### Community 69 - "audio_volume.rs"
Cohesion: 0.05
Nodes (31): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+23 more)

### Community 70 - "outside_click.rs"
Cohesion: 0.10
Nodes (10): APP, dock_at(), DOCK_WINDOWS, on_mouse(), OUTSIDE_CLICK_EVENT, remember_docks(), run(), set_watching() (+2 more)

### Community 71 - "TrayOverflow.svelte"
Cohesion: 0.18
Nodes (12): { tray, item, size = 26, onclicked }, hidden, pinned, { tray, open, ontoggle }, items, left, Props, { tray, centerX, element = $bindable(), onlayout, onclose } (+4 more)

### Community 72 - "WifiList.svelte"
Cohesion: 0.16
Nodes (14): wifiConnect(), wifiDisconnect(), wifiScan(), busy, choose(), connect(), disconnect(), message (+6 more)

### Community 73 - "videoMatch.js"
Cohesion: 0.16
Nodes (9): artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo(), titleKeys(), Candidate (+1 more)

### Community 75 - "stay_visible.rs"
Cohesion: 0.14
Nodes (4): keep_restored(), MSG_RESTORE, restore_if_minimized(), SUBCLASS_ID

### Community 76 - "window_proc"
Cohesion: 0.46
Nodes (4): forward(), own(), raise_and_announce(), window_proc()

### Community 77 - "SceneLyrics.svelte"
Cohesion: 0.18
Nodes (12): Props, current, { lines, index, media }, next, playing, Props, words, Props (+4 more)

### Community 78 - "start_commands.rs"
Cohesion: 0.35
Nodes (7): Anchor, GAP, hide_popups(), placement(), power_action(), START, toggle_start_menu()

### Community 79 - "bluetooth.rs"
Cohesion: 0.20
Nodes (6): BtDevice, device(), devices(), is_connected(), merge(), verbundene_zuerst_doppelte_und_namenlose_weg()

### Community 80 - "ytLyrics.test.ts"
Cohesion: 0.21
Nodes (6): findAll(), lrcTime(), readTimedLyrics(), sourceText(), ReadResult, YtLyrics

### Community 81 - ".on_event"
Cohesion: 0.23
Nodes (11): is_top_level(), process_path(), to_raw(), top_level_windows(), uwp_app_pid(), window_info(), run(), SharedRunning (+3 more)

### Community 82 - "start"
Cohesion: 0.20
Nodes (9): create_device(), create_textures(), Gpu, read_small(), SendDevice, Small, start(), winrt_device() (+1 more)

### Community 83 - "queue.test.ts"
Cohesion: 0.33
Nodes (7): toItem(), upcoming(), data(), Entry, entry(), Item, runs()

### Community 84 - "media_info.rs"
Cohesion: 0.19
Nodes (11): data_url(), data_url_keeps_image_types_and_defaults_to_jpeg(), filetime_becomes_unix_time(), filetime_to_unix_ms(), is_not_ready(), MAX_COVER_BYTES, MediaInfo, read() (+3 more)

### Community 85 - "paint.rs"
Cohesion: 0.09
Nodes (44): Blob, blob(), bounds(), combine(), Field, getrennter_hals_laesst_luft(), grenzen_umfassen_den_hals(), Neck (+36 more)

### Community 87 - "types.ts"
Cohesion: 0.08
Nodes (31): describeWindows(), showThumbnails(), { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }, Props, { panels, control, tray, now, musicMode, lyrics, menu, timer, onlayout }, Props, { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }, left (+23 more)

### Community 88 - "StartMenu.svelte"
Cohesion: 0.06
Nodes (36): getIcon(), hidePopups(), onSearchOpened(), onStartOpened(), openSearchResult(), searchWeb(), loadIcons(), close() (+28 more)

### Community 89 - "dock_glass.rs"
Cohesion: 0.23
Nodes (4): create(), keep_active_look(), make_tool_window(), on_main_thread()

### Community 90 - "MediaWidget.svelte"
Cohesion: 0.19
Nodes (11): lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, progress, video, progress, formatTime(), positionAt() (+3 more)

### Community 91 - "glassShape"
Cohesion: 0.20
Nodes (14): onPopupHidden(), setGlassShape(), morphSize(), glassShape(), onFocus(), onVisibility(), pop(), follow() (+6 more)

### Community 92 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 93 - "SceneVideos.svelte"
Cohesion: 0.26
Nodes (10): { media, videoId, nextVideoId, onshowing }, plan, preloadFor, EMPTY_PLAN, other(), planSlots(), PRELOAD_LEAD_MS, preloadDelay() (+2 more)

### Community 94 - "createPreviewHover"
Cohesion: 0.23
Nodes (4): createPreviewHover(), later(), DEFAULT_PREVIEW_DELAYS, PreviewHoverOptions

### Community 95 - "neckFlow.ts"
Cohesion: 0.35
Nodes (9): absorb(), BREAK_TIME, clamp(), NeckState, neckState(), reachAt(), smooth(), bar (+1 more)

### Community 97 - "createDockPanels"
Cohesion: 0.18
Nodes (4): onOutsideClick(), watchOutsideClicks(), createDockPanels(), toggle()

### Community 98 - "Signal"
Cohesion: 0.25
Nodes (8): DeviceCallback, Signal, Extension, Properties, Session, State, subscribe(), Watched

### Community 99 - "results.ts"
Cohesion: 0.14
Nodes (25): calculate(), peek(), power(), primary(), product(), sum(), take(), unary() (+17 more)

### Community 100 - "settings_window.rs"
Cohesion: 0.29
Nodes (6): AppSettings, close_settings_window(), get_app_settings(), open_settings_window(), set_app_setting(), SETTINGS_LABEL

### Community 101 - "coverColor.ts"
Cohesion: 0.33
Nodes (5): accentFromImage(), accentFromPixels(), luminance(), MIN_TEXT_LUMINANCE, readable()

### Community 102 - "vitest"
Cohesion: 0.29
Nodes (3): pick(), vitest, Input

### Community 103 - "dockPulse"
Cohesion: 0.32
Nodes (4): onAudioLevels(), showLevels(), dockPulse(), shapeLevel()

### Community 105 - "glassRefract.ts"
Cohesion: 0.32
Nodes (3): displacementMap(), EDGE_BLUR, refractionMapUrl()

### Community 106 - "TrayIcon"
Cohesion: 0.38
Nodes (5): TrayIcon, exe_of(), ICONS, items(), owner_of()

### Community 107 - "PanelNeck.svelte"
Cohesion: 0.17
Nodes (17): Aufbau des Docks, BUBBLE_IN_MS, BUBBLE_OUT_MS, bubblesOff(), onPointerMove(), animate(), clear(), frame() (+9 more)

### Community 108 - "panel_glass.rs"
Cohesion: 0.14
Nodes (14): configure(), create(), destroy(), ENABLED, label_for(), namen_der_panel_glaeser(), PxRect, RADIUS (+6 more)

### Community 109 - "nowPlaying.svelte.ts"
Cohesion: 0.15
Nodes (19): getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset(), { now }, offsetLabel (+11 more)

### Community 110 - "HWND"
Cohesion: 0.53
Nodes (4): is_real(), set_bar(), set_shape(), set_shape_with_neck()

### Community 112 - "dockJelly.ts"
Cohesion: 0.53
Nodes (4): BAR_WOBBLE_MS, barJellyFrames(), ys(), wobbleBar()

### Community 113 - "IconKey"
Cohesion: 0.50
Nodes (3): IconKey, Guid, Owner

### Community 114 - "screens.rs"
Cohesion: 0.39
Nodes (4): CaptureHandle, CAPTURES, origin(), sync()

### Community 121 - "Incoming"
Cohesion: 0.29
Nodes (6): Incoming, Gone, Lyrics, Queue, State, ExtensionTrack

## Knowledge Gaps
- **28 isolated node(s):** `Extension`, `Properties`, `Session`, `State`, `Focused` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 880 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `MusicVideo.svelte`, `createDockMotion`, `package.json`, `Dock.svelte`, `glassMerge.ts`, `ThemeSettings.svelte`, `TimerAlert.svelte`, `SceneClock.svelte`, `CalendarView.svelte`, `morph.ts`, `videoMatch.js`, `SceneLyrics.svelte`, `ytLyrics.test.ts`, `queue.test.ts`, `types.ts`, `StartMenu.svelte`, `MediaWidget.svelte`, `sceneIntro.ts`, `SceneVideos.svelte`, `createPreviewHover`, `neckFlow.ts`, `results.ts`, `coverColor.ts`, `dockPulse`, `glassRefract.ts`, `nowPlaying.svelte.ts`, `dockJelly.ts`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **What connects `Extension`, `Properties`, `Session` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13333333333333333 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `svelte` to `MusicVideo.svelte`, `TimerAlert.svelte`, `package.json`, `WifiList.svelte`, `SceneClock.svelte`, `Dock.svelte`, `SceneLyrics.svelte`, `MusicScene.svelte`, `api.ts`, `MiniPlayer.svelte`, `ControlCenter.svelte`, `types.ts`, `StartMenu.svelte`, `SceneVideos.svelte`?**
  _High betweenness centrality (0.014) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `reportError()` connect `api.ts` to `SettingsWindow.svelte`, `createDockPanels`, `svelte`, `ThemeSettings.svelte`, `dockPulse`, `WifiList.svelte`, `SceneClock.svelte`, `Dock.svelte`, `nowPlaying.svelte.ts`, `MusicScene.svelte`, `MiniPlayer.svelte`, `ControlCenter.svelte`, `types.ts`, `StartMenu.svelte`, `content.js`, `glassShape`?**
  _High betweenness centrality (0.014) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12096774193548387 - nodes in this community are weakly interconnected._