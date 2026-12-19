# Graph Report - Prisma  (2026-12-19)

## Corpus Check
- 220 files · ~101,180 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 2574 nodes · 5210 edges · 117 communities (102 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 147 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `367e6acd`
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
- appbar.rs
- window_tracker.rs
- settings.rs
- MiniPlayer.svelte
- ControlCenter.svelte
- lyrics.rs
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
- nowPlaying.svelte.ts
- ThemeSettings.svelte
- audio_volume.rs
- TimerAlert.svelte
- tray_click.rs
- popup_window.rs
- window_filter.rs
- compilerOptions
- network.rs
- capture.rs
- SceneClock.svelte
- commands.rs
- layered.rs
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
- StartMenu.svelte
- svelte
- search_commands.rs
- audio_watch.rs
- outside_click.rs
- TrayOverflow.svelte
- WifiList.svelte
- videoMatch.js
- win32.rs
- stay_visible.rs
- window_proc
- SceneLyrics.svelte
- start_commands.rs
- bluetooth.rs
- ytLyrics.test.ts
- bubble.ts
- paint.rs
- queue.test.ts
- reportError
- merge.rs
- hashmap
- types.ts
- power.rs
- taskbar.rs
- render.rs
- glassShape
- sceneIntro.ts
- SceneVideos.svelte
- watch_outside_clicks
- neckFlow.ts
- lib.rs
- createDockPanels
- shortcut.rs
- to_wide
- settings_window.rs
- PCWSTR
- queue.rs
- logging.rs
- AppState
- createGlassFollow
- neck_glass.rs
- PanelNeck.svelte
- panel_glass.rs
- coverColor.ts
- YoutubeLyrics
- accept
- audio_sessions.rs
- apply
- paths.rs
- TrayIcon
- state.rs

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 63 edges
2. `vitest` - 35 edges
3. `AppState` - 28 edges
4. `svelte` - 20 edges
5. `logged()` - 18 edges
6. `createNowPlaying()` - 17 edges
7. `to_wide()` - 17 edges
8. `bubble()` - 15 edges
9. `createTimerState()` - 15 edges
10. `Neck` - 15 edges

## Surprising Connections (you probably didn't know these)
- `Aufbau des Docks` --references--> `onPointerMove()`  [INFERRED]
  CLAUDE.md → src/lib/components/Dock.svelte
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Aufbau des Docks` --references--> `bubblesOff()`  [INFERRED]
  CLAUDE.md → src/lib/bubble.ts
- `Aufbau des Docks` --references--> `clear()`  [INFERRED]
  CLAUDE.md → src/lib/components/PanelNeck.svelte
- `Bekannte Grenzen` --references--> `seekTo()`  [INFERRED]
  CLAUDE.md → src/lib/components/MiniPlayer.svelte

## Import Cycles
- 1-file cycle: `src-tauri/src/hyperglass/mod.rs -> src-tauri/src/hyperglass/mod.rs`
- 1-file cycle: `src-tauri/src/search_commands.rs -> src-tauri/src/search_commands.rs`
- 1-file cycle: `src-tauri/src/shortcut.rs -> src-tauri/src/shortcut.rs`
- 2-file cycle: `src-tauri/src/hyperglass/mod.rs -> src-tauri/src/hyperglass/render.rs -> src-tauri/src/hyperglass/mod.rs`
- 2-file cycle: `src-tauri/src/dock_window.rs -> src-tauri/src/docks.rs -> src-tauri/src/dock_window.rs`
- 3-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 4-file cycle: `src-tauri/src/app_info.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/app_info.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/win32.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 5-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/monitors.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/taskbar.rs -> src-tauri/src/monitors.rs -> src-tauri/src/lib.rs`

## Communities (117 total, 15 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.05
Nodes (55): DeviceCallback, Incoming, Gone, Lyrics, Queue, State, get_media(), current() (+47 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.11
Nodes (21): BarRect, DOCK_HEIGHT, forward_appbar_messages(), glass_window(), LAST_LAYOUT, LAST_REGION, Layout, MAGNIFY_ZONE (+13 more)

### Community 3 - "icons.rs"
Cohesion: 0.12
Nodes (9): bitmap_to_rgba(), encode_png(), explorer_icon_is_a_png(), hicon_data_url(), icon_data_url(), ICON_SIZE, icon_to_rgba(), missing_file_is_an_error() (+1 more)

### Community 4 - "wallpaper.rs"
Cohesion: 0.10
Nodes (12): attach_behind_icons(), BROWSER_ARGS, cover_primary_monitor(), create(), find_icons_host(), make_child_style(), raise_within_wallpaper(), refit() (+4 more)

### Community 5 - "audio_capture.rs"
Cohesion: 0.08
Nodes (34): DOCK_ENABLED, dock_wants(), feed(), GAME_MODE, LEVELS_EVENT, Message, Levels, Stop (+26 more)

### Community 6 - "createDockMotion"
Cohesion: 0.11
Nodes (11): createDockMotion(), kick(), loop(), DockMotionOptions, MotionFrame, stepStrength(), setup(), createPreviewHover() (+3 more)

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
Nodes (20): NEXT_ID, ACTIVE, BAR_RADIUS, configure(), GAP_MS, gap_ms(), glaeser_aller_docks_und_popups(), handles() (+12 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.13
Nodes (13): check_now(), covered_monitor(), covers(), fullscreen_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.09
Nodes (11): activate(), Activation, Focused, Launched, Minimized, bring_to_front(), close_all(), minimize_all() (+3 more)

### Community 13 - "bridge.rs"
Cohesion: 0.08
Nodes (18): active_track(), check_origin(), CLIENTS, is_allowed_origin(), Latest, LATEST, MAX_CLIENTS, MAX_MESSAGE_BYTES (+10 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (55): setDockLayout(), BUBBLE_FOLLOW_MS, control, extraOf(), glassFollow, groupDividerShift, groups, hover (+47 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.11
Nodes (12): css_rect_is_scaled_to_physical_pixels(), describe(), DEST, hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.09
Nodes (21): onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active, gameMode, hide() (+13 more)

### Community 17 - "api.ts"
Cohesion: 0.05
Nodes (32): AppSettings, AudioLevels, getAppVolumes(), getMasterVolume(), getNetworkState(), getQueue(), launchNew(), onDockReset() (+24 more)

### Community 18 - "appbar.rs"
Cohesion: 0.09
Nodes (14): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+6 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.10
Nodes (11): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, on_event(), run(), RunningApp, RunningState, SharedRunning (+3 more)

### Community 20 - "settings.rs"
Cohesion: 0.14
Nodes (11): app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp, save(), save_and_load_roundtrip() (+3 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.08
Nodes (29): mediaSeek(), lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, progress, video, clock, dragFraction (+21 more)

### Community 22 - "ControlCenter.svelte"
Cohesion: 0.05
Nodes (40): svelte, setAppVolume(), date, now, { onclick }, time, apps, appVolume() (+32 more)

### Community 23 - "lyrics.rs"
Cohesion: 0.16
Nodes (19): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+11 more)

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
Cohesion: 0.13
Nodes (18): apply(), apply_acrylic(), create_for_popup(), current_theme(), ENABLED, glass_label(), glass_labels(), hide() (+10 more)

### Community 30 - "tauri.conf.json"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 31 - "manifest.json"
Cohesion: 0.12
Nodes (16): background, scripts, browser_specific_settings, gecko, content_scripts, required, description, data_collection_permissions (+8 more)

### Community 32 - "glassMerge.ts"
Cohesion: 0.12
Nodes (17): Blob, blobDistance(), boxDistance(), EMPTY, join(), key(), next(), march() (+9 more)

### Community 33 - "SettingsWindow.svelte"
Cohesion: 0.10
Nodes (20): @tauri-apps/api@^2, @tauri-apps/api, closeSettingsWindow(), getAppSettings(), setAppSetting(), close(), lyricsShown, musicMode (+12 more)

### Community 34 - "app_info.rs"
Cohesion: 0.26
Nodes (6): display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query()

### Community 35 - "nowPlaying.svelte.ts"
Cohesion: 0.15
Nodes (19): getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset(), { now }, offsetLabel (+11 more)

### Community 36 - "ThemeSettings.svelte"
Cohesion: 0.06
Nodes (35): getTheme(), onThemeChanged(), setTheme(), { label, hint, checked, onchange }, active, change(), CORNERS, send (+27 more)

### Community 37 - "audio_volume.rs"
Cohesion: 0.17
Nodes (10): apps(), default_device(), endpoint_volume(), ensure_com(), enumerator(), master(), MasterVolume, sessions() (+2 more)

### Community 38 - "TimerAlert.svelte"
Cohesion: 0.13
Nodes (14): progress, { timer, onclick }, minutes, progress, shown, { timer }, dateText, { timer, view, onview } (+6 more)

### Community 39 - "tray_click.rs"
Cohesion: 0.11
Nodes (4): click(), NIN_SELECT, ICONS, notify_changed()

### Community 40 - "popup_window.rs"
Cohesion: 0.27
Nodes (12): create(), hide(), just_hidden(), LAST_HIDE, Placement, AboveAt, Center, Popup (+4 more)

### Community 41 - "window_filter.rs"
Cohesion: 0.32
Nodes (11): hidden_cloaked_untitled_and_own_windows_are_skipped(), is_app_window(), normal(), normal_window_counts(), SHELL_CLASSES, taskbar_is_skipped(), tool_windows_and_dialogs_are_skipped_unless_appwindow(), WindowInfo (+3 more)

### Community 42 - "compilerOptions"
Cohesion: 0.17
Nodes (11): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+3 more)

### Community 43 - "network.rs"
Cohesion: 0.17
Nodes (12): current(), kind_follows_windows_flags(), kind_of(), LAST, NETWORK_EVENT, NetworkState, radio_on(), RADIOS (+4 more)

### Community 44 - "capture.rs"
Cohesion: 0.06
Nodes (15): Capture, create_device(), create_textures(), FORMAT, Gpu, LEVEL, read_small(), SendDevice (+7 more)

### Community 45 - "SceneClock.svelte"
Cohesion: 0.12
Nodes (20): box, date, height, mapUrl, now, pull, time, vb (+12 more)

### Community 46 - "commands.rs"
Cohesion: 0.12
Nodes (19): close_window(), describe_windows(), DockState, focus_window(), get_queue(), hide_video_later(), logged(), LYRICS_OFFSETS_EVENT (+11 more)

### Community 48 - "glass_theme.rs"
Cohesion: 0.15
Nodes (5): apply(), apply_label(), apply_to(), set_corners(), set_opacity()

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
Cohesion: 0.17
Nodes (20): set_fullscreen_monitors(), DOCK_LABEL, GLASS_LABEL, RESERVED_HEIGHT, CHANGES, create_secondary(), Dock, dock_label() (+12 more)

### Community 63 - "timer.rs"
Cohesion: 0.16
Nodes (16): YT_LYRICS_ARRIVED, change(), emit(), get_timer(), grenzen(), laeuft_ab_und_ist_dann_weg(), laeuft_pausiert_und_laeuft_weiter(), MAX_MS (+8 more)

### Community 64 - "morph.ts"
Cohesion: 0.20
Nodes (20): Aufbau des Docks, clamp01(), clippedRect(), clippedShape(), DONE(), jelly(), lerp(), liftAt() (+12 more)

### Community 65 - "monitors.rs"
Cohesion: 0.19
Nodes (11): all(), collect(), hauptbildschirm_zuerst_dann_von_links(), monitor(), order(), platz_unten_freihalten(), PRIMARY_FLAG, rect() (+3 more)

### Community 66 - "StartMenu.svelte"
Cohesion: 0.05
Nodes (58): getIcon(), hidePopups(), onSearchOpened(), onStartOpened(), searchWeb(), loadIcons(), close(), entries (+50 more)

### Community 67 - "svelte"
Cohesion: 0.14
Nodes (14): bluetoothDevices(), bluetoothPair(), openSettings(), { bluetoothOn }, busy, devices, load(), message (+6 more)

### Community 68 - "search_commands.rs"
Cohesion: 0.39
Nodes (6): kodiert_leerzeichen_umlaute_und_sonderzeichen(), open_search_result(), percent_encode(), search_entries(), search_web(), toggle_search()

### Community 69 - "audio_watch.rs"
Cohesion: 0.17
Nodes (6): emit(), MASTER_EVENT, run(), start(), VolumeCallback, VolumeCallback_Impl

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

### Community 74 - "win32.rs"
Cohesion: 0.11
Nodes (7): is_top_level(), process_path(), to_raw(), top_level_windows(), uwp_app_pid(), window_info(), Tracker

### Community 75 - "stay_visible.rs"
Cohesion: 0.10
Nodes (8): create(), keep_active_look(), make_tool_window(), on_main_thread(), keep_restored(), MSG_RESTORE, restore_if_minimized(), SUBCLASS_ID

### Community 76 - "window_proc"
Cohesion: 0.46
Nodes (4): forward(), own(), raise_and_announce(), window_proc()

### Community 77 - "SceneLyrics.svelte"
Cohesion: 0.18
Nodes (12): Props, current, { lines, index, media }, next, playing, Props, words, Props (+4 more)

### Community 78 - "start_commands.rs"
Cohesion: 0.40
Nodes (7): Anchor, GAP, hide_popups(), placement(), power_action(), START, toggle_start_menu()

### Community 79 - "bluetooth.rs"
Cohesion: 0.20
Nodes (6): BtDevice, device(), devices(), is_connected(), merge(), verbundene_zuerst_doppelte_und_namenlose_weg()

### Community 80 - "ytLyrics.test.ts"
Cohesion: 0.21
Nodes (6): findAll(), lrcTime(), readTimedLyrics(), sourceText(), ReadResult, YtLyrics

### Community 81 - "bubble.ts"
Cohesion: 0.19
Nodes (13): bubble(), BUBBLE_IN_MS, bubblesOff(), morphSize(), placeBody(), spring(), GlassShapeOptions, keyframes() (+5 more)

### Community 82 - "paint.rs"
Cohesion: 0.17
Nodes (10): Small, frame_arrived(), hide(), render_loop(), Wanted, Area, paint_window(), Surfaces (+2 more)

### Community 83 - "queue.test.ts"
Cohesion: 0.33
Nodes (7): toItem(), upcoming(), data(), Entry, entry(), Item, runs()

### Community 84 - "reportError"
Cohesion: 0.08
Nodes (26): activateApp(), getDockState(), getTimer(), mediaControl(), onTimerChanged(), onTrayChanged(), openSearchResult(), reportError() (+18 more)

### Community 85 - "merge.rs"
Cohesion: 0.33
Nodes (14): Blob, blob(), bounds(), combine(), Field, getrennter_hals_laesst_luft(), grenzen_umfassen_den_hals(), Neck (+6 more)

### Community 87 - "types.ts"
Cohesion: 0.08
Nodes (26): describeWindows(), showThumbnails(), { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }, Props, { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }, left, Props, { item, icon, anchorX, element = $bindable(), onlayout, onfocus, onclosewindow, onpointerenter, onpointerleave } (+18 more)

### Community 89 - "taskbar.rs"
Cohesion: 0.11
Nodes (13): default_work_area(), EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, is_autohide(), OWN_TRAY_TITLE, primary_monitor(), REPLACING (+5 more)

### Community 90 - "render.rs"
Cohesion: 0.25
Nodes (14): abstand_innen_negativ_aussen_positiv(), ausserhalb_durchsichtig(), Backdrop, bounds(), box_pass(), distance(), grenzen_der_formen(), Look (+6 more)

### Community 91 - "glassShape"
Cohesion: 0.36
Nodes (7): setGlassShape(), glassShape(), onFocus(), onVisibility(), pop(), follow(), send()

### Community 92 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 93 - "SceneVideos.svelte"
Cohesion: 0.26
Nodes (10): { media, videoId, nextVideoId, onshowing }, plan, preloadFor, EMPTY_PLAN, other(), planSlots(), PRELOAD_LEAD_MS, preloadDelay() (+2 more)

### Community 95 - "neckFlow.ts"
Cohesion: 0.29
Nodes (10): MergeScene, absorb(), BREAK_TIME, clamp(), NeckState, neckState(), reachAt(), smooth() (+2 more)

### Community 97 - "createDockPanels"
Cohesion: 0.13
Nodes (7): onOutsideClick(), watchOutsideClicks(), ControlView, createDockPanels(), toggle(), Options, PanelName

### Community 98 - "shortcut.rs"
Cohesion: 0.21
Nodes (4): ersetzt_bekannte_variablen_und_laesst_den_rest(), expand_env(), from_wide(), icon_source()

### Community 99 - "to_wide"
Cohesion: 0.28
Nodes (8): launch(), open_uri(), show_in_folder(), extract(), extract_at(), launch_new(), show_in_folder(), to_wide()

### Community 100 - "settings_window.rs"
Cohesion: 0.29
Nodes (6): AppSettings, close_settings_window(), get_app_settings(), open_settings_window(), set_app_setting(), SETTINGS_LABEL

### Community 102 - "queue.rs"
Cohesion: 0.18
Nodes (13): APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS, only_youtube_images_over_https() (+5 more)

### Community 103 - "logging.rs"
Cohesion: 0.17
Nodes (3): KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin()

### Community 104 - "AppState"
Cohesion: 0.23
Nodes (14): activate_app(), get_dock_state(), get_icon(), get_lyrics(), get_lyrics_offsets(), get_lyrics_visible(), get_music_video_enabled(), quit_app() (+6 more)

### Community 106 - "neck_glass.rs"
Cohesion: 0.36
Nodes (8): NeckScene, panel_area(), panel_flaeche_endet_am_balken(), rechnet_mit_skalierung_und_versatz(), scene(), SceneBlob, SceneBox, to_px()

### Community 107 - "PanelNeck.svelte"
Cohesion: 0.18
Nodes (15): BUBBLE_OUT_MS, animate(), clear(), frame(), footMask(), measureRim(), { panels }, Rim (+7 more)

### Community 108 - "panel_glass.rs"
Cohesion: 0.13
Nodes (15): is_real(), configure(), create(), destroy(), ENABLED, label_for(), namen_der_panel_glaeser(), PxRect (+7 more)

### Community 109 - "coverColor.ts"
Cohesion: 0.16
Nodes (8): pick(), vitest, accentFromImage(), accentFromPixels(), luminance(), MIN_TEXT_LUMINANCE, readable(), Input

### Community 110 - "YoutubeLyrics"
Cohesion: 0.38
Nodes (5): youtube_lyrics(), pick(), youtube_plain_text_fills_gaps_but_never_beats_timestamps(), youtube_timestamps_win_over_lrclib(), YoutubeLyrics

### Community 111 - "accept"
Cohesion: 0.36
Nodes (7): accept(), handle_text(), Notify, serve(), start(), store_youtube_lyrics(), update()

### Community 112 - "audio_sessions.rs"
Cohesion: 0.40
Nodes (10): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+2 more)

### Community 113 - "apply"
Cohesion: 0.42
Nodes (8): apply(), explorer_tray(), hide(), is_own_tray(), is_replacing(), on_window_shown(), secondary_trays(), tray_window()

### Community 115 - "paths.rs"
Cohesion: 0.39
Nodes (6): logs_dir(), normalize(), prisma_dir(), same_path(), same_path_ignores_case_and_slashes(), settings_file()

### Community 116 - "TrayIcon"
Cohesion: 0.27
Nodes (7): IconKey, Guid, Owner, TrayIcon, exe_of(), items(), owner_of()

## Knowledge Gaps
- **28 isolated node(s):** `Gone`, `Lyrics`, `Queue`, `State`, `Extension` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 879 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `coverColor.ts` to `MusicVideo.svelte`, `createDockMotion`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `MiniPlayer.svelte`, `glassMerge.ts`, `nowPlaying.svelte.ts`, `ThemeSettings.svelte`, `TimerAlert.svelte`, `SceneClock.svelte`, `CalendarView.svelte`, `morph.ts`, `StartMenu.svelte`, `videoMatch.js`, `SceneLyrics.svelte`, `ytLyrics.test.ts`, `bubble.ts`, `queue.test.ts`, `types.ts`, `sceneIntro.ts`, `SceneVideos.svelte`, `neckFlow.ts`, `createGlassFollow`, `PanelNeck.svelte`?**
  _High betweenness centrality (0.017) - this node is a cross-community bridge._
- **What connects `Gone`, `Lyrics`, `Queue` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05092276144907724 - nodes in this community are weakly interconnected._
- **Why does `reportError()` connect `reportError` to `SettingsWindow.svelte`, `StartMenu.svelte`, `svelte`, `ThemeSettings.svelte`, `createDockPanels`, `nowPlaying.svelte.ts`, `WifiList.svelte`, `SceneClock.svelte`, `Dock.svelte`, `MusicScene.svelte`, `api.ts`, `bubble.ts`, `MiniPlayer.svelte`, `ControlCenter.svelte`, `types.ts`, `content.js`, `glassShape`?**
  _High betweenness centrality (0.017) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `Prisma` connect `content.js` to `morph.ts`?**
  _High betweenness centrality (0.010) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1140819964349376 - nodes in this community are weakly interconnected._