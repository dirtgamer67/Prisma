# Graph Report - Prisma  (2026-12-20)

## Corpus Check
- 234 files · ~111,440 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 2, .bat 1, .icns 1)

## Summary
- 2809 nodes · 5817 edges · 123 communities (110 shown, 13 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 169 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `75ba2fe4`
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
- StartMenu.svelte
- search_commands.rs
- calculate
- outside_click.rs
- TrayOverflow.svelte
- WifiList.svelte
- musicVideoLookup.ts
- win32.rs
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
- SearchPanel.svelte
- shortcut.rs
- units.ts
- glassShape
- sceneIntro.ts
- ensure_com
- createPreviewHover
- neckFlow.ts
- lib.rs
- createDockPanels
- audio_volume.rs
- results.ts
- settings_window.rs
- startMenu.test.ts
- VolumeBubble.svelte
- hashmap
- Incoming
- window_proc
- PanelNeck.svelte
- panel_glass.rs
- nowPlaying.svelte.ts
- reportError
- merge.rs
- paint.rs
- SceneVideos.svelte
- svelte
- media_merge.rs
- neck_glass.rs
- coverColor.ts
- media_info.rs
- paths.rs
- power.rs
- send

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 67 edges
2. `vitest` - 37 edges
3. `AppState` - 29 edges
4. `run()` - 24 edges
5. `svelte` - 21 edges
6. `Aufbau des Docks` - 19 edges
7. `bubble()` - 19 edges
8. `to_wide()` - 19 edges
9. `logged()` - 18 edges
10. `createNowPlaying()` - 17 edges

## Surprising Connections (you probably didn't know these)
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Bekannte Grenzen` --references--> `seekTo()`  [INFERRED]
  CLAUDE.md → src/lib/components/MiniPlayer.svelte
- `Aufbau des Docks` --references--> `onPointerMove()`  [INFERRED]
  CLAUDE.md → src/lib/components/Dock.svelte
- `Aufbau des Docks` --references--> `hide()`  [INFERRED]
  CLAUDE.md → src/lib/components/MusicScene.svelte
- `Aufbau des Docks` --references--> `clear()`  [INFERRED]
  CLAUDE.md → src/lib/components/PanelNeck.svelte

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

## Communities (123 total, 13 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.11
Nodes (23): active_track(), start(), time_until_stale(), get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME (+15 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.07
Nodes (53): logInfo(), applyPlayState(), captionTimers, driftStats, failed, frame, hideCaptions(), off() (+45 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.11
Nodes (24): BarRect, DOCK_HEIGHT, forget(), forward_appbar_messages(), GLASS_LABEL, glass_window(), LAST_LAYOUT, LAST_REGION (+16 more)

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
Cohesion: 0.13
Nodes (20): all(), apps(), dedupe(), deinstallieren_und_hilfe_werden_ausgeblendet(), documents_dir(), doppelte_apps_nach_name_und_dateien_nach_pfad(), entry(), FILE_ATTRIBUTE_HIDDEN (+12 more)

### Community 10 - "mod.rs"
Cohesion: 0.11
Nodes (20): ACTIVE, BAR_RADIUS, configure(), GAP_MS, gap_ms(), glaeser_aller_docks_und_popups(), handles(), IDLE_GAP_MS (+12 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.13
Nodes (13): check_now(), covered_monitor(), covers(), fullscreen_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.08
Nodes (14): activate(), Activation, Focused, Launched, Minimized, bring_to_front(), launch(), minimize_all() (+6 more)

### Community 13 - "bridge.rs"
Cohesion: 0.09
Nodes (22): accept(), check_origin(), CLIENTS, handle_text(), is_allowed_origin(), Latest, LATEST, MAX_CLIENTS (+14 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (56): onDockReset(), onTimerDone(), setDockLayout(), control, extraOf(), glassFollow, groupDividerShift, groups (+48 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.12
Nodes (12): css_rect_is_scaled_to_physical_pixels(), describe(), DEST, hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.08
Nodes (25): onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active, found, gameMode (+17 more)

### Community 17 - "api.ts"
Cohesion: 0.05
Nodes (36): AppSettings, AudioLevels, getDockState(), getMasterVolume(), getNetworkState(), getQueue(), JarvisAction, JarvisStatus (+28 more)

### Community 18 - "appbar.rs"
Cohesion: 0.08
Nodes (14): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+6 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.11
Nodes (12): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, on_event(), run(), RunningApp, RunningState, SharedRunning (+4 more)

### Community 20 - "settings.rs"
Cohesion: 0.14
Nodes (10): app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp, save_and_load_roundtrip(), save_logged() (+2 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.08
Nodes (29): mediaSeek(), lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, progress, video, clock, dragFraction (+21 more)

### Community 22 - "JarvisPanel.svelte"
Cohesion: 0.09
Nodes (27): onJarvisConnected(), button, center(), { jarvis, onopen }, onclick(), Props, titles, answerBox (+19 more)

### Community 23 - "apps_folder.rs"
Cohesion: 0.10
Nodes (14): Apps, CACHE, cached(), display_name(), FRESH, icon_data_url(), is_app_id(), list() (+6 more)

### Community 24 - "control_commands.rs"
Cohesion: 0.14
Nodes (12): blocking(), bluetooth_devices(), get_app_volumes(), get_master_volume(), get_network_state(), set_app_volume(), set_master_volume(), tray_icons() (+4 more)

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
Cohesion: 0.13
Nodes (19): hide(), apply(), apply_acrylic(), create_for_popup(), current_theme(), ENABLED, glass_label(), glass_labels() (+11 more)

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
Cohesion: 0.29
Nodes (6): display_name(), explorer_has_a_description(), fallback_capitalizes_file_stem(), fallback_name(), file_description(), query()

### Community 36 - "ThemeSettings.svelte"
Cohesion: 0.06
Nodes (35): getTheme(), onThemeChanged(), setTheme(), { label, hint, checked, onchange }, active, change(), CORNERS, send (+27 more)

### Community 37 - "jarvis.rs"
Cohesion: 0.06
Nodes (40): ADDRESS, connected(), CREATE_NO_WINDOW, emit(), emit_connected(), ENABLED, folder(), HELLO_TIMEOUT (+32 more)

### Community 38 - "ControlCenter.svelte"
Cohesion: 0.13
Nodes (17): Props, { timer, durationMs, element = $bindable(), onlayout, onclose }, progress, { timer, onclick }, minutes, progress, shown, { timer } (+9 more)

### Community 39 - "tray_click.rs"
Cohesion: 0.11
Nodes (5): tray_click(), click(), NIN_SELECT, ICONS, notify_changed()

### Community 40 - "popup_window.rs"
Cohesion: 0.26
Nodes (13): create(), hide(), just_hidden(), LAST_HIDE, Placement, AboveAt, Center, Popup (+5 more)

### Community 41 - "window_filter.rs"
Cohesion: 0.32
Nodes (11): hidden_cloaked_untitled_and_own_windows_are_skipped(), is_app_window(), normal(), normal_window_counts(), SHELL_CLASSES, taskbar_is_skipped(), tool_windows_and_dialogs_are_skipped_unless_appwindow(), WindowInfo (+3 more)

### Community 42 - "compilerOptions"
Cohesion: 0.17
Nodes (11): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+3 more)

### Community 43 - "network.rs"
Cohesion: 0.15
Nodes (13): set_radio(), current(), kind_follows_windows_flags(), kind_of(), LAST, NETWORK_EVENT, NetworkState, radio_on() (+5 more)

### Community 44 - "capture.rs"
Cohesion: 0.05
Nodes (19): Capture, create_device(), create_textures(), FORMAT, Gpu, LEVEL, read_small(), SendDevice (+11 more)

### Community 45 - "SceneClock.svelte"
Cohesion: 0.12
Nodes (20): box, date, height, mapUrl, now, pull, time, vb (+12 more)

### Community 46 - "commands.rs"
Cohesion: 0.12
Nodes (31): close_all(), activate_app(), close_window(), describe_windows(), DockState, focus_window(), get_dock_state(), get_lyrics() (+23 more)

### Community 47 - "lyrics.rs"
Cohesion: 0.08
Nodes (41): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+33 more)

### Community 48 - "glass_theme.rs"
Cohesion: 0.15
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
Cohesion: 0.33
Nodes (5): Aufbau, Dauerhaft einbauen (signieren), Einbauen (zum Ausprobieren), Prisma – YT-Music-Brücke (Firefox), Prüfen

### Community 53 - "wifi.rs"
Cohesion: 0.21
Nodes (5): ADAPTER, ein_eintrag_pro_netz_verbundenes_zuerst(), merge(), scan(), WifiNetwork

### Community 54 - "background.js"
Cohesion: 0.67
Nodes (3): ensureSocket(), sendToDock(), tabs

### Community 62 - "docks.rs"
Cohesion: 0.16
Nodes (18): set_fullscreen_monitors(), DOCK_LABEL, CHANGES, create_secondary(), Dock, dock_label(), DOCKS, docks() (+10 more)

### Community 63 - "timer.rs"
Cohesion: 0.17
Nodes (15): change(), emit(), get_timer(), grenzen(), laeuft_ab_und_ist_dann_weg(), laeuft_pausiert_und_laeuft_weiter(), MAX_MS, MIN (+7 more)

### Community 64 - "morph.ts"
Cohesion: 0.11
Nodes (38): Aufbau des Docks, bubble(), BUBBLE_FOLLOW_MS, bubblesOff(), morphSize(), placeBody(), spring(), onPointerMove() (+30 more)

### Community 65 - "types.ts"
Cohesion: 0.07
Nodes (33): describeWindows(), showThumbnails(), { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }, Props, { panels, control, tray, now, musicMode, lyrics, menu, timer, jarvis, onlayout }, Props, { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }, left (+25 more)

### Community 66 - "tray_promotion.rs"
Cohesion: 0.12
Nodes (8): angeheftet_nur_wenn_ein_eintrag_es_sagt(), Entry, is_promoted(), KEY, read(), read_dword(), read_string(), to_wide()

### Community 67 - "StartMenu.svelte"
Cohesion: 0.14
Nodes (12): onStartOpened(), openSearchResult(), body, entries, groups, icons, jarvisOn, openApp() (+4 more)

### Community 68 - "search_commands.rs"
Cohesion: 0.29
Nodes (8): open_uri(), open_settings(), kodiert_leerzeichen_umlaute_und_sonderzeichen(), open_search_result(), percent_encode(), search_entries(), search_web(), toggle_search()

### Community 69 - "calculate"
Cohesion: 0.64
Nodes (8): calculate(), peek(), power(), primary(), product(), sum(), take(), unary()

### Community 70 - "outside_click.rs"
Cohesion: 0.09
Nodes (10): APP, dock_at(), DOCK_WINDOWS, on_mouse(), OUTSIDE_CLICK_EVENT, remember_docks(), run(), set_watching() (+2 more)

### Community 71 - "TrayOverflow.svelte"
Cohesion: 0.16
Nodes (14): send(), { tray, item, size = 26, onclicked }, hidden, pinned, { tray, open, ontoggle }, items, left, Props (+6 more)

### Community 72 - "WifiList.svelte"
Cohesion: 0.16
Nodes (14): wifiConnect(), wifiDisconnect(), wifiScan(), busy, choose(), connect(), disconnect(), message (+6 more)

### Community 73 - "musicVideoLookup.ts"
Cohesion: 0.08
Nodes (21): artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo(), titleKeys(), searchMusicVideos() (+13 more)

### Community 74 - "win32.rs"
Cohesion: 0.10
Nodes (4): is_top_level(), top_level_windows(), uwp_app_pid(), window_info()

### Community 75 - "dock_glass.rs"
Cohesion: 0.11
Nodes (8): create(), keep_active_look(), make_tool_window(), on_main_thread(), keep_restored(), MSG_RESTORE, restore_if_minimized(), SUBCLASS_ID

### Community 76 - "taskbar.rs"
Cohesion: 0.10
Nodes (22): remove(), apply(), default_work_area(), EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, explorer_tray(), hide() (+14 more)

### Community 77 - "SceneLyrics.svelte"
Cohesion: 0.18
Nodes (12): Props, current, { lines, index, media }, next, playing, Props, words, Props (+4 more)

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
Cohesion: 0.19
Nodes (12): all(), collect(), hauptbildschirm_zuerst_dann_von_links(), Monitor, monitor(), order(), platz_unten_freihalten(), PRIMARY_FLAG (+4 more)

### Community 82 - "queue.rs"
Cohesion: 0.15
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
Cohesion: 0.07
Nodes (29): getAppVolumes(), getIcon(), setAppVolume(), apps, appVolume(), { control, timer, request, right, element = $bindable(), onlayout }, icons, loadIcons() (+21 more)

### Community 88 - "SearchPanel.svelte"
Cohesion: 0.14
Nodes (18): hidePopups(), onSearchOpened(), searchWeb(), close(), entries, jarvisOn, onkeydown(), query (+10 more)

### Community 89 - "shortcut.rs"
Cohesion: 0.21
Nodes (4): ersetzt_bekannte_variablen_und_laesst_den_rest(), expand_env(), from_wide(), icon_source()

### Community 90 - "units.ts"
Cohesion: 0.32
Nodes (6): Conversion, convert(), fromCelsius(), toCelsius(), Unit, UNITS

### Community 91 - "glassShape"
Cohesion: 0.26
Nodes (10): onPopupHidden(), setGlassShape(), glassShape(), onFocus(), onVisibility(), pop(), follow(), popOnce() (+2 more)

### Community 92 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 93 - "ensure_com"
Cohesion: 0.25
Nodes (8): ensure_com(), pair(), bluetooth_pair(), connect(), ConnectOutcome, Connected, Failed, NeedsPassword

### Community 94 - "createPreviewHover"
Cohesion: 0.23
Nodes (4): createPreviewHover(), later(), DEFAULT_PREVIEW_DELAYS, PreviewHoverOptions

### Community 95 - "neckFlow.ts"
Cohesion: 0.29
Nodes (10): MergeScene, absorb(), BREAK_TIME, clamp(), NeckState, neckState(), reachAt(), smooth() (+2 more)

### Community 96 - "lib.rs"
Cohesion: 0.08
Nodes (7): run(), install_panic_hook(), KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin(), MAX_OFFSET_MS, MAX_SONGS

### Community 97 - "createDockPanels"
Cohesion: 0.17
Nodes (4): onOutsideClick(), watchOutsideClicks(), createDockPanels(), toggle()

### Community 98 - "audio_volume.rs"
Cohesion: 0.06
Nodes (27): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+19 more)

### Community 99 - "results.ts"
Cohesion: 0.22
Nodes (13): formatNumber(), OPERATORS, Token, tokenize(), best(), normalize(), score(), buildResults() (+5 more)

### Community 100 - "settings_window.rs"
Cohesion: 0.29
Nodes (6): AppSettings, close_settings_window(), get_app_settings(), open_settings_window(), set_app_setting(), SETTINGS_LABEL

### Community 102 - "startMenu.test.ts"
Cohesion: 0.70
Nodes (3): groupByLetter(), LetterGroup, letterOf()

### Community 103 - "VolumeBubble.svelte"
Cohesion: 0.50
Nodes (3): { master, right, element = $bindable(), onlayout }, percent, Props

### Community 105 - "Incoming"
Cohesion: 0.33
Nodes (5): Incoming, Gone, Lyrics, Queue, State

### Community 106 - "window_proc"
Cohesion: 0.46
Nodes (4): forward(), own(), raise_and_announce(), window_proc()

### Community 107 - "PanelNeck.svelte"
Cohesion: 0.16
Nodes (17): BUBBLE_IN_MS, BUBBLE_OUT_MS, animate(), clear(), frame(), footMask(), measureRim(), { panels } (+9 more)

### Community 108 - "panel_glass.rs"
Cohesion: 0.12
Nodes (14): configure(), create(), destroy(), ENABLED, label_for(), namen_der_panel_glaeser(), PxRect, RADIUS (+6 more)

### Community 109 - "nowPlaying.svelte.ts"
Cohesion: 0.15
Nodes (19): getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset(), { now }, offsetLabel (+11 more)

### Community 111 - "reportError"
Cohesion: 0.10
Nodes (20): activateApp(), getTimer(), mediaControl(), onTimerChanged(), onTrayChanged(), reportError(), timerAction(), toggleStartMenu() (+12 more)

### Community 112 - "merge.rs"
Cohesion: 0.33
Nodes (14): Blob, blob(), bounds(), combine(), Field, getrennter_hals_laesst_luft(), grenzen_umfassen_den_hals(), Neck (+6 more)

### Community 113 - "paint.rs"
Cohesion: 0.24
Nodes (7): render_loop(), Area, clear(), paint_window(), Surfaces, union(), from_raw()

### Community 114 - "SceneVideos.svelte"
Cohesion: 0.26
Nodes (10): { media, videoId, nextVideoId, onshowing }, plan, preloadFor, EMPTY_PLAN, other(), planSlots(), PRELOAD_LEAD_MS, preloadDelay() (+2 more)

### Community 115 - "svelte"
Cohesion: 0.07
Nodes (27): svelte, bluetoothDevices(), bluetoothPair(), jarvisAction(), onJarvisEvent(), openSettings(), { bluetoothOn }, busy (+19 more)

### Community 116 - "media_merge.rs"
Cohesion: 0.26
Nodes (18): at(), broken_numbers_do_not_crash(), cover_of_another_song_is_not_used(), DRIFT_MS, ext(), extension_wins_and_borrows_the_matching_cover(), ExtensionTrack, is_significant() (+10 more)

### Community 117 - "neck_glass.rs"
Cohesion: 0.36
Nodes (8): NeckScene, panel_area(), panel_flaeche_endet_am_balken(), rechnet_mit_skalierung_und_versatz(), scene(), SceneBlob, SceneBox, to_px()

### Community 118 - "coverColor.ts"
Cohesion: 0.15
Nodes (7): vitest, accentFromImage(), accentFromPixels(), luminance(), MIN_TEXT_LUMINANCE, readable(), Input

### Community 119 - "media_info.rs"
Cohesion: 0.18
Nodes (11): data_url(), data_url_keeps_image_types_and_defaults_to_jpeg(), filetime_becomes_unix_time(), filetime_to_unix_ms(), is_not_ready(), MAX_COVER_BYTES, MediaInfo, read() (+3 more)

### Community 121 - "paths.rs"
Cohesion: 0.29
Nodes (7): get_icon(), logs_dir(), normalize(), prisma_dir(), same_path(), same_path_ignores_case_and_slashes(), settings_file()

### Community 129 - "send"
Cohesion: 0.33
Nodes (5): send(), send_command(), send_seek(), control(), seek()

## Knowledge Gaps
- **28 isolated node(s):** `Extension`, `Properties`, `Session`, `State`, `Gone` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 950 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `reportError()` connect `reportError` to `Dock.svelte`, `MusicScene.svelte`, `api.ts`, `MiniPlayer.svelte`, `JarvisPanel.svelte`, `content.js`, `SettingsWindow.svelte`, `ThemeSettings.svelte`, `SceneClock.svelte`, `morph.ts`, `types.ts`, `StartMenu.svelte`, `WifiList.svelte`, `controlState.svelte.ts`, `SearchPanel.svelte`, `glassShape`, `createDockPanels`, `nowPlaying.svelte.ts`, `svelte`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._
- **What connects `Extension`, `Properties`, `Session` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10588235294117647 - nodes in this community are weakly interconnected._
- **Why does `vitest` connect `coverColor.ts` to `MusicVideo.svelte`, `createDockMotion`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `MiniPlayer.svelte`, `JarvisPanel.svelte`, `glassMerge.ts`, `ThemeSettings.svelte`, `ControlCenter.svelte`, `SceneClock.svelte`, `CalendarView.svelte`, `morph.ts`, `types.ts`, `musicVideoLookup.ts`, `SceneLyrics.svelte`, `ytLyrics.test.ts`, `queue.test.ts`, `createGlassFollow`, `sceneIntro.ts`, `createPreviewHover`, `neckFlow.ts`, `results.ts`, `startMenu.test.ts`, `PanelNeck.svelte`, `nowPlaying.svelte.ts`, `SceneVideos.svelte`?**
  _High betweenness centrality (0.013) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.0701344243132671 - nodes in this community are weakly interconnected._
- **Why does `tick()` connect `content.js` to `types.ts`, `StartMenu.svelte`, `SceneClock.svelte`, `svelte`, `controlState.svelte.ts`, `SearchPanel.svelte`?**
  _High betweenness centrality (0.011) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10756302521008404 - nodes in this community are weakly interconnected._