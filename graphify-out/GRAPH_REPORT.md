# Graph Report - Prisma  (2026-12-20)

## Corpus Check
- 220 files · ~102,381 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 2578 nodes · 5232 edges · 119 communities (105 shown, 14 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 149 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `368935b3`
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
- tray_promotion.rs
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
- start
- queue.test.ts
- media_info.rs
- merge.rs
- hashmap
- types.ts
- StartMenu.svelte
- paint.rs
- render.rs
- glassShape
- sceneIntro.ts
- SceneVideos.svelte
- createPreviewHover
- neckFlow.ts
- lib.rs
- createDockPanels
- shortcut.rs
- results.ts
- settings_window.rs
- coverColor.ts
- vitest
- logging.rs
- hashmap
- createGlassFollow
- neck_glass.rs
- PanelNeck.svelte
- panel_glass.rs
- nowPlaying.svelte.ts
- YoutubeLyrics
- power.rs
- audio_sessions.rs
- accept
- screens.rs
- watch_outside_clicks
- get_queue
- Incoming
- Capture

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
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Aufbau des Docks` --references--> `onPointerMove()`  [INFERRED]
  CLAUDE.md → src/lib/components/Dock.svelte
- `Bekannte Grenzen` --references--> `seekTo()`  [INFERRED]
  CLAUDE.md → src/lib/components/MiniPlayer.svelte
- `Aufbau des Docks` --references--> `bubblesOff()`  [INFERRED]
  CLAUDE.md → src/lib/bubble.ts
- `Aufbau des Docks` --references--> `hide()`  [INFERRED]
  CLAUDE.md → src/lib/components/MusicScene.svelte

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

## Communities (119 total, 14 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.12
Nodes (21): DeviceCallback, get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME, LAST, EXTENSION_SOURCE (+13 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.09
Nodes (25): BarRect, DOCK_HEIGHT, DOCK_LABEL, forward_appbar_messages(), GLASS_LABEL, glass_window(), LAST_LAYOUT, LAST_REGION (+17 more)

### Community 3 - "icons.rs"
Cohesion: 0.06
Nodes (12): Surface, bitmap_to_rgba(), encode_png(), explorer_icon_is_a_png(), extract(), extract_at(), hicon_data_url(), icon_data_url() (+4 more)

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
Cohesion: 0.09
Nodes (13): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, guard_log(), MAX_RESTARTS, restore_taskbar(), run_guard() (+5 more)

### Community 9 - "search_index.rs"
Cohesion: 0.13
Nodes (18): all(), apps(), dedupe(), deinstallieren_und_hilfe_werden_ausgeblendet(), doppelte_apps_nach_name_und_dateien_nach_pfad(), entry(), FILE_ATTRIBUTE_HIDDEN, file_name() (+10 more)

### Community 10 - "mod.rs"
Cohesion: 0.09
Nodes (20): NEXT_ID, YT_LYRICS_ARRIVED, ACTIVE, BAR_RADIUS, configure(), GAP_MS, gap_ms(), glaeser_aller_docks_und_popups() (+12 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.14
Nodes (13): check_now(), covered_monitor(), covers(), fullscreen_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.08
Nodes (15): activate(), Activation, Focused, Launched, Minimized, bring_to_front(), close_all(), launch() (+7 more)

### Community 13 - "bridge.rs"
Cohesion: 0.09
Nodes (18): active_track(), check_origin(), CLIENTS, is_allowed_origin(), Latest, LATEST, MAX_CLIENTS, MAX_MESSAGE_BYTES (+10 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (58): onDockReset(), onRunningAppsChanged(), onTimerDone(), setDockLayout(), BUBBLE_FOLLOW_MS, control, extraOf(), glassFollow (+50 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.11
Nodes (12): css_rect_is_scaled_to_physical_pixels(), describe(), DEST, hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.09
Nodes (21): onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active, gameMode, hide() (+13 more)

### Community 17 - "api.ts"
Cohesion: 0.04
Nodes (51): activateApp(), AppSettings, AudioLevels, getDockState(), getMasterVolume(), getNetworkState(), getQueue(), getTimer() (+43 more)

### Community 18 - "taskbar.rs"
Cohesion: 0.05
Nodes (35): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+27 more)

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
Cohesion: 0.06
Nodes (33): getAppVolumes(), setAppVolume(), apps, appVolume(), { control, timer, request, right, element = $bindable(), onlayout }, icons, Props, senders (+25 more)

### Community 23 - "lyrics.rs"
Cohesion: 0.15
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
Cohesion: 0.11
Nodes (27): apply(), data(), guid_ist_der_schluessel_wenn_gesetzt(), hinzufuegen_aendern_verstecken_loeschen(), IconKey, Guid, Owner, liest_nachricht_und_prueft_die_signatur() (+19 more)

### Community 28 - "tray_host.rs"
Cohesion: 0.08
Nodes (14): TrayIcon, BROADCASTING, CHANGED, COPYDATA_TRAY, exe_of(), FORWARD_TIMEOUT_MS, ICONS, items() (+6 more)

### Community 29 - "window_glass.rs"
Cohesion: 0.14
Nodes (15): apply(), apply_acrylic(), create_for_popup(), current_theme(), ENABLED, glass_label(), glass_labels(), namen_der_fenster_glaeser() (+7 more)

### Community 30 - "tauri.conf.json"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 31 - "manifest.json"
Cohesion: 0.12
Nodes (16): background, scripts, browser_specific_settings, gecko, content_scripts, required, description, data_collection_permissions (+8 more)

### Community 32 - "glassMerge.ts"
Cohesion: 0.11
Nodes (18): Blob, blobDistance(), boxDistance(), EMPTY, join(), key(), next(), march() (+10 more)

### Community 33 - "SettingsWindow.svelte"
Cohesion: 0.09
Nodes (21): @tauri-apps/api@^2, @tauri-apps/api, closeSettingsWindow(), getAppSettings(), setAppSetting(), close(), lyricsShown, musicMode (+13 more)

### Community 34 - "app_info.rs"
Cohesion: 0.26
Nodes (6): display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query()

### Community 35 - "tray_promotion.rs"
Cohesion: 0.11
Nodes (11): open_uri(), angeheftet_nur_wenn_ein_eintrag_es_sagt(), Entry, expand_folder(), is_promoted(), KEY, loest_ordner_guid_auf(), read() (+3 more)

### Community 36 - "ThemeSettings.svelte"
Cohesion: 0.10
Nodes (26): getTheme(), onThemeChanged(), setTheme(), active, change(), CORNERS, send, theme (+18 more)

### Community 37 - "audio_volume.rs"
Cohesion: 0.16
Nodes (10): apps(), default_device(), endpoint_volume(), ensure_com(), enumerator(), master(), MasterVolume, sessions() (+2 more)

### Community 38 - "TimerAlert.svelte"
Cohesion: 0.13
Nodes (17): Props, { timer, durationMs, element = $bindable(), onlayout, onclose }, progress, { timer, onclick }, minutes, progress, shown, { timer } (+9 more)

### Community 39 - "tray_click.rs"
Cohesion: 0.12
Nodes (3): click(), NIN_SELECT, notify_changed()

### Community 40 - "popup_window.rs"
Cohesion: 0.18
Nodes (13): create(), hide(), just_hidden(), LAST_HIDE, Placement, AboveAt, Center, Popup (+5 more)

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
Cohesion: 0.12
Nodes (20): box, date, height, mapUrl, now, pull, time, vb (+12 more)

### Community 46 - "commands.rs"
Cohesion: 0.12
Nodes (31): activate_app(), close_window(), describe_windows(), DockState, focus_window(), get_dock_state(), get_icon(), get_lyrics() (+23 more)

### Community 47 - "queue.rs"
Cohesion: 0.17
Nodes (14): APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS, only_youtube_images_over_https() (+6 more)

### Community 48 - "glass_theme.rs"
Cohesion: 0.14
Nodes (5): apply(), apply_label(), apply_to(), set_corners(), set_opacity()

### Community 49 - "theme.rs"
Cohesion: 0.11
Nodes (15): bringt_kaputte_werte_in_ordnung(), clamp01(), Corners, Round, Small, Square, get_theme(), GlassVariant (+7 more)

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
Cohesion: 0.20
Nodes (17): set_fullscreen_monitors(), CHANGES, create_secondary(), Dock, dock_label(), DOCKS, docks(), fensternamen_passen_zusammen() (+9 more)

### Community 63 - "timer.rs"
Cohesion: 0.18
Nodes (15): change(), emit(), get_timer(), grenzen(), laeuft_ab_und_ist_dann_weg(), laeuft_pausiert_und_laeuft_weiter(), MAX_MS, MIN (+7 more)

### Community 64 - "morph.ts"
Cohesion: 0.20
Nodes (21): Aufbau des Docks, clamp01(), clippedShape(), DONE(), jelly(), lerp(), liftAt(), morphCss() (+13 more)

### Community 65 - "monitors.rs"
Cohesion: 0.19
Nodes (12): all(), collect(), hauptbildschirm_zuerst_dann_von_links(), Monitor, monitor(), order(), platz_unten_freihalten(), PRIMARY_FLAG (+4 more)

### Community 66 - "media_merge.rs"
Cohesion: 0.26
Nodes (18): at(), broken_numbers_do_not_crash(), cover_of_another_song_is_not_used(), DRIFT_MS, ext(), extension_wins_and_borrows_the_matching_cover(), ExtensionTrack, is_significant() (+10 more)

### Community 67 - "svelte"
Cohesion: 0.08
Nodes (23): svelte, bluetoothDevices(), bluetoothPair(), openSettings(), { bluetoothOn }, busy, devices, load() (+15 more)

### Community 68 - "search_commands.rs"
Cohesion: 0.39
Nodes (6): kodiert_leerzeichen_umlaute_und_sonderzeichen(), open_search_result(), percent_encode(), search_entries(), search_web(), toggle_search()

### Community 69 - "audio_watch.rs"
Cohesion: 0.11
Nodes (7): DeviceCallback_Impl, emit(), MASTER_EVENT, run(), start(), VolumeCallback, VolumeCallback_Impl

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
Cohesion: 0.11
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
Cohesion: 0.18
Nodes (13): bubble(), BUBBLE_IN_MS, BUBBLE_OUT_MS, bubblesOff(), morphSize(), placeBody(), spring(), keyframes() (+5 more)

### Community 82 - "start"
Cohesion: 0.20
Nodes (9): create_device(), create_textures(), Gpu, read_small(), SendDevice, Small, start(), winrt_device() (+1 more)

### Community 83 - "queue.test.ts"
Cohesion: 0.33
Nodes (7): toItem(), upcoming(), data(), Entry, entry(), Item, runs()

### Community 84 - "media_info.rs"
Cohesion: 0.19
Nodes (11): data_url(), data_url_keeps_image_types_and_defaults_to_jpeg(), filetime_becomes_unix_time(), filetime_to_unix_ms(), is_not_ready(), MAX_COVER_BYTES, MediaInfo, read() (+3 more)

### Community 85 - "merge.rs"
Cohesion: 0.33
Nodes (14): Blob, blob(), bounds(), combine(), Field, getrennter_hals_laesst_luft(), grenzen_umfassen_den_hals(), Neck (+6 more)

### Community 87 - "types.ts"
Cohesion: 0.08
Nodes (32): describeWindows(), showThumbnails(), { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }, Props, { panels, control, tray, now, musicMode, lyrics, menu, timer, onlayout }, Props, { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }, left (+24 more)

### Community 88 - "StartMenu.svelte"
Cohesion: 0.06
Nodes (37): getIcon(), hidePopups(), onSearchOpened(), onStartOpened(), openSearchResult(), searchWeb(), loadIcons(), close() (+29 more)

### Community 89 - "paint.rs"
Cohesion: 0.24
Nodes (9): render_loop(), Wanted, Area, clear(), paint_window(), Surfaces, to_backdrop(), union() (+1 more)

### Community 90 - "render.rs"
Cohesion: 0.27
Nodes (13): abstand_innen_negativ_aussen_positiv(), ausserhalb_durchsichtig(), bounds(), box_pass(), distance(), grenzen_der_formen(), Look, paint() (+5 more)

### Community 91 - "glassShape"
Cohesion: 0.22
Nodes (12): onPopupHidden(), setGlassShape(), glassShape(), onFocus(), onVisibility(), pop(), follow(), popOnce() (+4 more)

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
Cohesion: 0.29
Nodes (10): MergeScene, absorb(), BREAK_TIME, clamp(), NeckState, neckState(), reachAt(), smooth() (+2 more)

### Community 96 - "lib.rs"
Cohesion: 0.14
Nodes (3): run(), MAX_OFFSET_MS, MAX_SONGS

### Community 97 - "createDockPanels"
Cohesion: 0.18
Nodes (4): onOutsideClick(), watchOutsideClicks(), createDockPanels(), toggle()

### Community 98 - "shortcut.rs"
Cohesion: 0.24
Nodes (4): ersetzt_bekannte_variablen_und_laesst_den_rest(), expand_env(), from_wide(), icon_source()

### Community 99 - "results.ts"
Cohesion: 0.14
Nodes (25): calculate(), peek(), power(), primary(), product(), sum(), take(), unary() (+17 more)

### Community 100 - "settings_window.rs"
Cohesion: 0.39
Nodes (6): AppSettings, close_settings_window(), get_app_settings(), open_settings_window(), set_app_setting(), SETTINGS_LABEL

### Community 101 - "coverColor.ts"
Cohesion: 0.33
Nodes (5): accentFromImage(), accentFromPixels(), luminance(), MIN_TEXT_LUMINANCE, readable()

### Community 102 - "vitest"
Cohesion: 0.29
Nodes (3): pick(), vitest, Input

### Community 103 - "logging.rs"
Cohesion: 0.13
Nodes (9): KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin(), logs_dir(), normalize(), prisma_dir(), same_path(), same_path_ignores_case_and_slashes() (+1 more)

### Community 106 - "neck_glass.rs"
Cohesion: 0.36
Nodes (8): NeckScene, panel_area(), panel_flaeche_endet_am_balken(), rechnet_mit_skalierung_und_versatz(), scene(), SceneBlob, SceneBox, to_px()

### Community 107 - "PanelNeck.svelte"
Cohesion: 0.22
Nodes (13): animate(), clear(), frame(), footMask(), measureRim(), { panels }, Rim, setMask() (+5 more)

### Community 108 - "panel_glass.rs"
Cohesion: 0.16
Nodes (15): is_real(), configure(), create(), destroy(), ENABLED, label_for(), namen_der_panel_glaeser(), PxRect (+7 more)

### Community 109 - "nowPlaying.svelte.ts"
Cohesion: 0.15
Nodes (19): getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset(), { now }, offsetLabel (+11 more)

### Community 110 - "YoutubeLyrics"
Cohesion: 0.38
Nodes (6): store_youtube_lyrics(), youtube_lyrics(), pick(), youtube_plain_text_fills_gaps_but_never_beats_timestamps(), youtube_timestamps_win_over_lrclib(), YoutubeLyrics

### Community 112 - "audio_sessions.rs"
Cohesion: 0.40
Nodes (10): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+2 more)

### Community 113 - "accept"
Cohesion: 0.53
Nodes (5): accept(), handle_text(), Notify, serve(), start()

### Community 114 - "screens.rs"
Cohesion: 0.39
Nodes (4): CaptureHandle, CAPTURES, origin(), sync()

### Community 121 - "Incoming"
Cohesion: 0.33
Nodes (5): Incoming, Gone, Lyrics, Queue, State

## Knowledge Gaps
- **28 isolated node(s):** `Center`, `AboveAt`, `Extension`, `Properties`, `Session` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 879 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `MusicVideo.svelte`, `createDockMotion`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `MiniPlayer.svelte`, `ControlCenter.svelte`, `glassMerge.ts`, `ThemeSettings.svelte`, `TimerAlert.svelte`, `SceneClock.svelte`, `CalendarView.svelte`, `morph.ts`, `videoMatch.js`, `SceneLyrics.svelte`, `ytLyrics.test.ts`, `bubble.ts`, `queue.test.ts`, `types.ts`, `StartMenu.svelte`, `sceneIntro.ts`, `SceneVideos.svelte`, `createPreviewHover`, `neckFlow.ts`, `results.ts`, `coverColor.ts`, `createGlassFollow`, `PanelNeck.svelte`, `nowPlaying.svelte.ts`?**
  _High betweenness centrality (0.023) - this node is a cross-community bridge._
- **What connects `Center`, `AboveAt`, `Extension` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11553030303030302 - nodes in this community are weakly interconnected._
- **Why does `reportError()` connect `api.ts` to `SettingsWindow.svelte`, `createDockPanels`, `svelte`, `ThemeSettings.svelte`, `WifiList.svelte`, `SceneClock.svelte`, `Dock.svelte`, `nowPlaying.svelte.ts`, `MusicScene.svelte`, `MiniPlayer.svelte`, `ControlCenter.svelte`, `types.ts`, `StartMenu.svelte`, `content.js`, `glassShape`?**
  _High betweenness centrality (0.015) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `svelte` to `MusicVideo.svelte`, `TimerAlert.svelte`, `package.json`, `WifiList.svelte`, `SceneClock.svelte`, `Dock.svelte`, `SceneLyrics.svelte`, `MusicScene.svelte`, `api.ts`, `MiniPlayer.svelte`, `ControlCenter.svelte`, `types.ts`, `StartMenu.svelte`, `SceneVideos.svelte`?**
  _High betweenness centrality (0.012) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08846153846153847 - nodes in this community are weakly interconnected._