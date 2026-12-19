# Graph Report - Prisma  (2026-12-20)

## Corpus Check
- 221 files · ~103,749 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 2616 nodes · 5318 edges · 117 communities (102 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 154 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `db485670`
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
- apps_folder.rs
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
- lyrics.rs
- glass_theme.rs
- theme.rs
- default.json
- calendar.ts
- Prisma – YT-Music-Brücke (Firefox)
- wifi.rs
- background.js
- ssr
- prisma
- docks.rs
- timer.rs
- morph.ts
- PreviewPanel.svelte
- tray_promotion.rs
- svelte
- search_commands.rs
- audio_volume.rs
- outside_click.rs
- TrayOverflow.svelte
- WifiList.svelte
- videoMatch.js
- dock_glass.rs
- SearchPanel.svelte
- MediaWidget.svelte
- start_commands.rs
- bluetooth.rs
- ytLyrics.test.ts
- .on_event
- VolumeSlider.svelte
- queue.test.ts
- createGlassFollow
- paint.rs
- hashmap
- types.ts
- StartMenu.svelte
- shortcut.rs
- PCWSTR
- glassShape
- sceneIntro.ts
- CalendarView.svelte
- createPreviewHover
- neckFlow.ts
- lib.rs
- createDockPanels
- audio_watch.rs
- results.ts
- settings_window.rs
- audio_sessions.rs
- vitest
- SearchResults.svelte
- hashmap
- calculate
- units.ts
- PanelNeck.svelte
- panel_glass.rs
- nowPlaying.svelte.ts
- YoutubeLyrics
- power.rs
- check_origin
- ToolTiles.svelte
- Corners
- watch_outside_clicks
- Incoming

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 63 edges
2. `vitest` - 35 edges
3. `AppState` - 28 edges
4. `svelte` - 20 edges
5. `to_wide()` - 19 edges
6. `bubble()` - 18 edges
7. `logged()` - 18 edges
8. `createNowPlaying()` - 17 edges
9. `Aufbau des Docks` - 16 edges
10. `createTimerState()` - 15 edges

## Surprising Connections (you probably didn't know these)
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Bekannte Grenzen` --references--> `seekTo()`  [INFERRED]
  CLAUDE.md → src/lib/components/MiniPlayer.svelte
- `Aufbau des Docks` --references--> `bubblesOff()`  [INFERRED]
  CLAUDE.md → src/lib/bubble.ts
- `Aufbau des Docks` --references--> `onPointerMove()`  [INFERRED]
  CLAUDE.md → src/lib/components/Dock.svelte
- `Aufbau des Docks` --references--> `hide()`  [INFERRED]
  CLAUDE.md → src/lib/components/MusicScene.svelte

## Import Cycles
- 1-file cycle: `src-tauri/src/search_commands.rs -> src-tauri/src/search_commands.rs`
- 1-file cycle: `src-tauri/src/hyperglass/mod.rs -> src-tauri/src/hyperglass/mod.rs`
- 1-file cycle: `src-tauri/src/shortcut.rs -> src-tauri/src/shortcut.rs`
- 2-file cycle: `src-tauri/src/dock_window.rs -> src-tauri/src/docks.rs -> src-tauri/src/dock_window.rs`
- 2-file cycle: `src-tauri/src/hyperglass/mod.rs -> src-tauri/src/hyperglass/render.rs -> src-tauri/src/hyperglass/mod.rs`
- 3-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/settings.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/paths.rs -> src-tauri/src/lib.rs`
- 4-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 4-file cycle: `src-tauri/src/app_info.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/app_info.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/win32.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 5-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/monitors.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/taskbar.rs -> src-tauri/src/monitors.rs -> src-tauri/src/lib.rs`

## Communities (117 total, 15 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.06
Nodes (49): get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME, data_url(), data_url_keeps_image_types_and_defaults_to_jpeg(), filetime_becomes_unix_time() (+41 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.11
Nodes (20): BarRect, DOCK_HEIGHT, forward_appbar_messages(), glass_window(), LAST_LAYOUT, LAST_REGION, Layout, MAGNIFY_ZONE (+12 more)

### Community 3 - "icons.rs"
Cohesion: 0.11
Nodes (14): bitmap_to_rgba(), encode_png(), explorer_icon_is_a_png(), extract(), extract_at(), hicon_data_url(), icon_data_url(), ICON_SIZE (+6 more)

### Community 4 - "wallpaper.rs"
Cohesion: 0.10
Nodes (12): attach_behind_icons(), BROWSER_ARGS, cover_primary_monitor(), create(), find_icons_host(), make_child_style(), raise_within_wallpaper(), refit() (+4 more)

### Community 5 - "audio_capture.rs"
Cohesion: 0.05
Nodes (48): DOCK_ENABLED, dock_wants(), feed(), GAME_MODE, LEVELS_EVENT, Message, Levels, Stop (+40 more)

### Community 6 - "createDockMotion"
Cohesion: 0.24
Nodes (7): createDockMotion(), kick(), loop(), DockMotionOptions, MotionFrame, stepStrength(), setup()

### Community 7 - "package.json"
Cohesion: 0.06
Nodes (38): dependencies, @tauri-apps/api@^2, @tauri-apps/plugin-log@^2.10.2, description, devDependencies, svelte@^5.56.3, svelte-check@^4.6.0, @sveltejs/adapter-static@^3.0.10 (+30 more)

### Community 8 - "guard.rs"
Cohesion: 0.09
Nodes (13): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, guard_log(), MAX_RESTARTS, restore_taskbar(), run_guard() (+5 more)

### Community 9 - "search_index.rs"
Cohesion: 0.11
Nodes (19): all(), apps(), dedupe(), deinstallieren_und_hilfe_werden_ausgeblendet(), doppelte_apps_nach_name_und_dateien_nach_pfad(), entry(), FILE_ATTRIBUTE_HIDDEN, file_name() (+11 more)

### Community 10 - "mod.rs"
Cohesion: 0.10
Nodes (20): NEXT_ID, ACTIVE, BAR_RADIUS, configure(), GAP_MS, gap_ms(), glaeser_aller_docks_und_popups(), handles() (+12 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.13
Nodes (13): check_now(), covered_monitor(), covers(), fullscreen_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.08
Nodes (16): activate(), Activation, Focused, Launched, Minimized, bring_to_front(), close_all(), launch() (+8 more)

### Community 13 - "bridge.rs"
Cohesion: 0.09
Nodes (20): accept(), active_track(), CLIENTS, handle_text(), Latest, LATEST, MAX_CLIENTS, MAX_MESSAGE_BYTES (+12 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (56): onDockReset(), onRunningAppsChanged(), onTimerDone(), setDockLayout(), control, extraOf(), glassFollow, groupDividerShift (+48 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.11
Nodes (12): css_rect_is_scaled_to_physical_pixels(), describe(), DEST, hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.09
Nodes (21): onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active, gameMode, hide() (+13 more)

### Community 17 - "api.ts"
Cohesion: 0.04
Nodes (54): activateApp(), AppSettings, AudioLevels, getDockState(), getMasterVolume(), getNetworkState(), getQueue(), getTimer() (+46 more)

### Community 18 - "taskbar.rs"
Cohesion: 0.05
Nodes (35): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+27 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.09
Nodes (6): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, RunningApp, RunningState, TRACKER_THREAD

### Community 20 - "settings.rs"
Cohesion: 0.05
Nodes (22): KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin(), MAX_OFFSET_MS, MAX_SONGS, logs_dir(), normalize(), prisma_dir() (+14 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.12
Nodes (18): mediaSeek(), clock, dragFraction, elapsed, fractionAt(), media, { now, musicMode, lyrics, element = $bindable(), onlayout, onclose }, onSeekDown() (+10 more)

### Community 22 - "ControlCenter.svelte"
Cohesion: 0.13
Nodes (12): getAppVolumes(), setAppVolume(), apps, appVolume(), { control, timer, request, right, element = $bindable(), onlayout }, icons, senders, setApp() (+4 more)

### Community 23 - "apps_folder.rs"
Cohesion: 0.11
Nodes (13): Apps, cached(), display_name(), FRESH, icon_data_url(), is_app_id(), list(), liste_und_icon_vom_echten_rechner() (+5 more)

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
Nodes (18): TrayIcon, BROADCASTING, CHANGED, COPYDATA_TRAY, exe_of(), forward(), FORWARD_TIMEOUT_MS, ICONS (+10 more)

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
Nodes (17): Blob, blobDistance(), boxDistance(), EMPTY, join(), key(), next(), march() (+9 more)

### Community 33 - "SettingsWindow.svelte"
Cohesion: 0.10
Nodes (18): closeSettingsWindow(), getAppSettings(), setAppSetting(), close(), lyricsShown, musicMode, needsRestart, set() (+10 more)

### Community 34 - "app_info.rs"
Cohesion: 0.26
Nodes (6): display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query()

### Community 36 - "ThemeSettings.svelte"
Cohesion: 0.09
Nodes (27): getTheme(), onThemeChanged(), setTheme(), { label, hint, checked, onchange }, active, change(), CORNERS, send (+19 more)

### Community 37 - "AppState"
Cohesion: 0.23
Nodes (14): activate_app(), get_dock_state(), get_icon(), get_lyrics(), get_lyrics_offsets(), get_lyrics_visible(), get_music_video_enabled(), quit_app() (+6 more)

### Community 38 - "TimerAlert.svelte"
Cohesion: 0.17
Nodes (14): Props, Props, { timer, durationMs, element = $bindable(), onlayout, onclose }, progress, { timer, onclick }, minutes, progress, shown (+6 more)

### Community 39 - "tray_click.rs"
Cohesion: 0.12
Nodes (3): click(), NIN_SELECT, notify_changed()

### Community 40 - "popup_window.rs"
Cohesion: 0.23
Nodes (12): create(), hide(), just_hidden(), LAST_HIDE, Placement, AboveAt, Center, Popup (+4 more)

### Community 41 - "window_filter.rs"
Cohesion: 0.32
Nodes (11): hidden_cloaked_untitled_and_own_windows_are_skipped(), is_app_window(), normal(), normal_window_counts(), SHELL_CLASSES, taskbar_is_skipped(), tool_windows_and_dialogs_are_skipped_unless_appwindow(), WindowInfo (+3 more)

### Community 42 - "compilerOptions"
Cohesion: 0.17
Nodes (11): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+3 more)

### Community 43 - "network.rs"
Cohesion: 0.15
Nodes (13): CACHE, current(), kind_follows_windows_flags(), kind_of(), LAST, NETWORK_EVENT, NetworkState, radio_on() (+5 more)

### Community 44 - "capture.rs"
Cohesion: 0.07
Nodes (14): Capture, create_device(), create_textures(), FORMAT, Gpu, LEVEL, read_small(), SendDevice (+6 more)

### Community 45 - "SceneClock.svelte"
Cohesion: 0.12
Nodes (20): box, date, height, mapUrl, now, pull, time, vb (+12 more)

### Community 46 - "commands.rs"
Cohesion: 0.13
Nodes (19): close_window(), describe_windows(), DockState, focus_window(), get_queue(), hide_video_later(), logged(), LYRICS_OFFSETS_EVENT (+11 more)

### Community 47 - "lyrics.rs"
Cohesion: 0.14
Nodes (19): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+11 more)

### Community 48 - "glass_theme.rs"
Cohesion: 0.15
Nodes (6): apply(), apply_label(), apply_to(), set_corners(), set_opacity(), prepare()

### Community 49 - "theme.rs"
Cohesion: 0.17
Nodes (9): bringt_kaputte_werte_in_ordnung(), clamp01(), GlassVariant, Clear, Regular, liest_hex_farben(), parse_hex(), Theme (+1 more)

### Community 50 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 51 - "calendar.ts"
Cohesion: 0.36
Nodes (10): CalendarDay, CalendarWeek, dayKey(), easterSunday(), germanHolidays(), fromEaster(), isoWeek(), monthGrid() (+2 more)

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
Cohesion: 0.07
Nodes (37): set_fullscreen_monitors(), DOCK_LABEL, GLASS_LABEL, RESERVED_HEIGHT, CHANGES, create_secondary(), Dock, dock_label() (+29 more)

### Community 63 - "timer.rs"
Cohesion: 0.16
Nodes (16): YT_LYRICS_ARRIVED, change(), emit(), get_timer(), grenzen(), laeuft_ab_und_ist_dann_weg(), laeuft_pausiert_und_laeuft_weiter(), MAX_MS (+8 more)

### Community 64 - "morph.ts"
Cohesion: 0.12
Nodes (33): bubble(), BUBBLE_FOLLOW_MS, bubblesOff(), morphSize(), placeBody(), spring(), GlassShapeOptions, keyframes() (+25 more)

### Community 65 - "PreviewPanel.svelte"
Cohesion: 0.09
Nodes (19): svelte, describeWindows(), showThumbnails(), date, now, { onclick }, time, { item, icon, anchorX, element = $bindable(), onlayout, onfocus, onclosewindow, onpointerenter, onpointerleave } (+11 more)

### Community 66 - "tray_promotion.rs"
Cohesion: 0.13
Nodes (10): angeheftet_nur_wenn_ein_eintrag_es_sagt(), Entry, expand_folder(), is_promoted(), KEY, loest_ordner_guid_auf(), read(), read_dword() (+2 more)

### Community 67 - "svelte"
Cohesion: 0.14
Nodes (14): bluetoothDevices(), bluetoothPair(), openSettings(), { bluetoothOn }, busy, devices, load(), message (+6 more)

### Community 68 - "search_commands.rs"
Cohesion: 0.39
Nodes (6): kodiert_leerzeichen_umlaute_und_sonderzeichen(), open_search_result(), percent_encode(), search_entries(), search_web(), toggle_search()

### Community 69 - "audio_volume.rs"
Cohesion: 0.16
Nodes (10): apps(), default_device(), endpoint_volume(), ensure_com(), enumerator(), master(), MasterVolume, sessions() (+2 more)

### Community 70 - "outside_click.rs"
Cohesion: 0.13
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

### Community 75 - "dock_glass.rs"
Cohesion: 0.10
Nodes (8): create(), keep_active_look(), make_tool_window(), on_main_thread(), keep_restored(), MSG_RESTORE, restore_if_minimized(), SUBCLASS_ID

### Community 76 - "SearchPanel.svelte"
Cohesion: 0.19
Nodes (13): hidePopups(), onSearchOpened(), searchWeb(), close(), entries, onkeydown(), query, results (+5 more)

### Community 77 - "MediaWidget.svelte"
Cohesion: 0.08
Nodes (33): lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, progress, video, progress, Props, current (+25 more)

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
Cohesion: 0.19
Nodes (12): is_top_level(), process_path(), to_raw(), top_level_windows(), uwp_app_pid(), window_info(), on_event(), run() (+4 more)

### Community 82 - "VolumeSlider.svelte"
Cohesion: 0.18
Nodes (8): dragging, oninput(), Props, send, shown, { value, label, disabled = false, onchange }, throttle(), Throttled

### Community 83 - "queue.test.ts"
Cohesion: 0.33
Nodes (7): toItem(), upcoming(), data(), Entry, entry(), Item, runs()

### Community 84 - "createGlassFollow"
Cohesion: 0.16
Nodes (3): createGlassFollow(), GlassFollow, setup()

### Community 85 - "paint.rs"
Cohesion: 0.08
Nodes (41): Blob, blob(), bounds(), combine(), Field, getrennter_hals_laesst_luft(), grenzen_umfassen_den_hals(), Neck (+33 more)

### Community 87 - "types.ts"
Cohesion: 0.07
Nodes (33): { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }, Props, { panels, control, tray, now, musicMode, lyrics, menu, timer, onlayout }, Props, { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }, left, Props, lit (+25 more)

### Community 88 - "StartMenu.svelte"
Cohesion: 0.14
Nodes (14): onStartOpened(), openSearchResult(), body, entries, groups, icons, openApp(), pinned (+6 more)

### Community 89 - "shortcut.rs"
Cohesion: 0.21
Nodes (4): ersetzt_bekannte_variablen_und_laesst_den_rest(), expand_env(), from_wide(), icon_source()

### Community 91 - "glassShape"
Cohesion: 0.26
Nodes (10): onPopupHidden(), setGlassShape(), glassShape(), onFocus(), onVisibility(), pop(), follow(), popOnce() (+2 more)

### Community 92 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 93 - "CalendarView.svelte"
Cohesion: 0.18
Nodes (11): holidays, isCurrent, month, onWheel(), shift(), title, today, todayKey (+3 more)

### Community 94 - "createPreviewHover"
Cohesion: 0.23
Nodes (4): createPreviewHover(), later(), DEFAULT_PREVIEW_DELAYS, PreviewHoverOptions

### Community 95 - "neckFlow.ts"
Cohesion: 0.29
Nodes (10): MergeScene, absorb(), BREAK_TIME, clamp(), NeckState, neckState(), reachAt(), smooth() (+2 more)

### Community 97 - "createDockPanels"
Cohesion: 0.18
Nodes (4): onOutsideClick(), watchOutsideClicks(), createDockPanels(), toggle()

### Community 98 - "audio_watch.rs"
Cohesion: 0.16
Nodes (7): DeviceCallback, emit(), MASTER_EVENT, run(), start(), VolumeCallback, VolumeCallback_Impl

### Community 99 - "results.ts"
Cohesion: 0.25
Nodes (12): formatNumber(), OPERATORS, Token, tokenize(), best(), normalize(), score(), buildResults() (+4 more)

### Community 100 - "settings_window.rs"
Cohesion: 0.29
Nodes (6): AppSettings, close_settings_window(), get_app_settings(), open_settings_window(), set_app_setting(), SETTINGS_LABEL

### Community 101 - "audio_sessions.rs"
Cohesion: 0.40
Nodes (10): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+2 more)

### Community 102 - "vitest"
Cohesion: 0.19
Nodes (7): pick(), vitest, BAR_WOBBLE_MS, barJellyFrames(), ys(), wobbleBar(), Input

### Community 103 - "SearchResults.svelte"
Cohesion: 0.25
Nodes (7): getIcon(), loadIcons(), icons, list, { results, selected = $bindable(0) }, icon(), SearchResult

### Community 105 - "calculate"
Cohesion: 0.64
Nodes (8): calculate(), peek(), power(), primary(), product(), sum(), take(), unary()

### Community 106 - "units.ts"
Cohesion: 0.32
Nodes (6): Conversion, convert(), fromCelsius(), toCelsius(), Unit, UNITS

### Community 107 - "PanelNeck.svelte"
Cohesion: 0.17
Nodes (18): Aufbau des Docks, BUBBLE_IN_MS, BUBBLE_OUT_MS, onPointerMove(), animate(), clear(), frame(), footMask() (+10 more)

### Community 108 - "panel_glass.rs"
Cohesion: 0.11
Nodes (15): is_real(), configure(), create(), destroy(), ENABLED, label_for(), namen_der_panel_glaeser(), PxRect (+7 more)

### Community 109 - "nowPlaying.svelte.ts"
Cohesion: 0.11
Nodes (24): getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset(), { now }, offsetLabel (+16 more)

### Community 110 - "YoutubeLyrics"
Cohesion: 0.38
Nodes (6): store_youtube_lyrics(), youtube_lyrics(), pick(), youtube_plain_text_fills_gaps_but_never_beats_timestamps(), youtube_timestamps_win_over_lrclib(), YoutubeLyrics

### Community 112 - "check_origin"
Cohesion: 0.33
Nodes (3): check_origin(), is_allowed_origin(), only_firefox_extensions_may_connect()

### Community 113 - "ToolTiles.svelte"
Cohesion: 0.33
Nodes (4): dateText, { timer, view, onview }, today, View

### Community 114 - "Corners"
Cohesion: 0.33
Nodes (4): Corners, Round, Small, Square

### Community 121 - "Incoming"
Cohesion: 0.33
Nodes (5): Incoming, Gone, Lyrics, Queue, State

## Knowledge Gaps
- **28 isolated node(s):** `Launched`, `Focused`, `Minimized`, `Owner`, `Gone` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 893 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `MusicVideo.svelte`, `createDockMotion`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `glassMerge.ts`, `ThemeSettings.svelte`, `TimerAlert.svelte`, `SceneClock.svelte`, `calendar.ts`, `morph.ts`, `videoMatch.js`, `MediaWidget.svelte`, `ytLyrics.test.ts`, `VolumeSlider.svelte`, `queue.test.ts`, `createGlassFollow`, `types.ts`, `StartMenu.svelte`, `sceneIntro.ts`, `createPreviewHover`, `neckFlow.ts`, `results.ts`, `nowPlaying.svelte.ts`?**
  _High betweenness centrality (0.027) - this node is a cross-community bridge._
- **Are the 12 inferred relationships involving `to_wide()` (e.g. with `launch()` and `open_uri()`) actually correct?**
  _`to_wide()` has 12 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Launched`, `Focused`, `Minimized` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06286748077792854 - nodes in this community are weakly interconnected._
- **Why does `tick()` connect `content.js` to `PreviewPanel.svelte`, `SearchPanel.svelte`, `SceneClock.svelte`, `ControlCenter.svelte`, `StartMenu.svelte`?**
  _High betweenness centrality (0.015) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `reportError()` connect `api.ts` to `morph.ts`, `PreviewPanel.svelte`, `SettingsWindow.svelte`, `svelte`, `ThemeSettings.svelte`, `createDockPanels`, `WifiList.svelte`, `SearchPanel.svelte`, `SceneClock.svelte`, `Dock.svelte`, `nowPlaying.svelte.ts`, `MusicScene.svelte`, `MiniPlayer.svelte`, `ControlCenter.svelte`, `StartMenu.svelte`, `content.js`, `glassShape`?**
  _High betweenness centrality (0.015) - this node is a cross-community bridge._