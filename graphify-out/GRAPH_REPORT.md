# Graph Report - Prisma  (2026-12-20)

## Corpus Check
- 220 files · ~101,527 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 2576 nodes · 5222 edges · 126 communities (111 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 149 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `30cf6a44`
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
- controlState.svelte.ts
- lyrics.rs
- control_commands.rs
- search_window.rs
- Projektplan: Prisma – eigenes Glas-Dock für Windows
- tray_data.rs
- tray_host.rs
- window_glass.rs
- tauri.conf.json
- manifest.json
- glassMerge.ts
- SettingsWindow.svelte
- app_info.rs
- ControlCenter.svelte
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
- SearchPanel.svelte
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
- ytLyrics.js
- bubble.ts
- start
- queue.test.ts
- createTimerState
- merge.rs
- hashmap
- DockPanels.svelte
- StartMenu.svelte
- taskbar.rs
- render.rs
- glassShape
- sceneIntro.ts
- SceneVideos.svelte
- createPreviewHover
- neckFlow.ts
- lib.rs
- createDockPanels
- shortcut.rs
- search.test.ts
- settings_window.rs
- PCWSTR
- results.ts
- logging.rs
- AppState
- createGlassFollow
- neck_glass.rs
- PanelNeck.svelte
- panel_glass.rs
- vitest
- YoutubeLyrics
- appbar_data
- audio_sessions.rs
- apply
- screens.rs
- VolumeSlider.svelte
- TrayIcon
- calculate
- units.ts
- restore
- TimerAlert.svelte
- Incoming
- startMenu.test.ts
- IconKey
- Capture
- GlassFollow

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 63 edges
2. `vitest` - 35 edges
3. `AppState` - 28 edges
4. `svelte` - 20 edges
5. `logged()` - 18 edges
6. `createNowPlaying()` - 17 edges
7. `to_wide()` - 17 edges
8. `bubble()` - 16 edges
9. `Aufbau des Docks` - 15 edges
10. `createTimerState()` - 15 edges

## Surprising Connections (you probably didn't know these)
- `Aufbau des Docks` --references--> `onPointerMove()`  [INFERRED]
  CLAUDE.md → src/lib/components/Dock.svelte
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Aufbau des Docks` --references--> `bubblesOff()`  [INFERRED]
  CLAUDE.md → src/lib/bubble.ts
- `Aufbau des Docks` --references--> `clear()`  [INFERRED]
  CLAUDE.md → src/lib/components/PanelNeck.svelte
- `Aufbau des Docks` --references--> `trackMorph()`  [INFERRED]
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

## Communities (126 total, 15 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.06
Nodes (50): DeviceCallback, get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME, data_url(), data_url_keeps_image_types_and_defaults_to_jpeg() (+42 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.10
Nodes (23): BarRect, DOCK_HEIGHT, DOCK_LABEL, forward_appbar_messages(), GLASS_LABEL, glass_window(), LAST_LAYOUT, LAST_REGION (+15 more)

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
Cohesion: 0.24
Nodes (7): createDockMotion(), kick(), loop(), DockMotionOptions, MotionFrame, stepStrength(), setup()

### Community 7 - "package.json"
Cohesion: 0.06
Nodes (36): dependencies, @tauri-apps/plugin-log@^2.10.2, description, devDependencies, svelte@^5.56.3, svelte-check@^4.6.0, @sveltejs/adapter-static@^3.0.10, @sveltejs/kit@^2.65.1 (+28 more)

### Community 8 - "guard.rs"
Cohesion: 0.07
Nodes (14): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, guard_log(), MAX_RESTARTS, restore_taskbar(), run_guard() (+6 more)

### Community 9 - "search_index.rs"
Cohesion: 0.06
Nodes (27): all(), apps(), dedupe(), deinstallieren_und_hilfe_werden_ausgeblendet(), doppelte_apps_nach_name_und_dateien_nach_pfad(), entry(), FILE_ATTRIBUTE_HIDDEN, file_name() (+19 more)

### Community 10 - "mod.rs"
Cohesion: 0.10
Nodes (24): NEXT_ID, ACTIVE, BAR_RADIUS, configure(), GAP_MS, gap_ms(), glaeser_aller_docks_und_popups(), handles() (+16 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.12
Nodes (13): check_now(), covered_monitor(), covers(), fullscreen_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.08
Nodes (16): activate(), Activation, Focused, Launched, Minimized, bring_to_front(), close_all(), launch() (+8 more)

### Community 13 - "bridge.rs"
Cohesion: 0.08
Nodes (23): accept(), active_track(), check_origin(), CLIENTS, handle_text(), is_allowed_origin(), Latest, LATEST (+15 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (57): onDockReset(), onTimerDone(), setDockLayout(), BUBBLE_FOLLOW_MS, control, extraOf(), glassFollow, groupDividerShift (+49 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.07
Nodes (26): APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS, only_youtube_images_over_https() (+18 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.08
Nodes (23): Bekannte Grenzen, isMainDock(), onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active (+15 more)

### Community 17 - "api.ts"
Cohesion: 0.04
Nodes (62): activateApp(), AppSettings, AudioLevels, describeWindows(), getDockState(), getMasterVolume(), getNetworkState(), getQueue() (+54 more)

### Community 18 - "appbar.rs"
Cohesion: 0.09
Nodes (8): APP, APPBAR_HWND, CALLBACK_MSG, DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT, handle_message(), HIDDEN_MONITORS

### Community 19 - "window_tracker.rs"
Cohesion: 0.10
Nodes (12): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, on_event(), run(), RunningApp, RunningState, SharedRunning (+4 more)

### Community 20 - "settings.rs"
Cohesion: 0.14
Nodes (11): app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp, save(), save_and_load_roundtrip() (+3 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.07
Nodes (37): mediaSeek(), { now }, offsetLabel, lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, progress, Props (+29 more)

### Community 22 - "controlState.svelte.ts"
Cohesion: 0.13
Nodes (14): lit, { network, size = 18 }, { control, view, onview }, net, netDetail, netTitle, View, { control, open, ontoggle, onvolume } (+6 more)

### Community 23 - "lyrics.rs"
Cohesion: 0.14
Nodes (19): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+11 more)

### Community 24 - "control_commands.rs"
Cohesion: 0.12
Nodes (14): blocking(), bluetooth_devices(), bluetooth_pair(), get_app_volumes(), get_master_volume(), get_network_state(), set_app_volume(), set_master_volume() (+6 more)

### Community 25 - "search_window.rs"
Cohesion: 0.22
Nodes (4): create(), HOTKEY_ID, start_hotkey(), toggle()

### Community 26 - "Projektplan: Prisma – eigenes Glas-Dock für Windows"
Cohesion: 0.12
Nodes (15): Aktueller Stand, Befehle, Code-Regeln, Ordnerstruktur, Prisma, Technik, Architektur, Eigene Feature-Ideen (+7 more)

### Community 27 - "tray_data.rs"
Cohesion: 0.13
Nodes (24): apply(), data(), guid_ist_der_schluessel_wenn_gesetzt(), hinzufuegen_aendern_verstecken_loeschen(), liest_nachricht_und_prueft_die_signatur(), NIF_GUID, NIF_ICON, NIF_MESSAGE (+16 more)

### Community 28 - "tray_host.rs"
Cohesion: 0.08
Nodes (9): BROADCASTING, CHANGED, COPYDATA_TRAY, FORWARD_TIMEOUT_MS, OWN, run(), start(), TASKBAR_CREATED (+1 more)

### Community 29 - "window_glass.rs"
Cohesion: 0.17
Nodes (18): apply(), apply_acrylic(), create_for_popup(), current_theme(), ENABLED, glass_label(), glass_labels(), hide() (+10 more)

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
Cohesion: 0.09
Nodes (21): @tauri-apps/api@^2, @tauri-apps/api, closeSettingsWindow(), getAppSettings(), setAppSetting(), close(), lyricsShown, musicMode (+13 more)

### Community 34 - "app_info.rs"
Cohesion: 0.26
Nodes (7): display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query(), to_wide()

### Community 35 - "ControlCenter.svelte"
Cohesion: 0.12
Nodes (14): getAppVolumes(), setAppVolume(), apps, appVolume(), { control, timer, request, right, element = $bindable(), onlayout }, icons, senders, setApp() (+6 more)

### Community 36 - "ThemeSettings.svelte"
Cohesion: 0.10
Nodes (26): getTheme(), onThemeChanged(), setTheme(), active, change(), CORNERS, send, theme (+18 more)

### Community 37 - "audio_volume.rs"
Cohesion: 0.18
Nodes (10): apps(), default_device(), endpoint_volume(), ensure_com(), enumerator(), master(), MasterVolume, sessions() (+2 more)

### Community 38 - "TimerAlert.svelte"
Cohesion: 0.13
Nodes (17): Props, Props, progress, { timer, onclick }, minutes, progress, shown, { timer } (+9 more)

### Community 39 - "tray_click.rs"
Cohesion: 0.12
Nodes (3): click(), NIN_SELECT, notify_changed()

### Community 40 - "popup_window.rs"
Cohesion: 0.23
Nodes (14): create(), hide(), just_hidden(), LAST_HIDE, Placement, AboveAt, Center, Popup (+6 more)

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
Cohesion: 0.08
Nodes (3): FORMAT, LEVEL, Textures

### Community 45 - "SceneClock.svelte"
Cohesion: 0.07
Nodes (45): APP_CLIENT, connect(), findAll(), findMusicVideo(), joinRuns(), loadLyrics(), lookUpExtras(), lookUpNextVideo() (+37 more)

### Community 46 - "commands.rs"
Cohesion: 0.14
Nodes (18): close_window(), describe_windows(), focus_window(), get_queue(), hide_video_later(), logged(), LYRICS_OFFSETS_EVENT, LYRICS_VISIBLE_EVENT (+10 more)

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
Cohesion: 0.19
Nodes (18): set_fullscreen_monitors(), CHANGES, create_secondary(), Dock, dock_label(), DOCKS, docks(), fensternamen_passen_zusammen() (+10 more)

### Community 63 - "timer.rs"
Cohesion: 0.16
Nodes (16): YT_LYRICS_ARRIVED, change(), emit(), get_timer(), grenzen(), laeuft_ab_und_ist_dann_weg(), laeuft_pausiert_und_laeuft_weiter(), MAX_MS (+8 more)

### Community 64 - "morph.ts"
Cohesion: 0.20
Nodes (21): Aufbau des Docks, clamp01(), clippedShape(), DONE(), jelly(), lerp(), liftAt(), morphCss() (+13 more)

### Community 65 - "monitors.rs"
Cohesion: 0.19
Nodes (11): all(), collect(), hauptbildschirm_zuerst_dann_von_links(), monitor(), order(), platz_unten_freihalten(), PRIMARY_FLAG, rect() (+3 more)

### Community 66 - "SearchPanel.svelte"
Cohesion: 0.17
Nodes (14): hidePopups(), onSearchOpened(), searchWeb(), close(), entries, onkeydown(), query, results (+6 more)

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
Cohesion: 0.09
Nodes (10): APP, dock_at(), DOCK_WINDOWS, on_mouse(), OUTSIDE_CLICK_EVENT, remember_docks(), run(), set_watching() (+2 more)

### Community 71 - "TrayOverflow.svelte"
Cohesion: 0.18
Nodes (12): { tray, item, size = 26, onclicked }, hidden, pinned, { tray, open, ontoggle }, items, left, Props, { tray, centerX, element = $bindable(), onlayout, onclose } (+4 more)

### Community 72 - "WifiList.svelte"
Cohesion: 0.10
Nodes (21): svelte, wifiConnect(), wifiDisconnect(), wifiScan(), date, now, { onclick }, time (+13 more)

### Community 73 - "videoMatch.js"
Cohesion: 0.16
Nodes (9): artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo(), titleKeys(), Candidate (+1 more)

### Community 74 - "win32.rs"
Cohesion: 0.13
Nodes (6): is_top_level(), process_path(), to_raw(), top_level_windows(), uwp_app_pid(), window_info()

### Community 75 - "stay_visible.rs"
Cohesion: 0.11
Nodes (8): create(), keep_active_look(), make_tool_window(), on_main_thread(), keep_restored(), MSG_RESTORE, restore_if_minimized(), SUBCLASS_ID

### Community 76 - "window_proc"
Cohesion: 0.46
Nodes (4): forward(), own(), raise_and_announce(), window_proc()

### Community 77 - "SceneLyrics.svelte"
Cohesion: 0.22
Nodes (10): current, { lines, index, media }, next, playing, Props, words, LyricLine, LyricToken (+2 more)

### Community 78 - "start_commands.rs"
Cohesion: 0.47
Nodes (6): Anchor, GAP, hide_popups(), placement(), power_action(), toggle_start_menu()

### Community 79 - "bluetooth.rs"
Cohesion: 0.20
Nodes (6): BtDevice, device(), devices(), is_connected(), merge(), verbundene_zuerst_doppelte_und_namenlose_weg()

### Community 80 - "ytLyrics.js"
Cohesion: 0.70
Nodes (4): findAll(), lrcTime(), readTimedLyrics(), sourceText()

### Community 81 - "bubble.ts"
Cohesion: 0.18
Nodes (14): bubble(), BUBBLE_IN_MS, BUBBLE_OUT_MS, bubblesOff(), morphSize(), placeBody(), spring(), GlassShapeOptions (+6 more)

### Community 82 - "start"
Cohesion: 0.18
Nodes (10): create_device(), create_textures(), Gpu, read_small(), SendDevice, Small, start(), winrt_device() (+2 more)

### Community 83 - "queue.test.ts"
Cohesion: 0.33
Nodes (7): toItem(), upcoming(), data(), Entry, entry(), Item, runs()

### Community 84 - "createTimerState"
Cohesion: 0.24
Nodes (6): getTimer(), onTimerChanged(), timerAction(), createTimerState(), act(), sync()

### Community 85 - "merge.rs"
Cohesion: 0.33
Nodes (14): Blob, blob(), bounds(), combine(), Field, getrennter_hals_laesst_luft(), grenzen_umfassen_den_hals(), Neck (+6 more)

### Community 87 - "DockPanels.svelte"
Cohesion: 0.15
Nodes (14): { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }, Props, { panels, control, tray, now, musicMode, lyrics, menu, timer, onlayout }, Props, { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }, left, Props, Props (+6 more)

### Community 88 - "StartMenu.svelte"
Cohesion: 0.12
Nodes (14): getIcon(), onStartOpened(), openSearchResult(), loadIcons(), body, entries, groups, icon() (+6 more)

### Community 89 - "taskbar.rs"
Cohesion: 0.11
Nodes (7): EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, OWN_TRAY_TITLE, REPLACING, RESERVED_PX, RESHOW_COUNT

### Community 90 - "render.rs"
Cohesion: 0.14
Nodes (19): Wanted, Area, paint_window(), Surfaces, union(), abstand_innen_negativ_aussen_positiv(), ausserhalb_durchsichtig(), Backdrop (+11 more)

### Community 91 - "glassShape"
Cohesion: 0.36
Nodes (7): setGlassShape(), glassShape(), onFocus(), onVisibility(), pop(), follow(), send()

### Community 92 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 93 - "SceneVideos.svelte"
Cohesion: 0.23
Nodes (11): { media, videoId, nextVideoId, onshowing }, plan, preloadFor, Props, EMPTY_PLAN, other(), planSlots(), PRELOAD_LEAD_MS (+3 more)

### Community 94 - "createPreviewHover"
Cohesion: 0.23
Nodes (4): createPreviewHover(), later(), DEFAULT_PREVIEW_DELAYS, PreviewHoverOptions

### Community 95 - "neckFlow.ts"
Cohesion: 0.35
Nodes (9): absorb(), BREAK_TIME, clamp(), NeckState, neckState(), reachAt(), smooth(), bar (+1 more)

### Community 97 - "createDockPanels"
Cohesion: 0.13
Nodes (8): onOutsideClick(), watchOutsideClicks(), ControlView, createDockPanels(), toggle(), Options, PanelName, clippedRect()

### Community 98 - "shortcut.rs"
Cohesion: 0.21
Nodes (4): ersetzt_bekannte_variablen_und_laesst_den_rest(), expand_env(), from_wide(), icon_source()

### Community 99 - "search.test.ts"
Cohesion: 0.31
Nodes (8): formatNumber(), OPERATORS, Token, tokenize(), best(), normalize(), score(), buildResults()

### Community 100 - "settings_window.rs"
Cohesion: 0.26
Nodes (6): AppSettings, close_settings_window(), get_app_settings(), open_settings_window(), set_app_setting(), SETTINGS_LABEL

### Community 102 - "results.ts"
Cohesion: 0.31
Nodes (6): icons, list, { results, selected = $bindable(0) }, MAX_APPS, MAX_FILES, SearchResult

### Community 103 - "logging.rs"
Cohesion: 0.13
Nodes (9): KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin(), logs_dir(), normalize(), prisma_dir(), same_path(), same_path_ignores_case_and_slashes() (+1 more)

### Community 104 - "AppState"
Cohesion: 0.16
Nodes (16): activate_app(), DockState, get_dock_state(), get_icon(), get_lyrics(), get_lyrics_offsets(), get_lyrics_visible(), get_music_video_enabled() (+8 more)

### Community 106 - "neck_glass.rs"
Cohesion: 0.36
Nodes (8): NeckScene, panel_area(), panel_flaeche_endet_am_balken(), rechnet_mit_skalierung_und_versatz(), scene(), SceneBlob, SceneBox, to_px()

### Community 107 - "PanelNeck.svelte"
Cohesion: 0.20
Nodes (14): animate(), clear(), frame(), footMask(), measureRim(), { panels }, Rim, setMask() (+6 more)

### Community 108 - "panel_glass.rs"
Cohesion: 0.10
Nodes (13): configure(), create(), destroy(), ENABLED, label_for(), namen_der_panel_glaeser(), PxRect, RADIUS (+5 more)

### Community 109 - "vitest"
Cohesion: 0.08
Nodes (22): pick(), vitest, getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset() (+14 more)

### Community 110 - "YoutubeLyrics"
Cohesion: 0.38
Nodes (6): store_youtube_lyrics(), youtube_lyrics(), pick(), youtube_plain_text_fills_gaps_but_never_beats_timestamps(), youtube_timestamps_win_over_lrclib(), YoutubeLyrics

### Community 111 - "appbar_data"
Cohesion: 0.36
Nodes (6): appbar_data(), current(), is_registered(), register(), remove(), reserve()

### Community 112 - "audio_sessions.rs"
Cohesion: 0.40
Nodes (10): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+2 more)

### Community 113 - "apply"
Cohesion: 0.42
Nodes (8): apply(), explorer_tray(), hide(), is_own_tray(), is_replacing(), on_window_shown(), secondary_trays(), tray_window()

### Community 114 - "screens.rs"
Cohesion: 0.39
Nodes (4): CaptureHandle, CAPTURES, origin(), sync()

### Community 115 - "VolumeSlider.svelte"
Cohesion: 0.29
Nodes (6): dragging, oninput(), Props, send, shown, { value, label, disabled = false, onchange }

### Community 116 - "TrayIcon"
Cohesion: 0.38
Nodes (5): TrayIcon, exe_of(), ICONS, items(), owner_of()

### Community 117 - "calculate"
Cohesion: 0.64
Nodes (8): calculate(), peek(), power(), primary(), product(), sum(), take(), unary()

### Community 118 - "units.ts"
Cohesion: 0.32
Nodes (6): Conversion, convert(), fromCelsius(), toCelsius(), Unit, UNITS

### Community 119 - "restore"
Cohesion: 0.52
Nodes (6): default_work_area(), is_autohide(), primary_monitor(), restore(), restore_secondary(), set_work_area()

### Community 121 - "Incoming"
Cohesion: 0.33
Nodes (5): Incoming, Gone, Lyrics, Queue, State

### Community 122 - "startMenu.test.ts"
Cohesion: 0.70
Nodes (3): groupByLetter(), LetterGroup, letterOf()

### Community 123 - "IconKey"
Cohesion: 0.50
Nodes (3): IconKey, Guid, Owner

## Knowledge Gaps
- **28 isolated node(s):** `Gone`, `Lyrics`, `Queue`, `State`, `Extension` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 879 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `MusicVideo.svelte`, `createDockMotion`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `MiniPlayer.svelte`, `glassMerge.ts`, `ControlCenter.svelte`, `ThemeSettings.svelte`, `TimerAlert.svelte`, `SceneClock.svelte`, `CalendarView.svelte`, `morph.ts`, `videoMatch.js`, `SceneLyrics.svelte`, `bubble.ts`, `queue.test.ts`, `DockPanels.svelte`, `sceneIntro.ts`, `SceneVideos.svelte`, `createPreviewHover`, `neckFlow.ts`, `search.test.ts`, `createGlassFollow`, `PanelNeck.svelte`, `startMenu.test.ts`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._
- **What connects `Gone`, `Lyrics`, `Queue` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.056338028169014086 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `WifiList.svelte` to `MusicVideo.svelte`, `SearchPanel.svelte`, `ControlCenter.svelte`, `svelte`, `package.json`, `SceneClock.svelte`, `Dock.svelte`, `SceneLyrics.svelte`, `MusicScene.svelte`, `api.ts`, `MiniPlayer.svelte`, `controlState.svelte.ts`, `StartMenu.svelte`, `TimerAlert.svelte`, `SceneVideos.svelte`?**
  _High betweenness centrality (0.012) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `reportError()` connect `api.ts` to `SettingsWindow.svelte`, `SearchPanel.svelte`, `ControlCenter.svelte`, `svelte`, `ThemeSettings.svelte`, `createDockPanels`, `WifiList.svelte`, `SceneClock.svelte`, `Dock.svelte`, `vitest`, `MusicScene.svelte`, `bubble.ts`, `createTimerState`, `MiniPlayer.svelte`, `StartMenu.svelte`, `Projektplan: Prisma – eigenes Glas-Dock für Windows`, `glassShape`?**
  _High betweenness centrality (0.012) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10158730158730159 - nodes in this community are weakly interconnected._