# Graph Report - Prisma  (2026-12-20)

## Corpus Check
- 242 files · ~113,915 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: (none) 2, .bat 1, .icns 1)

## Summary
- 2865 nodes · 5904 edges · 130 communities (115 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 171 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7d260211`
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
- CalendarView.svelte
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
- audio_volume.rs
- Prisma – YT-Music-Brücke (Firefox)
- wifi.rs
- background.js
- ssr
- prisma
- docks.rs
- timer.rs
- bubble.ts
- types.ts
- tray_promotion.rs
- serialize
- search_commands.rs
- musicVideoLookup.ts
- outside_click.rs
- MediaWidget.svelte
- WifiList.svelte
- musicVideoLookup.ts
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
- videoSync.ts
- controlState.svelte.ts
- StartMenu.svelte
- shortcut.rs
- coverColor.ts
- glassShape
- sceneIntro.ts
- Message
- audio_sessions.rs
- neckFlow.ts
- lib.rs
- createDockPanels
- audio_watch.rs
- results.ts
- settings_window.rs
- videoFailures.svelte.ts
- morph.ts
- run
- Incoming
- to_raw
- PanelNeck.svelte
- panel_glass.rs
- nowPlaying.svelte.ts
- Neck
- merge.rs
- paint.rs
- SceneVideos.svelte
- svelte
- media_merge.rs
- neck_glass.rs
- hashmap
- media_info.rs
- SceneQueue.svelte
- paths.rs
- MediaInfo
- chromium/manifest.json
- PreviewPanel.svelte
- send
- pageAccess.js
- build-chromium.mjs
- TrayIcon

## God Nodes (most connected - your core abstractions)
1. `reportError()` - 67 edges
2. `vitest` - 39 edges
3. `AppState` - 29 edges
4. `run()` - 24 edges
5. `svelte` - 21 edges
6. `Aufbau des Docks` - 19 edges
7. `bubble()` - 19 edges
8. `to_wide()` - 19 edges
9. `logged()` - 18 edges
10. `createNowPlaying()` - 17 edges

## Surprising Connections (you probably didn't know these)
- `Aufbau des Docks` --references--> `onPointerMove()`  [INFERRED]
  CLAUDE.md → src/lib/components/Dock.svelte
- `Code-Regeln` --references--> `reportError()`  [INFERRED]
  CLAUDE.md → src/lib/api.ts
- `Bekannte Grenzen` --references--> `seekTo()`  [INFERRED]
  CLAUDE.md → src/lib/components/MiniPlayer.svelte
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

## Communities (130 total, 15 thin omitted)

### Community 0 - "media.rs"
Cohesion: 0.11
Nodes (22): active_track(), start(), time_until_stale(), get_media(), current(), CURRENT, DEBOUNCE, EVENT_NAME (+14 more)

### Community 1 - "MusicVideo.svelte"
Cohesion: 0.10
Nodes (37): applyPlayState(), captionTimers, frame, hideCaptions(), off(), hideNow(), isCurrent(), loadVideo() (+29 more)

### Community 2 - "dock_window.rs"
Cohesion: 0.11
Nodes (24): BarRect, DOCK_HEIGHT, DOCK_LABEL, forget(), forward_appbar_messages(), GLASS_LABEL, glass_window(), LAST_LAYOUT (+16 more)

### Community 3 - "icons.rs"
Cohesion: 0.11
Nodes (14): bitmap_to_rgba(), encode_png(), explorer_icon_is_a_png(), extract(), extract_at(), hicon_data_url(), icon_data_url(), ICON_SIZE (+6 more)

### Community 4 - "wallpaper.rs"
Cohesion: 0.09
Nodes (12): attach_behind_icons(), BROWSER_ARGS, cover_primary_monitor(), create(), find_icons_host(), make_child_style(), raise_within_wallpaper(), refit() (+4 more)

### Community 5 - "audio_capture.rs"
Cohesion: 0.17
Nodes (13): DOCK_ENABLED, dock_wants(), GAME_MODE, LEVELS_EVENT, PLAYING, run(), SCENE, set_active() (+5 more)

### Community 6 - "createDockMotion"
Cohesion: 0.11
Nodes (11): createDockMotion(), kick(), loop(), DockMotionOptions, MotionFrame, stepStrength(), setup(), createPreviewHover() (+3 more)

### Community 7 - "package.json"
Cohesion: 0.06
Nodes (40): dependencies, @tauri-apps/plugin-log@^2.10.2, description, devDependencies, svelte@^5.56.3, svelte-check@^4.6.0, @sveltejs/adapter-static@^3.0.10, @sveltejs/kit@^2.65.1 (+32 more)

### Community 8 - "guard.rs"
Cohesion: 0.09
Nodes (13): CREATE_BREAKAWAY_FROM_JOB, CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, DETACHED_PROCESS, guard_log(), MAX_RESTARTS, restore_taskbar(), run_guard() (+5 more)

### Community 9 - "search_index.rs"
Cohesion: 0.12
Nodes (20): all(), apps(), dedupe(), deinstallieren_und_hilfe_werden_ausgeblendet(), documents_dir(), doppelte_apps_nach_name_und_dateien_nach_pfad(), entry(), FILE_ATTRIBUTE_HIDDEN (+12 more)

### Community 10 - "mod.rs"
Cohesion: 0.13
Nodes (13): ACTIVE, BAR_RADIUS, configure(), GAP_MS, gap_ms(), glaeser_aller_docks_und_popups(), handles(), IDLE_GAP_MS (+5 more)

### Community 11 - "fullscreen.rs"
Cohesion: 0.13
Nodes (13): check_now(), covered_monitor(), covers(), fullscreen_monitor(), fullscreen_window_covers_monitor(), is_fullscreen(), maximized_window_does_not_cover_monitor(), maximized_window_without_taskbar_is_no_game() (+5 more)

### Community 12 - "app_actions.rs"
Cohesion: 0.07
Nodes (17): key, activate(), Activation, Focused, Launched, Minimized, bring_to_front(), launch() (+9 more)

### Community 13 - "bridge.rs"
Cohesion: 0.09
Nodes (23): accept(), check_origin(), CHROMIUM_EXTENSION, CLIENTS, handle_text(), is_allowed_origin(), Latest, LATEST (+15 more)

### Community 14 - "Dock.svelte"
Cohesion: 0.05
Nodes (59): onDockReset(), onRunningAppsChanged(), onTimerDone(), setDockLayout(), BUBBLE_FOLLOW_MS, control, extraOf(), glassFollow (+51 more)

### Community 15 - "thumbnails.rs"
Cohesion: 0.12
Nodes (12): css_rect_is_scaled_to_physical_pixels(), describe(), DEST, hide_all(), show(), ThumbRect, THUMBS, to_physical() (+4 more)

### Community 16 - "MusicScene.svelte"
Cohesion: 0.07
Nodes (27): onAudioLevels(), onGameMode(), setVideoVisible(), accent, accentText, active, found, gameMode (+19 more)

### Community 17 - "api.ts"
Cohesion: 0.05
Nodes (44): activateApp(), AppSettings, AudioLevels, getDockState(), getMasterVolume(), getNetworkState(), JarvisAction, JarvisStatus (+36 more)

### Community 18 - "appbar.rs"
Cohesion: 0.09
Nodes (14): APP, appbar_data(), APPBAR_HWND, CALLBACK_MSG, current(), DOCK_RESET_EVENT, FULLSCREEN, GAME_MODE_EVENT (+6 more)

### Community 19 - "window_tracker.rs"
Cohesion: 0.10
Nodes (6): DEBOUNCE_MS, EVENT_NAME, MSG_CHECK_FULLSCREEN, RunningApp, RunningState, TRACKER_THREAD

### Community 20 - "settings.rs"
Cohesion: 0.14
Nodes (10): app(), broken_file_is_backed_up(), load_or_create(), missing_file_is_created(), pin_and_unpin_ignore_case(), PinnedApp, save_and_load_roundtrip(), save_logged() (+2 more)

### Community 21 - "MiniPlayer.svelte"
Cohesion: 0.12
Nodes (18): mediaSeek(), clock, dragFraction, elapsed, fractionAt(), media, { now, musicMode, lyrics, element = $bindable(), onlayout, onclose }, onSeekDown() (+10 more)

### Community 22 - "JarvisPanel.svelte"
Cohesion: 0.12
Nodes (20): onJarvisConnected(), button, center(), { jarvis, onopen }, onclick(), Props, titles, applyJarvisEvent() (+12 more)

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
Nodes (41): Aktueller Stand, Befehle, Bekannte Grenzen, Code-Regeln, Ordnerstruktur, Prisma, Technik, APP_CLIENT (+33 more)

### Community 27 - "tray_data.rs"
Cohesion: 0.12
Nodes (27): apply(), data(), guid_ist_der_schluessel_wenn_gesetzt(), hinzufuegen_aendern_verstecken_loeschen(), IconKey, Guid, Owner, liest_nachricht_und_prueft_die_signatur() (+19 more)

### Community 28 - "tray_host.rs"
Cohesion: 0.08
Nodes (15): NIF_ICON, BROADCASTING, CHANGED, COPYDATA_TRAY, forward(), FORWARD_TIMEOUT_MS, ICONS, OWN (+7 more)

### Community 29 - "window_glass.rs"
Cohesion: 0.16
Nodes (18): apply(), apply_acrylic(), create_for_popup(), current_theme(), ENABLED, glass_label(), glass_labels(), hide() (+10 more)

### Community 30 - "tauri.conf.json"
Cohesion: 0.10
Nodes (20): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+12 more)

### Community 31 - "manifest.json"
Cohesion: 0.12
Nodes (16): background, scripts, browser_specific_settings, gecko, content_scripts, required, description, data_collection_permissions (+8 more)

### Community 32 - "glassMerge.ts"
Cohesion: 0.11
Nodes (18): Blob, blobDistance(), boxDistance(), EMPTY, join(), key(), next(), march() (+10 more)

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
Nodes (38): ADDRESS, connected(), CREATE_NO_WINDOW, emit(), emit_connected(), ENABLED, folder(), HELLO_TIMEOUT (+30 more)

### Community 38 - "CalendarView.svelte"
Cohesion: 0.05
Nodes (44): getTimer(), onTimerChanged(), timerAction(), CalendarDay, CalendarWeek, dayKey(), easterSunday(), germanHolidays() (+36 more)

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
Nodes (33): close_all(), activate_app(), close_window(), describe_windows(), DockState, focus_window(), get_dock_state(), get_lyrics() (+25 more)

### Community 47 - "lyrics.rs"
Cohesion: 0.08
Nodes (41): API, best_match(), CACHE, clean_title(), clean_title_removes_video_noise_but_keeps_features(), empty_texts_count_as_missing(), fetch(), fetch_uncached() (+33 more)

### Community 48 - "glass_theme.rs"
Cohesion: 0.14
Nodes (5): apply(), apply_label(), apply_to(), set_corners(), set_opacity()

### Community 49 - "theme.rs"
Cohesion: 0.11
Nodes (15): bringt_kaputte_werte_in_ordnung(), clamp01(), Corners, Round, Small, Square, get_theme(), GlassVariant (+7 more)

### Community 50 - "default.json"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 51 - "audio_volume.rs"
Cohesion: 0.16
Nodes (9): apps(), default_device(), endpoint_volume(), enumerator(), master(), MasterVolume, sessions(), set_app() (+1 more)

### Community 52 - "Prisma – YT-Music-Brücke (Firefox)"
Cohesion: 0.29
Nodes (6): Aufbau, Chrome, Edge, Opera, Brave (dauerhaft, ohne Signieren), Dauerhaft einbauen (signieren), Einbauen (zum Ausprobieren), Prisma – YT-Music-Brücke (Firefox, Chrome, Edge, Opera, Brave), Prüfen

### Community 53 - "wifi.rs"
Cohesion: 0.15
Nodes (9): ADAPTER, ConnectOutcome, Connected, Failed, NeedsPassword, ein_eintrag_pro_netz_verbundenes_zuerst(), merge(), scan() (+1 more)

### Community 54 - "background.js"
Cohesion: 0.67
Nodes (3): ensureSocket(), sendToDock(), tabs

### Community 62 - "docks.rs"
Cohesion: 0.16
Nodes (18): set_fullscreen_monitors(), CHANGES, create_secondary(), Dock, dock_label(), DOCKS, docks(), fensternamen_passen_zusammen() (+10 more)

### Community 63 - "timer.rs"
Cohesion: 0.17
Nodes (15): change(), emit(), get_timer(), grenzen(), laeuft_ab_und_ist_dann_weg(), laeuft_pausiert_und_laeuft_weiter(), MAX_MS, MIN (+7 more)

### Community 64 - "bubble.ts"
Cohesion: 0.16
Nodes (18): Aufbau des Docks, bubble(), bubblesOff(), morphSize(), placeBody(), spring(), GlassShapeOptions, keyframes() (+10 more)

### Community 65 - "types.ts"
Cohesion: 0.07
Nodes (36): { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }, Props, { panels, control, tray, now, musicMode, lyrics, menu, timer, jarvis, onlayout }, Props, { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }, left, Props, Props (+28 more)

### Community 66 - "tray_promotion.rs"
Cohesion: 0.12
Nodes (10): angeheftet_nur_wenn_ein_eintrag_es_sagt(), Entry, expand_folder(), is_promoted(), KEY, loest_ordner_guid_auf(), read(), read_dword() (+2 more)

### Community 67 - "serialize"
Cohesion: 0.19
Nodes (14): a_drop_after_loud_music_shows_as_lower_level(), BAND_FLOOR, BASS_HZ, delivers_about_thirty_values_per_second(), feed(), low_tone_is_bass_high_tone_is_treble(), Meter, MID_HZ (+6 more)

### Community 68 - "search_commands.rs"
Cohesion: 0.29
Nodes (8): open_uri(), open_settings(), kodiert_leerzeichen_umlaute_und_sonderzeichen(), open_search_result(), percent_encode(), search_entries(), search_web(), toggle_search()

### Community 69 - "musicVideoLookup.ts"
Cohesion: 0.16
Nodes (12): searchMusicVideos(), findMusicVideos(), key(), match(), memo, rankFrom(), RawCandidate, searchQuery() (+4 more)

### Community 70 - "outside_click.rs"
Cohesion: 0.09
Nodes (10): APP, dock_at(), DOCK_WINDOWS, on_mouse(), OUTSIDE_CLICK_EVENT, remember_docks(), run(), set_watching() (+2 more)

### Community 71 - "MediaWidget.svelte"
Cohesion: 0.15
Nodes (11): { now }, offsetLabel, lyric, media, { now, miniOpen, showLyrics, ontoggleplayer }, Props, video, accentCss() (+3 more)

### Community 72 - "WifiList.svelte"
Cohesion: 0.16
Nodes (14): wifiConnect(), wifiDisconnect(), wifiScan(), busy, choose(), connect(), disconnect(), message (+6 more)

### Community 73 - "musicVideoLookup.ts"
Cohesion: 0.16
Nodes (10): artists(), cleanTitle(), mainArtist(), normalize(), parseViews(), pickMusicVideo(), rankMusicVideos(), titleKeys() (+2 more)

### Community 75 - "dock_glass.rs"
Cohesion: 0.13
Nodes (8): create(), keep_active_look(), make_tool_window(), on_main_thread(), keep_restored(), MSG_RESTORE, restore_if_minimized(), SUBCLASS_ID

### Community 76 - "taskbar.rs"
Cohesion: 0.10
Nodes (21): apply(), default_work_area(), EDGE_LEFT, EDGE_RIGHT, EDGE_TOP, explorer_tray(), hide(), is_autohide() (+13 more)

### Community 77 - "SceneLyrics.svelte"
Cohesion: 0.22
Nodes (10): current, { lines, index, media }, next, playing, Props, words, LyricLine, LyricToken (+2 more)

### Community 78 - "start_commands.rs"
Cohesion: 0.18
Nodes (9): CREATE_NO_WINDOW, run(), Anchor, GAP, hide_popups(), placement(), power_action(), START (+1 more)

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
Cohesion: 0.16
Nodes (15): get_queue(), APP, current(), init(), is_allowed_image(), item(), MAX_ITEMS, MAX_TEXT_CHARS (+7 more)

### Community 83 - "queue.test.ts"
Cohesion: 0.14
Nodes (9): toItem(), upcoming(), vitest, data(), Entry, entry(), Item, runs() (+1 more)

### Community 84 - "createGlassFollow"
Cohesion: 0.16
Nodes (3): createGlassFollow(), GlassFollow, setup()

### Community 85 - "render.rs"
Cohesion: 0.21
Nodes (15): bounds(), paint_window(), abstand_innen_negativ_aussen_positiv(), ausserhalb_durchsichtig(), Backdrop, bounds(), box_pass(), grenzen_der_formen() (+7 more)

### Community 86 - "videoSync.ts"
Cohesion: 0.25
Nodes (11): clamp(), createDriftStats(), DEADBAND_S, MAX_RATE, MAX_RATE_DRIFT_S, MIN_RATE, nextSeekLead(), round2() (+3 more)

### Community 87 - "controlState.svelte.ts"
Cohesion: 0.07
Nodes (27): getAppVolumes(), setAppVolume(), apps, appVolume(), { control, timer, request, right, element = $bindable(), onlayout }, icons, Props, senders (+19 more)

### Community 88 - "StartMenu.svelte"
Cohesion: 0.07
Nodes (36): getIcon(), hidePopups(), onSearchOpened(), onStartOpened(), openSearchResult(), searchWeb(), loadIcons(), close() (+28 more)

### Community 89 - "shortcut.rs"
Cohesion: 0.19
Nodes (5): ensure_com(), ersetzt_bekannte_variablen_und_laesst_den_rest(), expand_env(), from_wide(), icon_source()

### Community 90 - "coverColor.ts"
Cohesion: 0.29
Nodes (6): accentFromImage(), accentFromPixels(), luminance(), MIN_TEXT_LUMINANCE, readable(), Rgb

### Community 91 - "glassShape"
Cohesion: 0.26
Nodes (10): onPopupHidden(), setGlassShape(), glassShape(), onFocus(), onVisibility(), pop(), follow(), popOnce() (+2 more)

### Community 92 - "sceneIntro.ts"
Cohesion: 0.22
Nodes (12): INTRO_STEPS, IntroLayers, OUTRO_MS, OUTRO_STEPS, playSceneIntro(), playSceneOutro(), reducedMotion(), running (+4 more)

### Community 93 - "Message"
Cohesion: 0.25
Nodes (7): feed(), Message, Levels, Stop, open(), RUNNING, Levels

### Community 94 - "audio_sessions.rs"
Cohesion: 0.40
Nodes (10): AppVolume, group(), name_of(), RawSession, session(), session_key(), several_sessions_of_one_app_become_one_row(), SYSTEM_KEY (+2 more)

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
Cohesion: 0.25
Nodes (5): AppSettings, close_settings_window(), get_app_settings(), open_settings_window(), SETTINGS_LABEL

### Community 102 - "videoFailures.svelte.ts"
Cohesion: 0.27
Nodes (8): logInfo(), driftStats, onPlayerError(), stopVideo(), firstWorking(), markVideoFailed(), state, videoFailed()

### Community 103 - "morph.ts"
Cohesion: 0.21
Nodes (19): clamp01(), clippedShape(), DONE(), jelly(), lerp(), liftAt(), morphCss(), morphIn() (+11 more)

### Community 104 - "run"
Cohesion: 0.14
Nodes (6): run(), install_panic_hook(), KEEP_OLD_LOGS, MAX_LOG_SIZE, plugin(), lock()

### Community 105 - "Incoming"
Cohesion: 0.33
Nodes (5): Incoming, Gone, Lyrics, Queue, State

### Community 106 - "to_raw"
Cohesion: 0.21
Nodes (10): is_top_level(), top_level_windows(), uwp_app_pid(), window_info(), on_event(), run(), SharedRunning, start() (+2 more)

### Community 107 - "PanelNeck.svelte"
Cohesion: 0.18
Nodes (15): BUBBLE_IN_MS, BUBBLE_OUT_MS, animate(), clear(), frame(), footMask(), measureRim(), { panels } (+7 more)

### Community 108 - "panel_glass.rs"
Cohesion: 0.11
Nodes (14): configure(), create(), destroy(), ENABLED, label_for(), namen_der_panel_glaeser(), PxRect, RADIUS (+6 more)

### Community 109 - "nowPlaying.svelte.ts"
Cohesion: 0.26
Nodes (12): getLyrics(), getLyricsOffsets(), getMedia(), onLyricsOffsets(), onMediaChanged(), setLyricsOffset(), lineAt(), msUntilNext() (+4 more)

### Community 111 - "Neck"
Cohesion: 0.36
Nodes (8): Neck, is_real(), prepare(), set_bar(), set_shape(), set_shape_with_neck(), Wanted, to_raw()

### Community 112 - "merge.rs"
Cohesion: 0.36
Nodes (13): Blob, blob(), combine(), Field, getrennter_hals_laesst_luft(), grenzen_umfassen_den_hals(), neck(), panel() (+5 more)

### Community 113 - "paint.rs"
Cohesion: 0.16
Nodes (9): Small, frame_arrived(), hide(), render_loop(), Area, clear(), Surfaces, to_backdrop() (+1 more)

### Community 114 - "SceneVideos.svelte"
Cohesion: 0.23
Nodes (11): { media, videoId, nextVideoId, onshowing }, plan, preloadFor, Props, EMPTY_PLAN, other(), planSlots(), PRELOAD_LEAD_MS (+3 more)

### Community 115 - "svelte"
Cohesion: 0.06
Nodes (30): svelte, bluetoothDevices(), bluetoothPair(), jarvisAction(), onJarvisEvent(), openSettings(), { bluetoothOn }, busy (+22 more)

### Community 116 - "media_merge.rs"
Cohesion: 0.26
Nodes (18): at(), broken_numbers_do_not_crash(), cover_of_another_song_is_not_used(), DRIFT_MS, ext(), extension_wins_and_borrows_the_matching_cover(), ExtensionTrack, is_significant() (+10 more)

### Community 117 - "neck_glass.rs"
Cohesion: 0.36
Nodes (8): NeckScene, panel_area(), panel_flaeche_endet_am_balken(), rechnet_mit_skalierung_und_versatz(), scene(), SceneBlob, SceneBox, to_px()

### Community 119 - "media_info.rs"
Cohesion: 0.18
Nodes (12): data_url(), data_url_keeps_image_types_and_defaults_to_jpeg(), filetime_becomes_unix_time(), filetime_to_unix_ms(), is_not_ready(), MAX_COVER_BYTES, MediaInfo, read() (+4 more)

### Community 120 - "SceneQueue.svelte"
Cohesion: 0.18
Nodes (14): getQueue(), onQueueChanged(), fromExtension, history, items, { media }, playing, queue (+6 more)

### Community 121 - "paths.rs"
Cohesion: 0.31
Nodes (6): get_icon(), logs_dir(), normalize(), prisma_dir(), same_path(), same_path_ignores_case_and_slashes()

### Community 122 - "MediaInfo"
Cohesion: 0.31
Nodes (7): progress, progress, Props, formatTime(), positionAt(), base, MediaInfo

### Community 125 - "chromium/manifest.json"
Cohesion: 0.18
Nodes (10): background, service_worker, content_scripts, description, icons, 128, 48, manifest_version (+2 more)

### Community 127 - "PreviewPanel.svelte"
Cohesion: 0.10
Nodes (17): describeWindows(), showThumbnails(), answerBox, busy, hovered, { jarvis, centerX, element = $bindable(), onlayout, onclose }, left, Props (+9 more)

### Community 129 - "send"
Cohesion: 0.33
Nodes (5): send(), send_command(), send_seek(), control(), seek()

### Community 133 - "pageAccess.js"
Cohesion: 0.43
Nodes (7): ask(), config(), fetch(), host(), player(), playerFirefox(), queueItem()

### Community 134 - "build-chromium.mjs"
Cohesion: 0.25
Nodes (4): out, own, root, shared

### Community 136 - "TrayIcon"
Cohesion: 0.29
Nodes (7): tray_click(), click(), exe_of(), items(), notify_changed(), owner_of(), process_path()

## Knowledge Gaps
- **28 isolated node(s):** `Extension`, `Properties`, `Session`, `State`, `Gone` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 978 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `vitest` connect `queue.test.ts` to `MusicVideo.svelte`, `createDockMotion`, `package.json`, `Dock.svelte`, `MusicScene.svelte`, `JarvisPanel.svelte`, `glassMerge.ts`, `ThemeSettings.svelte`, `CalendarView.svelte`, `SceneClock.svelte`, `bubble.ts`, `types.ts`, `musicVideoLookup.ts`, `musicVideoLookup.ts`, `SceneLyrics.svelte`, `ytLyrics.test.ts`, `createGlassFollow`, `videoSync.ts`, `StartMenu.svelte`, `coverColor.ts`, `sceneIntro.ts`, `neckFlow.ts`, `results.ts`, `videoFailures.svelte.ts`, `morph.ts`, `PanelNeck.svelte`, `nowPlaying.svelte.ts`, `SceneVideos.svelte`, `SceneQueue.svelte`, `MediaInfo`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._
- **What connects `Extension`, `Properties`, `Session` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `media.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.1051693404634581 - nodes in this community are weakly interconnected._
- **Why does `reportError()` connect `api.ts` to `Dock.svelte`, `MusicScene.svelte`, `MiniPlayer.svelte`, `JarvisPanel.svelte`, `content.js`, `SettingsWindow.svelte`, `ThemeSettings.svelte`, `CalendarView.svelte`, `SceneClock.svelte`, `bubble.ts`, `WifiList.svelte`, `controlState.svelte.ts`, `StartMenu.svelte`, `glassShape`, `createDockPanels`, `nowPlaying.svelte.ts`, `svelte`, `SceneQueue.svelte`, `PreviewPanel.svelte`?**
  _High betweenness centrality (0.011) - this node is a cross-community bridge._
- **Should `MusicVideo.svelte` be split into smaller, more focused modules?**
  _Cohesion score 0.10256410256410256 - nodes in this community are weakly interconnected._
- **Why does `tick()` connect `content.js` to `SceneClock.svelte`, `svelte`, `controlState.svelte.ts`, `StartMenu.svelte`, `PreviewPanel.svelte`?**
  _High betweenness centrality (0.010) - this node is a cross-community bridge._
- **Should `dock_window.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10588235294117647 - nodes in this community are weakly interconnected._