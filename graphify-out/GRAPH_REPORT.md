# Graph Report - Prisma  (2026-12-20)

## Corpus Check
- 232 files · ~110,022 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .icns 1, .ico 1)

## Summary
- 2801 nodes · 5812 edges · 131 communities (117 shown, 14 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 169 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2c3278aa`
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
- JarvisPanel.svelte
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
- jarvis.rs
- ControlCenter.svelte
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
- CalendarView.svelte
- Prisma – YT-Music-Brücke (Firefox)
- wifi.rs
- background.js
- ssr
- prisma
- docks.rs
- timer.rs
- morph.ts
- types.ts
- tray_promotion.rs
- svelte
- search_commands.rs
- audio_volume.rs
- outside_click.rs
- TrayOverflow.svelte
- WifiList.svelte
- videoMatch.js
- dock_glass.rs
- taskbar.rs
- SceneLyrics.svelte
- start_commands.rs
- bluetooth.rs
- ytLyrics.test.ts
- monitors.rs
- queue.rs
- queue.test.ts
- createGlassFollow
- render.rs
- hashmap
- controlState.svelte.ts
- StartMenu.svelte
- shortcut.rs
- ControlCenter.svelte
- glassShape
- sceneIntro.ts
- morph.ts
- createPreviewHover
- neckFlow.ts
- lib.rs
- createDockPanels
- audio_watch.rs
- results.ts
- settings_window.rs
- audio_sessions.rs
- vitest
- apply
- hashmap
- Incoming
- window_proc
- PanelNeck.svelte
- panel_glass.rs
- nowPlaying.svelte.ts
- video_search.rs
- reportError
- merge.rs
- paint.rs
- SceneVideos.svelte
- svelte
- media_merge.rs
- neck_glass.rs
- coverColor.ts
- media_info.rs
- musicVideoLookup.ts
- run
- GlassMenu.svelte
- MediaWidget.svelte
- power.rs
- createTimerState
- DockPanels.svelte
- .on_event
- from_raw
- send
- launch

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 67 edges
2. `vitest` - 37 edges
3. `AppState` - 29 edges
4. `run()` - 24 edges
5. `svelte` - 21 edges
6. `to_wide()` - 19 edges
7. `bubble()` - 19 edges
8. `Aufbau des Docks` - 19 edges
9. `logged()` - 18 edges
10. `prepare()` - 17 edges

## Surprising Connections (you probably didn't know these)
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Aufbau des Docks` --references--> `onPointerMove()`  [INFERRED]
  CLAUDE.md → src/lib/components/Dock.svelte
- `Bekannte Grenzen` --references--> `seekTo()`  [INFERRED]
  CLAUDE.md → src/lib/components/MiniPlayer.svelte
- `Aufbau des Docks` --references--> `hide()`  [INFERRED]
  CLAUDE.md → src/lib/components/MusicScene.svelte
- `Aufbau des Docks` --references--> `clear()`  [INFERRED]
  CLAUDE.md → src/lib/components/PanelNeck.svelte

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
- 4-file cycle: `src-tauri/src/app_info.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/app_info.rs`
- 4-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/win32.rs -> src-tauri/src/window_filter.rs -> src-tauri/src/lib.rs`
- 5-file cycle: `src-tauri/src/fullscreen.rs -> src-tauri/src/monitors.rs -> src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/fullscreen.rs`
- 5-file cycle: `src-tauri/src/lib.rs -> src-tauri/src/state.rs -> src-tauri/src/window_tracker.rs -> src-tauri/src/taskbar.rs -> src-tauri/src/monitors.rs -> src-tauri/src/lib.rs`

## Communities (131 total, 14 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.11
Nodes (22): active_track(), start(), time_until_stale(), get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME (+14 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.10
Nodes (24): BarRect, DOCK_HEIGHT, forget(), forward_appbar_messages(), glass_window(), LAST_LAYOUT, LAST_REGION, Layout (+16 more)

### Community 3 - "icons.rs"
Cohesion: 0.11
Nodes (14): bitmap_to_rgba(), encode_png(), explorer_icon_is_a_png(), extract(), extract_at(), hicon_data_url(), icon_data_url(), ICON_SIZE (+6 more)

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
Nodes (39): dependencies, @tauri-apps/plugin-log@^2.10.2, description, devDependencies, svelte@^5.56.3, svelte-check@^4.6.0, @sveltejs/adapter-static@^3.0.10, @sveltejs/kit@^2.65.1 (+31 more)

### Community 8 - "guard.rs"
Cohesion: 0.09
Nodes (13): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, guard_log(), MAX_RESTARTS, restore_taskbar(), run_guard() (+5 more)

### Community 9 - "search_index.rs"
Cohesion: 0.12
Nodes (20): all(), apps(), dedupe(), deinstallieren_und_hilfe_werden_ausgeblendet(), documents_dir(), doppelte_apps_nach_name_und_dateien_nach_pfad(), entry(), FILE_ATTRIBUTE_HIDDEN (+12 more)

### Community 10 - "mod.rs"
Cohesion: 0.10
Nodes (20): Small, ACTIVE, BAR_RADIUS, configure(), frame_arrived(), GAP_MS, gap_ms(), glaeser_aller_docks_und_popups() (+12 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.13
Nodes (13): check_now(), covered_monitor(), covers(), fullscreen_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.10
Nodes (3): open_start_menu(), tap_key(), open_start_menu()

### Community 13 - "bridge.rs"
Cohesion: 0.08
Nodes (22): accept(), check_origin(), CLIENTS, handle_text(), is_allowed_origin(), Latest, LATEST, MAX_CLIENTS (+14 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (59): onDockReset(), onRunningAppsChanged(), onTimerDone(), setDockLayout(), BUBBLE_FOLLOW_MS, control, extraOf(), glassFollow (+51 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.12
Nodes (12): css_rect_is_scaled_to_physical_pixels(), describe(), DEST, hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.08
Nodes (25): onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active, found, gameMode (+17 more)

### Community 17 - "api.ts"
Cohesion: 0.06
Nodes (30): AppSettings, AudioLevels, getMasterVolume(), getNetworkState(), getQueue(), JarvisAction, JarvisStatus, launchNew() (+22 more)

### Community 18 - "appbar.rs"
Cohesion: 0.09
Nodes (15): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+7 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.11
Nodes (11): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, on_event(), run(), RunningApp, RunningState, SharedRunning (+3 more)

### Community 20 - "settings.rs"
Cohesion: 0.12
Nodes (12): same_path(), same_path_ignores_case_and_slashes(), app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp (+4 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.12
Nodes (19): mediaSeek(), clock, dragFraction, elapsed, fractionAt(), media, { now, musicMode, lyrics, element = $bindable(), onlayout, onclose }, onSeekDown() (+11 more)

### Community 22 - "JarvisPanel.svelte"
Cohesion: 0.12
Nodes (19): onJarvisConnected(), button, center(), { jarvis, onopen }, onclick(), Props, titles, applyJarvisEvent() (+11 more)

### Community 23 - "apps_folder.rs"
Cohesion: 0.10
Nodes (14): Apps, CACHE, cached(), display_name(), FRESH, icon_data_url(), is_app_id(), list() (+6 more)

### Community 24 - "control_commands.rs"
Cohesion: 0.12
Nodes (16): pair(), blocking(), bluetooth_devices(), bluetooth_pair(), get_app_volumes(), get_master_volume(), get_network_state(), set_app_volume() (+8 more)

### Community 25 - "search_window.rs"
Cohesion: 0.20
Nodes (5): create(), HOTKEY_ID, SEARCH, start_hotkey(), toggle()

### Community 26 - "content.js"
Cohesion: 0.08
Nodes (42): Aktueller Stand, Befehle, Bekannte Grenzen, Code-Regeln, Ordnerstruktur, Prisma, Technik, APP_CLIENT (+34 more)

### Community 27 - "tray_data.rs"
Cohesion: 0.12
Nodes (27): apply(), data(), guid_ist_der_schluessel_wenn_gesetzt(), hinzufuegen_aendern_verstecken_loeschen(), IconKey, Guid, Owner, liest_nachricht_und_prueft_die_signatur() (+19 more)

### Community 28 - "tray_host.rs"
Cohesion: 0.08
Nodes (14): NIF_ICON, BROADCASTING, CHANGED, COPYDATA_TRAY, exe_of(), FORWARD_TIMEOUT_MS, items(), OWN (+6 more)

### Community 29 - "window_glass.rs"
Cohesion: 0.12
Nodes (18): apply(), apply_acrylic(), create_for_popup(), current_theme(), ENABLED, glass_label(), glass_labels(), hide() (+10 more)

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
Cohesion: 0.29
Nodes (6): display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query()

### Community 36 - "ThemeSettings.svelte"
Cohesion: 0.10
Nodes (26): getTheme(), onThemeChanged(), setTheme(), active, change(), CORNERS, send, theme (+18 more)

### Community 37 - "jarvis.rs"
Cohesion: 0.06
Nodes (37): ADDRESS, connected(), CREATE_NO_WINDOW, emit(), emit_connected(), ENABLED, folder(), HELLO_TIMEOUT (+29 more)

### Community 38 - "ControlCenter.svelte"
Cohesion: 0.11
Nodes (18): Props, { timer, durationMs, element = $bindable(), onlayout, onclose }, progress, { timer, onclick }, minutes, progress, shown, { timer } (+10 more)

### Community 39 - "tray_click.rs"
Cohesion: 0.11
Nodes (5): tray_click(), click(), NIN_SELECT, ICONS, notify_changed()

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
Cohesion: 0.16
Nodes (12): current(), kind_follows_windows_flags(), kind_of(), LAST, NETWORK_EVENT, NetworkState, radio_on(), RADIOS (+4 more)

### Community 44 - "capture.rs"
Cohesion: 0.06
Nodes (16): Capture, create_device(), create_textures(), FORMAT, Gpu, LEVEL, read_small(), SendDevice (+8 more)

### Community 45 - "SceneClock.svelte"
Cohesion: 0.12
Nodes (20): box, date, height, mapUrl, now, pull, time, vb (+12 more)

### Community 46 - "commands.rs"
Cohesion: 0.12
Nodes (33): close_all(), activate_app(), close_window(), describe_windows(), DockState, focus_window(), get_dock_state(), get_icon() (+25 more)

### Community 47 - "lyrics.rs"
Cohesion: 0.16
Nodes (22): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+14 more)

### Community 48 - "glass_theme.rs"
Cohesion: 0.19
Nodes (5): apply(), apply_label(), apply_to(), set_corners(), set_opacity()

### Community 49 - "theme.rs"
Cohesion: 0.10
Nodes (15): bringt_kaputte_werte_in_ordnung(), clamp01(), Corners, Round, Small, Square, get_theme(), GlassVariant (+7 more)

### Community 50 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 51 - "CalendarView.svelte"
Cohesion: 0.15
Nodes (21): CalendarDay, CalendarWeek, dayKey(), easterSunday(), germanHolidays(), fromEaster(), isoWeek(), monthGrid() (+13 more)

### Community 52 - "Prisma – YT-Music-Brücke (Firefox)"
Cohesion: 0.33
Nodes (5): Aufbau, Dauerhaft einbauen (signieren), Einbauen (zum Ausprobieren), Prisma – YT-Music-Brücke (Firefox), Prüfen

### Community 53 - "wifi.rs"
Cohesion: 0.15
Nodes (9): ADAPTER, ConnectOutcome, Connected, Failed, NeedsPassword, ein_eintrag_pro_netz_verbundenes_zuerst(), merge(), scan() (+1 more)

### Community 54 - "background.js"
Cohesion: 0.67
Nodes (3): ensureSocket(), sendToDock(), tabs

### Community 62 - "docks.rs"
Cohesion: 0.15
Nodes (19): set_fullscreen_monitors(), DOCK_LABEL, GLASS_LABEL, RESERVED_HEIGHT, CHANGES, create_secondary(), Dock, dock_label() (+11 more)

### Community 63 - "timer.rs"
Cohesion: 0.17
Nodes (15): change(), emit(), get_timer(), grenzen(), laeuft_ab_und_ist_dann_weg(), laeuft_pausiert_und_laeuft_weiter(), MAX_MS, MIN (+7 more)

### Community 64 - "morph.ts"
Cohesion: 0.16
Nodes (18): Aufbau des Docks, bubble(), bubblesOff(), morphSize(), placeBody(), spring(), GlassShapeOptions, keyframes() (+10 more)

### Community 65 - "types.ts"
Cohesion: 0.11
Nodes (18): describeWindows(), showThumbnails(), { item, icon, anchorX, element = $bindable(), onlayout, onfocus, onclosewindow, onpointerenter, onpointerleave }, left, place(), placeholders, previews, windowsKey (+10 more)

### Community 66 - "tray_promotion.rs"
Cohesion: 0.12
Nodes (10): angeheftet_nur_wenn_ein_eintrag_es_sagt(), Entry, expand_folder(), is_promoted(), KEY, loest_ordner_guid_auf(), read(), read_dword() (+2 more)

### Community 67 - "svelte"
Cohesion: 0.14
Nodes (14): bluetoothDevices(), bluetoothPair(), openSettings(), { bluetoothOn }, busy, devices, load(), message (+6 more)

### Community 68 - "search_commands.rs"
Cohesion: 0.29
Nodes (8): open_uri(), open_settings(), kodiert_leerzeichen_umlaute_und_sonderzeichen(), open_search_result(), percent_encode(), search_entries(), search_web(), toggle_search()

### Community 69 - "audio_volume.rs"
Cohesion: 0.16
Nodes (9): apps(), default_device(), endpoint_volume(), enumerator(), master(), MasterVolume, sessions(), set_app() (+1 more)

### Community 70 - "outside_click.rs"
Cohesion: 0.09
Nodes (10): APP, dock_at(), DOCK_WINDOWS, on_mouse(), OUTSIDE_CLICK_EVENT, remember_docks(), run(), set_watching() (+2 more)

### Community 71 - "TrayOverflow.svelte"
Cohesion: 0.16
Nodes (14): send(), { tray, item, size = 26, onclicked }, hidden, pinned, { tray, open, ontoggle }, items, left, Props (+6 more)

### Community 72 - "WifiList.svelte"
Cohesion: 0.16
Nodes (14): wifiConnect(), wifiDisconnect(), wifiScan(), busy, choose(), connect(), disconnect(), message (+6 more)

### Community 73 - "videoMatch.js"
Cohesion: 0.16
Nodes (9): artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo(), titleKeys(), Candidate (+1 more)

### Community 75 - "dock_glass.rs"
Cohesion: 0.10
Nodes (8): create(), keep_active_look(), make_tool_window(), on_main_thread(), keep_restored(), MSG_RESTORE, restore_if_minimized(), SUBCLASS_ID

### Community 76 - "taskbar.rs"
Cohesion: 0.10
Nodes (13): default_work_area(), EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, is_autohide(), OWN_TRAY_TITLE, primary_monitor(), REPLACING (+5 more)

### Community 77 - "SceneLyrics.svelte"
Cohesion: 0.22
Nodes (10): current, { lines, index, media }, next, playing, Props, words, LyricLine, LyricToken (+2 more)

### Community 78 - "start_commands.rs"
Cohesion: 0.40
Nodes (7): Anchor, GAP, hide_popups(), placement(), power_action(), START, toggle_start_menu()

### Community 79 - "bluetooth.rs"
Cohesion: 0.22
Nodes (6): BtDevice, device(), devices(), is_connected(), merge(), verbundene_zuerst_doppelte_und_namenlose_weg()

### Community 80 - "ytLyrics.test.ts"
Cohesion: 0.21
Nodes (6): findAll(), lrcTime(), readTimedLyrics(), sourceText(), ReadResult, YtLyrics

### Community 81 - "monitors.rs"
Cohesion: 0.18
Nodes (11): all(), collect(), hauptbildschirm_zuerst_dann_von_links(), monitor(), order(), platz_unten_freihalten(), PRIMARY_FLAG, rect() (+3 more)

### Community 82 - "queue.rs"
Cohesion: 0.16
Nodes (15): get_queue(), APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS (+7 more)

### Community 83 - "queue.test.ts"
Cohesion: 0.31
Nodes (7): toItem(), upcoming(), data(), Entry, entry(), Item, runs()

### Community 84 - "createGlassFollow"
Cohesion: 0.16
Nodes (3): createGlassFollow(), GlassFollow, setup()

### Community 85 - "render.rs"
Cohesion: 0.25
Nodes (14): abstand_innen_negativ_aussen_positiv(), ausserhalb_durchsichtig(), Backdrop, bounds(), box_pass(), distance(), grenzen_der_formen(), Look (+6 more)

### Community 87 - "controlState.svelte.ts"
Cohesion: 0.12
Nodes (15): Props, lit, { network, size = 18 }, { control, view, onview }, net, netDetail, netTitle, View (+7 more)

### Community 88 - "StartMenu.svelte"
Cohesion: 0.07
Nodes (36): getIcon(), hidePopups(), onSearchOpened(), onStartOpened(), openSearchResult(), searchWeb(), loadIcons(), close() (+28 more)

### Community 89 - "shortcut.rs"
Cohesion: 0.19
Nodes (5): ensure_com(), ersetzt_bekannte_variablen_und_laesst_den_rest(), expand_env(), from_wide(), icon_source()

### Community 90 - "ControlCenter.svelte"
Cohesion: 0.09
Nodes (19): getAppVolumes(), setAppVolume(), apps, appVolume(), { control, timer, request, right, element = $bindable(), onlayout }, icons, senders, setApp() (+11 more)

### Community 91 - "glassShape"
Cohesion: 0.26
Nodes (10): onPopupHidden(), setGlassShape(), glassShape(), onFocus(), onVisibility(), pop(), follow(), popOnce() (+2 more)

### Community 92 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 93 - "morph.ts"
Cohesion: 0.21
Nodes (19): clamp01(), clippedShape(), DONE(), jelly(), lerp(), liftAt(), morphCss(), morphIn() (+11 more)

### Community 94 - "createPreviewHover"
Cohesion: 0.23
Nodes (4): createPreviewHover(), later(), DEFAULT_PREVIEW_DELAYS, PreviewHoverOptions

### Community 95 - "neckFlow.ts"
Cohesion: 0.29
Nodes (10): MergeScene, absorb(), BREAK_TIME, clamp(), NeckState, neckState(), reachAt(), smooth() (+2 more)

### Community 97 - "createDockPanels"
Cohesion: 0.17
Nodes (4): onOutsideClick(), watchOutsideClicks(), createDockPanels(), toggle()

### Community 98 - "audio_watch.rs"
Cohesion: 0.10
Nodes (8): DeviceCallback, DeviceCallback_Impl, emit(), MASTER_EVENT, run(), start(), VolumeCallback, VolumeCallback_Impl

### Community 99 - "results.ts"
Cohesion: 0.12
Nodes (27): calculate(), peek(), power(), primary(), product(), sum(), take(), unary() (+19 more)

### Community 100 - "settings_window.rs"
Cohesion: 0.29
Nodes (6): AppSettings, close_settings_window(), get_app_settings(), open_settings_window(), set_app_setting(), SETTINGS_LABEL

### Community 101 - "audio_sessions.rs"
Cohesion: 0.40
Nodes (10): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+2 more)

### Community 103 - "apply"
Cohesion: 0.42
Nodes (8): apply(), explorer_tray(), hide(), is_own_tray(), is_replacing(), on_window_shown(), secondary_trays(), tray_window()

### Community 105 - "Incoming"
Cohesion: 0.33
Nodes (5): Incoming, Gone, Lyrics, Queue, State

### Community 106 - "window_proc"
Cohesion: 0.46
Nodes (4): forward(), own(), raise_and_announce(), window_proc()

### Community 107 - "PanelNeck.svelte"
Cohesion: 0.18
Nodes (15): BUBBLE_IN_MS, BUBBLE_OUT_MS, animate(), clear(), frame(), footMask(), measureRim(), { panels } (+7 more)

### Community 108 - "panel_glass.rs"
Cohesion: 0.15
Nodes (16): is_real(), configure(), create(), destroy(), ENABLED, label_for(), namen_der_panel_glaeser(), PxRect (+8 more)

### Community 109 - "nowPlaying.svelte.ts"
Cohesion: 0.26
Nodes (12): getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset(), lineAt(), msUntilNext() (+4 more)

### Community 110 - "video_search.rs"
Cohesion: 0.14
Nodes (19): API, CACHE, cached(), Candidate, candidates(), CLIENT_VERSION, fetch(), find_all() (+11 more)

### Community 111 - "reportError"
Cohesion: 0.12
Nodes (19): activateApp(), getDockState(), jarvisStatus(), mediaControl(), onTrayChanged(), reportError(), searchEntries(), toggleStartMenu() (+11 more)

### Community 112 - "merge.rs"
Cohesion: 0.33
Nodes (14): Blob, blob(), bounds(), combine(), Field, getrennter_hals_laesst_luft(), grenzen_umfassen_den_hals(), Neck (+6 more)

### Community 113 - "paint.rs"
Cohesion: 0.22
Nodes (8): render_loop(), Wanted, Area, clear(), paint_window(), Surfaces, to_backdrop(), union()

### Community 114 - "SceneVideos.svelte"
Cohesion: 0.16
Nodes (16): Props, { media, videoId, nextVideoId, onshowing }, plan, preloadFor, Props, formatTime(), positionAt(), base (+8 more)

### Community 115 - "svelte"
Cohesion: 0.11
Nodes (16): svelte, jarvisAction(), onJarvisEvent(), date, now, { onclick }, time, busy (+8 more)

### Community 116 - "media_merge.rs"
Cohesion: 0.26
Nodes (18): at(), broken_numbers_do_not_crash(), cover_of_another_song_is_not_used(), DRIFT_MS, ext(), extension_wins_and_borrows_the_matching_cover(), ExtensionTrack, is_significant() (+10 more)

### Community 117 - "neck_glass.rs"
Cohesion: 0.36
Nodes (8): NeckScene, panel_area(), panel_flaeche_endet_am_balken(), rechnet_mit_skalierung_und_versatz(), scene(), SceneBlob, SceneBox, to_px()

### Community 118 - "coverColor.ts"
Cohesion: 0.33
Nodes (5): accentFromImage(), accentFromPixels(), luminance(), MIN_TEXT_LUMINANCE, readable()

### Community 119 - "media_info.rs"
Cohesion: 0.18
Nodes (12): data_url(), data_url_keeps_image_types_and_defaults_to_jpeg(), filetime_becomes_unix_time(), filetime_to_unix_ms(), is_not_ready(), MAX_COVER_BYTES, MediaInfo, read() (+4 more)

### Community 120 - "musicVideoLookup.ts"
Cohesion: 0.16
Nodes (12): searchMusicVideos(), findMusicVideo(), key(), match(), memo, pickFrom(), RawCandidate, searchQuery() (+4 more)

### Community 121 - "run"
Cohesion: 0.15
Nodes (8): run(), install_panic_hook(), KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin(), logs_dir(), prisma_dir(), settings_file()

### Community 122 - "GlassMenu.svelte"
Cohesion: 0.18
Nodes (11): { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }, Props, { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }, left, Props, Props, MenuActions, menuEntries() (+3 more)

### Community 123 - "MediaWidget.svelte"
Cohesion: 0.13
Nodes (13): { now }, offsetLabel, lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, progress, Props, video (+5 more)

### Community 125 - "createTimerState"
Cohesion: 0.24
Nodes (6): getTimer(), onTimerChanged(), timerAction(), createTimerState(), act(), sync()

### Community 126 - "DockPanels.svelte"
Cohesion: 0.21
Nodes (11): { panels, control, tray, now, musicMode, lyrics, menu, timer, jarvis, onlayout }, Props, answerBox, busy, hovered, { jarvis, centerX, element = $bindable(), onlayout, onclose }, left, Props (+3 more)

### Community 127 - ".on_event"
Cohesion: 0.33
Nodes (5): is_top_level(), top_level_windows(), uwp_app_pid(), window_info(), Tracker

### Community 128 - "from_raw"
Cohesion: 0.32
Nodes (8): activate(), Activation, Focused, Launched, Minimized, bring_to_front(), minimize_all(), from_raw()

### Community 129 - "send"
Cohesion: 0.33
Nodes (5): send(), send_command(), send_seek(), control(), seek()

### Community 130 - "launch"
Cohesion: 0.40
Nodes (4): launch(), show_in_folder(), launch_new(), show_in_folder()

## Knowledge Gaps
- **28 isolated node(s):** `prisma`, `Launched`, `Focused`, `Minimized`, `Levels` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 943 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **14 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `vitest` to `MusicVideo.svelte`, `createDockMotion`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `JarvisPanel.svelte`, `glassMerge.ts`, `ThemeSettings.svelte`, `ControlCenter.svelte`, `SceneClock.svelte`, `CalendarView.svelte`, `morph.ts`, `videoMatch.js`, `SceneLyrics.svelte`, `ytLyrics.test.ts`, `queue.test.ts`, `createGlassFollow`, `StartMenu.svelte`, `ControlCenter.svelte`, `sceneIntro.ts`, `morph.ts`, `createPreviewHover`, `neckFlow.ts`, `results.ts`, `PanelNeck.svelte`, `nowPlaying.svelte.ts`, `SceneVideos.svelte`, `coverColor.ts`, `musicVideoLookup.ts`, `GlassMenu.svelte`?**
  _High betweenness centrality (0.013) - this node is a cross-community bridge._
- **What connects `prisma`, `Launched`, `Focused` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1051693404634581 - nodes in this community are weakly interconnected._
- **Why does `run()` connect `run` to `media.rs`, `wallpaper.rs`, `audio_capture.rs`, `guard.rs`, `mod.rs`, `window_tracker.rs`, `settings.rs`, `apps_folder.rs`, `search_window.rs`, `tray_host.rs`, `jarvis.rs`, `popup_window.rs`, `network.rs`, `docks.rs`, `timer.rs`, `taskbar.rs`, `queue.rs`, `lib.rs`, `audio_watch.rs`, `apply`, `hashmap`?**
  _High betweenness centrality (0.012) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `svelte` to `MusicVideo.svelte`, `types.ts`, `svelte`, `ControlCenter.svelte`, `package.json`, `WifiList.svelte`, `SceneClock.svelte`, `Dock.svelte`, `SceneLyrics.svelte`, `MusicScene.svelte`, `api.ts`, `SceneVideos.svelte`, `MiniPlayer.svelte`, `controlState.svelte.ts`, `StartMenu.svelte`, `ControlCenter.svelte`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09815078236130868 - nodes in this community are weakly interconnected._