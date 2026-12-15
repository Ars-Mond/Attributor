# Graph Report - Attributor  (2026-12-15)

## Corpus Check
- 141 files · ~109,427 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 15 file(s) not represented in the graph (top: .puml 5, (none) 4, .scss 3)

## Summary
- 2552 nodes · 5542 edges · 121 communities (113 shown, 8 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 279 edges (avg confidence: 0.78)
- Token cost: 227,650 input · 0 output

## Community Hubs (Navigation)
- Metadata Panel Editor
- Thumbnail Generation
- MCP JSON-RPC Protocol
- SQLite Metadata Store
- CSV Export Writer
- MCP Jobs and UI Bridge
- MCP HTTP Server
- IPC Events and Serde Types
- Frontend Package Dependencies
- Prerelease CI Workflow
- Main Page and App Actions
- AI Frontend API
- ChatGPT OAuth Callback Server
- Release Build CI Workflow
- CSV Preset Editor
- MCP Client Config Install
- Keyboard Shortcuts Registry
- MCP Tool Catalog
- MCP State and Commands
- AI Settings Page
- MCP Settings Page
- MCP Settings and Attribution Tools
- MCP Metadata Arguments
- Dialog Components
- i18n Store and Catalogs
- MCP Tool Dispatch
- Encrypted Secrets Storage
- AI State and Commands
- MCP Config Persistence
- MCP Frontend Handlers
- Photo Metadata Writer
- OpenAI API Provider
- Tauri Command Entry Points
- OpenAI-Compatible Local Providers
- Model Profiles Page
- Claude API Provider
- AI Attribution Pipeline
- Metadata Round-Trip Tests
- AI Provider API Keys
- Structured Output Schemas
- Tauri App Config
- Context Menu and Viewer
- Model Profile Dialog
- Dock Layout Drag and Split
- XMP Packet Read and Write
- EXIF and IPTC Reader
- Folder State and Scanning
- Dock Store Tree Ops
- Files Panel Selection
- AI HTTP Client Helpers
- ChatGPT Session and Models
- Batch Save Tests
- Folder Scan Tests
- Help: AI Attribution
- Photo Abstraction
- Typed Event Bridge
- Menu Tab Dropdown
- App State Persistence
- Progress Overlay
- Thumbnail Pipeline Jobs
- i18n Docs Concepts
- LM Studio Provider
- Ideas Issue Template
- Provider and Model Catalog
- Keyword Suggestions
- Settings Section Types
- Settings Registry
- Ollama Provider
- Batch Save Backend
- Help: Batch and Save
- Changelog Early Releases
- Bug Report Template
- Metadata Load, Save and Wipe
- MCP Client Install API
- Help: UI and Hierarchy
- Theme and Early Releases
- File Watcher and Logging
- Q&A Issue Template
- Feature Request Template
- Question Issue Template
- ChatGPT Login Registration
- ChatGPT Token Refresh
- Help: Metadata Fields
- Keyword Dictionary Search
- Markdown and Unsaved Dialogs
- MCP Settings Validation
- CSV Presets Page
- Keyword Editing and Store Flush
- MCP Preview and Save Tools
- MCP Tool Host Trait
- Help: Keywords and Shortcuts
- TypeScript Config
- Metadata Editing Releases
- AI Providers Release 1.3
- Model Combobox
- File Tree Component
- Help (RU) and CSV Export
- Project Docs Index
- Metadata Conflict Handling
- Local Store Release 1.0
- Help: MCP Server
- Theme Switching
- Batch Mode Form
- ChatGPT ID Token Verify
- ChatGPT Stream Parsing
- MCP Release 1.4
- Dock Persistence
- MCP Editor Interface
- Menu Bar
- Menu Item
- Keyword Chip Drag
- Root Layout Error Handling
- MCP Save and Attribute Jobs
- Tauri Capabilities
- Dock Window
- Install Entry States
- Save with Loader
- SvelteKit Layout Config
- Cargo Package

## God Nodes (most connected - your core abstractions)
1. `t()` - 44 edges
2. `DbState` - 39 edges
3. `State` - 36 edges
4. `Provider` - 32 edges
5. `McpState` - 27 edges
6. `Job` - 24 edges
7. `svelte` - 22 edges
8. `Client` - 22 edges
9. `dispatch()` - 22 edges
10. `Session` - 20 edges

## Surprising Connections (you probably didn't know these)
- `html data-theme attribute (light default)` --conceptually_related_to--> `Theme system (CSS custom properties, _themes.scss)`  [INFERRED]
  src/app.html → CHANGELOG.md
- `Сохранение и хранилище метаданных (Saving & Metadata Store)` --semantically_similar_to--> `Metadata database (Metadata Store)`  [INFERRED] [semantically similar]
  static/Help.ru.md → static/Help.en.md
- `AI-атрибутация (AI Auto-Attribution)` --semantically_similar_to--> `AI Auto-Attribution (vision model)`  [INFERRED] [semantically similar]
  static/Help.ru.md → static/Help.en.md
- `Профили моделей (Model Profiles)` --semantically_similar_to--> `Model profiles`  [INFERRED] [semantically similar]
  static/Help.ru.md → static/Help.en.md
- `i18n localization layer (runes-based)` --implements--> `Multilingual UI (English / Russian)`  [INFERRED]
  src/lib/i18n/README.md → README.md

## Import Cycles
- 1-file cycle: `src-tauri/src/ai/http.rs -> src-tauri/src/ai/http.rs`
- 1-file cycle: `src-tauri/src/folder/pipeline.rs -> src-tauri/src/folder/pipeline.rs`
- 1-file cycle: `src-tauri/src/folder/scan.rs -> src-tauri/src/folder/scan.rs`
- 2-file cycle: `src/lib/settings/AiSettingsPage.svelte -> src/lib/settings/index.ts -> src/lib/settings/AiSettingsPage.svelte`
- 2-file cycle: `src-tauri/src/mcp/config.rs -> src-tauri/src/mcp/mod.rs -> src-tauri/src/mcp/config.rs`
- 2-file cycle: `src-tauri/src/photo/mod.rs -> src-tauri/src/photo/thumbnail.rs -> src-tauri/src/photo/mod.rs`
- 2-file cycle: `src-tauri/src/mcp/install.rs -> src-tauri/src/mcp/mod.rs -> src-tauri/src/mcp/install.rs`
- 2-file cycle: `src-tauri/src/photo/read.rs -> src-tauri/src/photo/xmp.rs -> src-tauri/src/photo/read.rs`
- 2-file cycle: `src-tauri/src/store/fingerprint.rs -> src-tauri/src/store/mod.rs -> src-tauri/src/store/fingerprint.rs`
- 2-file cycle: `src/lib/settings/ModelProfilesPage.svelte -> src/lib/settings/index.ts -> src/lib/settings/ModelProfilesPage.svelte`
- 2-file cycle: `src/lib/settings/CsvPresetsPage.svelte -> src/lib/settings/index.ts -> src/lib/settings/CsvPresetsPage.svelte`
- 3-file cycle: `src/lib/ai/ai.ts -> src/lib/settings/index.ts -> src/lib/settings/AiSettingsPage.svelte -> src/lib/ai/ai.ts`
- 3-file cycle: `src/lib/ai/ai.ts -> src/lib/settings/index.ts -> src/lib/settings/ModelProfilesPage.svelte -> src/lib/ai/ai.ts`
- 3-file cycle: `src/lib/ai/availability.svelte.ts -> src/lib/settings/index.ts -> src/lib/settings/ModelProfilesPage.svelte -> src/lib/ai/availability.svelte.ts`
- 3-file cycle: `src/lib/i18n/index.ts -> src/lib/settings/index.ts -> src/lib/settings/ModelProfilesPage.svelte -> src/lib/i18n/index.ts`
- 3-file cycle: `src/lib/ai/availability.svelte.ts -> src/lib/settings/index.ts -> src/lib/settings/AiSettingsPage.svelte -> src/lib/ai/availability.svelte.ts`
- 3-file cycle: `src/lib/i18n/index.ts -> src/lib/settings/index.ts -> src/lib/settings/McpSettingsPage.svelte -> src/lib/i18n/index.ts`
- 3-file cycle: `src/lib/i18n/index.ts -> src/lib/settings/index.ts -> src/lib/settings/AiSettingsPage.svelte -> src/lib/i18n/index.ts`
- 3-file cycle: `src/lib/i18n/index.ts -> src/lib/settings/index.ts -> src/lib/settings/CsvPresetsPage.svelte -> src/lib/i18n/index.ts`
- 3-file cycle: `src/lib/i18n/index.ts -> src/lib/settings/index.ts -> src/lib/shortcuts/ShortcutsPage.svelte -> src/lib/i18n/index.ts`

## Hyperedges (group relationships)
- **Metadata persistence flow (app store -> file write)** — readme_local_metadata_store, readme_metadata_editing, changelog_content_fingerprint, changelog_atomic_file_write, changelog_save_progress_overlay, readme_auto_save [INFERRED 0.85]
- **i18n locale data model (types, catalogs, lookup)** — src_lib_i18n_readme_locale_types, src_lib_i18n_readme_messages_contract, src_lib_i18n_readme_locale_catalogs, src_lib_i18n_readme_catalog, src_lib_i18n_readme_t, src_lib_i18n_readme_tn [EXTRACTED 1.00]
- **AI attribution configuration (providers, profiles, credentials)** — readme_ai_auto_attribution, readme_ai_providers, readme_model_profiles, readme_os_credential_store, changelog_chatgpt_sign_in, changelog_profile_resolution_order [INFERRED 0.85]
- **AI attribution providers** — static_help_en_ollama_provider, static_help_en_local_openai_compatible_servers, static_help_en_openai_api_provider, static_help_en_claude_api_provider, static_help_en_chatgpt_provider [EXTRACTED 1.00]
- **Two-tier metadata persistence (app database vs image file)** — static_help_en_metadata_database, static_help_en_save_changes, static_help_en_reset_action, static_help_en_clear_action, static_help_en_auto_save, static_help_en_status_indicator [EXTRACTED 1.00]
- **Fields embedded in the image XMP block** — static_help_en_title_field, static_help_en_description_field, static_help_en_keywords_field, static_help_en_categories_field, static_help_en_xmp_exif_metadata [EXTRACTED 1.00]

## Communities (121 total, 8 thin omitted)

### Community 0 - "Metadata Panel Editor"
Cohesion: 0.02
Nodes (82): applyCategories, applyDescription, applyTitle, attributeError, autoSave, batchCancelled, batchCancelling, batchCategories (+74 more)

### Community 1 - "Thumbnail Generation"
Cohesion: 0.06
Nodes (52): budget_lowers_quality_then_size(), decode_oriented(), encode_jpeg(), encode_within_budget(), fit(), flatten_composites_transparent_pixels_over_white(), flatten_onto_white(), JPEG_QUALITIES (+44 more)

### Community 2 - "MCP JSON-RPC Protocol"
Cohesion: 0.06
Nodes (50): CALL_TIMEOUT, DRAIN_TIMEOUT, forward(), Forwarder, NOT_RUNNING, run(), serve(), TURNED_OFF (+42 more)

### Community 3 - "SQLite Metadata Store"
Cohesion: 0.10
Nodes (41): compute(), Fingerprint, hash_depends_on_content(), apply_metadata_source(), apply_source(), apply_source_store_keeps_metadata_refreshes_fingerprint(), attribute_app_only(), batch_sync_preserves_store_only_fields() (+33 more)

### Community 4 - "CSV Export Writer"
Cohesion: 0.06
Nodes (47): bool_formats_render_per_choice(), category_normalized_to_comma(), cell(), empty_values_are_empty(), field(), file_name(), file_name_is_basename_with_ext(), keywords_join_with_comma() (+39 more)

### Community 5 - "MCP Jobs and UI Bridge"
Cohesion: 0.07
Nodes (17): cancelled_jobs_say_so_and_waits_time_out(), FinishOnDrop, Job, Jobs, jobs_report_items_and_finish(), MAX_FINISHED, prune(), RETENTION (+9 more)

### Community 6 - "MCP HTTP Server"
Cohesion: 0.08
Nodes (31): accept_loop(), BodyReader, CALL, check(), dispatch(), Framing, Chunked, Length (+23 more)

### Community 7 - "IPC Events and Serde Types"
Cohesion: 0.05
Nodes (37): AttributionConfig, AttributionResult, ChatGptAccount, ModelInfo, ProviderStatus, Think, Bool, BatchProgress (+29 more)

### Community 8 - "Frontend Package Dependencies"
Cohesion: 0.05
Nodes (45): author, dependencies, @humanspeak/svelte-markdown@^1.2.0, @tauri-apps/api@^2, @tauri-apps/plugin-clipboard-manager@^2.3.2, @tauri-apps/plugin-dialog@~2.6.0, @tauri-apps/plugin-log@^2.8.0, @tauri-apps/plugin-opener@^2 (+37 more)

### Community 9 - "Prerelease CI Workflow"
Cohesion: 0.04
Nodes (44): permissions, runs-on, steps, strategy, GITHUB_TOKEN, args, os, target (+36 more)

### Community 10 - "Main Page and App Actions"
Cohesion: 0.06
Nodes (39): exportCsv(), pickExportDir(), checkForUpdate(), UpdateInfo, batchPaths, currentBasename, currentPath, exportDialog (+31 more)

### Community 11 - "AI Frontend API"
Cohesion: 0.09
Nodes (37): activeModelOf(), activeProvider(), appendAnswerFormat(), attributePhoto(), AttributionConfig, attributionConfig(), AttributionResult, baseUrlOf() (+29 more)

### Community 12 - "ChatGPT OAuth Callback Server"
Cohesion: 0.06
Nodes (32): AGENT_NAME, API_BASE, AUTHORIZE_URL, Callback, CALLBACK_PATH, callback_request_is_parsed(), CLOCK_LEEWAY_SECS, CONNECTION_TIMEOUT (+24 more)

### Community 13 - "Release Build CI Workflow"
Cohesion: 0.05
Nodes (38): permissions, runs-on, steps, strategy, GITHUB_TOKEN, args, os, target (+30 more)

### Community 14 - "CSV Preset Editor"
Cohesion: 0.08
Nodes (29): AppValueType, BOOL_FORMATS, BOOL_TYPES, BoolFormat, createEmptyField(), CsvField, CsvPreset, DEFAULT_CSV_PRESETS (+21 more)

### Community 15 - "MCP Client Config Install"
Cohesion: 0.15
Nodes (27): BRIDGE_ARG, claude_code_entry_uses_http_and_keeps_extra_keys(), claude_desktop_merge_keeps_preferences_and_order(), codex_toml_merge_keeps_comments_and_other_servers(), CODEX_TOOL_TIMEOUT_SECS, codex_update_keeps_user_keys_and_drops_the_command(), desktop_entry(), Endpoint (+19 more)

### Community 16 - "Keyboard Shortcuts Registry"
Cohesion: 0.09
Nodes (12): getStore(), normalizeBinding(), ShortcutRegistry, conflictFor, conflictWith, handleCapture(), listeningId, pendingBinding (+4 more)

### Community 17 - "MCP Tool Catalog"
Cohesion: 0.12
Nodes (32): attribute_schema(), catalogue(), DEFAULT_WAIT_SECS, every_schema_is_an_object_schema(), folder_schema(), is_known(), job_schema(), job_wait_schema() (+24 more)

### Community 18 - "MCP State and Commands"
Cohesion: 0.16
Nodes (22): McpConfig, State, Activity, ACTIVITY_LIMIT, apply_server(), bridge_command(), init(), mcp_activity() (+14 more)

### Community 19 - "AI Settings Page"
Cohesion: 0.09
Nodes (32): cancelAi(), chatgptLogin(), chatgptLogout(), installOllama(), setApiKey(), OFFERED_MODELS, accountError, activeModel (+24 more)

### Community 20 - "MCP Settings Page"
Cohesion: 0.09
Nodes (30): locale(), mcp, McpActivity, McpClient, McpClientStatus, McpConfigChange, McpView, activity (+22 more)

### Community 21 - "MCP Settings and Attribution Tools"
Cohesion: 0.08
Nodes (22): ai_keys_need_permission(), app_spelling(), AttributeArgs, DirCache, FolderArgs, is_ai_key(), Keep, App (+14 more)

### Community 22 - "MCP Metadata Arguments"
Cohesion: 0.12
Nodes (22): args(), check_before_save(), clean_file_name(), CONFLICT, file_names_are_cleaned(), keyword_modes(), keywords_are_normalized_like_the_editor(), KeywordsMode (+14 more)

### Community 23 - "Dialog Components"
Cohesion: 0.10
Nodes (18): svelte, {onClose}, version, DialogIcon, dialogWidth, footerEl, {
        title,
        body,
        icon = 'info',
        buttons = [],
        onClose,
    }, {onClose} (+10 more)

### Community 24 - "i18n Store and Catalogs"
Cohesion: 0.17
Nodes (22): @tauri-apps/plugin-log, catalog, en, initLocale(), PluralCategory, pluralCategory(), ru, active (+14 more)

### Community 25 - "MCP Tool Dispatch"
Cohesion: 0.26
Nodes (28): ask(), attribute_images(), blocking(), cancel_job(), dispatch(), find_job(), get_job(), get_metadata() (+20 more)

### Community 26 - "Encrypted Secrets Storage"
Cohesion: 0.13
Nodes (18): delete(), get(), MAX_KEY_CHARS, memory(), open(), read_sealed(), restrict_permissions(), seal() (+10 more)

### Community 27 - "AI State and Commands"
Cohesion: 0.17
Nodes (12): ai_cancel(), ai_list_models(), ai_status(), AiState, attribute_batch(), attribute_photo(), chatgpt_account(), chatgpt_login() (+4 more)

### Community 28 - "MCP Config Persistence"
Cohesion: 0.12
Nodes (22): load_config(), app_data_dir(), APP_IDENTIFIER, CONFIG_FILE, data_dir(), DEFAULT_PORT, home_dir(), load() (+14 more)

### Community 29 - "MCP Frontend Handlers"
Cohesion: 0.14
Nodes (12): attributeBatch(), createHandlers(), flushEditor(), holdRescans(), refuseOnPendingRename(), refuseWhileBusy(), releaseRescans(), imagePaths() (+4 more)

### Community 30 - "Photo Metadata Writer"
Cohesion: 0.13
Nodes (19): DS_CAPTION_ABSTRACT, DS_HEADLINE, DS_KEYWORDS, DS_OBJECT_NAME, has_xmp_content(), png_chunk(), PNG_SIGNATURE, png_xmp_chunks_are_removed_wherever_they_are() (+11 more)

### Community 31 - "OpenAI API Provider"
Cohesion: 0.14
Nodes (19): generate(), client(), answer_text(), answer_text_reports_refusal_and_incomplete(), answer_text_skips_reasoning_items(), body_puts_prompt_before_image_with_strict_schema(), bool_think_sends_no_reasoning(), cfg() (+11 more)

### Community 32 - "Tauri Command Entry Points"
Cohesion: 0.12
Nodes (15): Level, cache_thumbnail(), clear_metadata(), clear_metadata_impl(), clear_removes_the_metadata_from_the_file_and_the_store(), level_ansi(), log_timestamp(), LOG_TS_FORMAT (+7 more)

### Community 33 - "OpenAI-Compatible Local Providers"
Cohesion: 0.18
Nodes (19): answer_text(), answer_text_handles_length_and_empty(), answer_text_strips_think_and_reports_200_errors(), body_sends_image_prompt_schema_and_options(), cfg(), FORMAT_NAME, generate(), generate_posts_chat_completion_with_bearer_key() (+11 more)

### Community 34 - "Model Profiles Page"
Cohesion: 0.11
Nodes (21): profileProvider(), create(), dragFrom, dropAt, duplicate(), edit(), editing, isNew (+13 more)

### Community 35 - "Claude API Provider"
Cohesion: 0.16
Nodes (18): answer_text(), answer_text_skips_thinking_and_reports_refusals(), API_VERSION, authorized(), body_has_image_text_schema_and_effort(), cfg(), FALLBACK_BETA, FALLBACK_MODEL_PREFIXES (+10 more)

### Community 36 - "AI Attribution Pipeline"
Cohesion: 0.18
Nodes (16): ANSWER, attribute_and_store(), attribute_batch(), attribute_one(), attribute_one_against_a_local_server(), attribute_one_is_cancelable(), cancelled(), extract_json() (+8 more)

### Community 37 - "Metadata Round-Trip Tests"
Cohesion: 0.16
Nodes (16): write_metadata(), EXPECTED_KW_COUNT, round_trip_generated(), temp_copy_of_test_jpeg(), TempFile, test_cleared_field_removed_from_all_blocks(), test_decode_image_returns_rgba(), test_exif_wins_over_iptc_and_xmp() (+8 more)

### Community 38 - "AI Provider API Keys"
Cohesion: 0.12
Nodes (18): ai_has_api_key(), ai_set_api_key(), api_key(), api_key_entry(), load_api_key(), optional_api_key(), overlong_keys_are_rejected_before_touching_the_store(), set_api_key() (+10 more)

### Community 39 - "Structured Output Schemas"
Cohesion: 0.23
Nodes (19): anthropic_closes_explicitly_open_objects(), anthropic_strips_constraints_but_not_property_names(), ANTHROPIC_UNSUPPORTED, clamp_arrays(), clamp_arrays_truncates_to_max_items(), close_objects(), empty_schema_is_not_present(), for_anthropic() (+11 more)

### Community 40 - "Tauri App Config"
Cohesion: 0.09
Nodes (21): app, security, windows, enable, scope, build, beforeBuildCommand, beforeDevCommand (+13 more)

### Community 41 - "Context Menu and Viewer"
Cohesion: 0.10
Nodes (13): tagLabel(), t(), {imageSrc, loading = false, goneMessage, onDismissGone}, Props, footerError, hasSelection, menuEl, visible (+5 more)

### Community 42 - "Model Profile Dialog"
Cohesion: 0.10
Nodes (19): profileProviderInfo(), changeProvider(), fetched, info, keepAlive, listedModels, modelError, modelId (+11 more)

### Community 43 - "Dock Layout Drag and Split"
Cohesion: 0.12
Nodes (19): computeDropZone(), dragActive, dragStartX, dragStartY, dragWindowId, getMinSize(), ghostX, ghostY (+11 more)

### Community 44 - "XMP Packet Read and Write"
Cohesion: 0.13
Nodes (9): build_xmp_body(), build_xmp_packet(), JPEG_XMP_HEADER, PNG_XMP_HEADER_LEN, PNG_XMP_KEYWORD, read_jpeg_xmp_fast(), read_png_xmp_fast(), read_webp_xmp_fast() (+1 more)

### Community 45 - "EXIF and IPTC Reader"
Cohesion: 0.18
Nodes (16): non_empty(), unique_keywords(), DS_CAPTION_ABSTRACT, DS_HEADLINE, DS_KEYWORDS, DS_OBJECT_NAME, ExifIptc, iptc_all_strings() (+8 more)

### Community 46 - "Folder State and Scanning"
Cohesion: 0.23
Nodes (9): collect_photos(), FileNode, FolderState, GenConfig, PhotoFolder, swap_run(), open_folder(), open_folder_path() (+1 more)

### Community 47 - "Dock Store Tree Ops"
Cohesion: 0.17
Nodes (18): addPanelToRoot(), deserializeLayout(), findPanel(), getDefaultLayout(), insertPanel(), insertPanelInner(), isValidNode(), PanelSavePoint (+10 more)

### Community 48 - "Files Panel Selection"
Cohesion: 0.15
Nodes (15): cacheSmall, contentEl, doRangeSelect(), doSingleSelect(), doToggleSelect(), flatFilePaths(), walk(), getVisibleFilePaths() (+7 more)

### Community 49 - "AI HTTP Client Helpers"
Cohesion: 0.15
Nodes (10): Captured, check_key_destination(), GENERATE_TIMEOUT, keys_go_only_to_https_or_loopback(), merge_options(), merge_options_overrides_defaults(), QUICK_TIMEOUT, serve_once() (+2 more)

### Community 50 - "ChatGPT Session and Models"
Cohesion: 0.17
Nodes (7): catalog_keeps_listed_vision_models(), catalog_models(), delete_tokens(), fallback_models(), Session, TokenSlot, delete_sealed()

### Community 51 - "Batch Save Tests"
Cohesion: 0.20
Nodes (6): make_jpeg(), req(), TempDir, test_batch_best_effort_one_failure(), test_batch_cancel_skips_unstarted(), test_batch_saves_all_concurrently()

### Community 52 - "Folder Scan Tests"
Cohesion: 0.27
Nodes (11): is_supported_image(), is_supported_image_name(), scan_dir(), scan_dir_excludes_thumbnail_folder(), make_image(), TempDir, test_corrupt_photo_errors_gracefully(), test_generation_creates_and_reuses() (+3 more)

### Community 53 - "Help: AI Attribution"
Cohesion: 0.18
Nodes (15): AI Auto-Attribution (vision model), Allow AI settings changes permission, Base (all providers) profile, Built-in stock-metadata prompt, ChatGPT provider (Sign in with ChatGPT), Claude API provider, Default profiles (Base, Base Ollama, Qwen2.5 VL 3b, Gemma4 Cloud), Answer-format heading and JSON response format (+7 more)

### Community 54 - "Photo Abstraction"
Cohesion: 0.14
Nodes (4): decode_image(), Metadata, Photo, split_semicolons()

### Community 55 - "Typed Event Bridge"
Cohesion: 0.21
Nodes (14): PROVIDERS, EVENT, EventPayloads, listenEvent(), BatchProgress, FolderChanged, ItemStatus, McpRequest (+6 more)

### Community 56 - "Menu Tab Dropdown"
Cohesion: 0.16
Nodes (13): close(), computePos(), handleKeydown(), handleTriggerClick(), id, isOpen, {
        label,
        children,
    }, menuBar (+5 more)

### Community 57 - "App State Persistence"
Cohesion: 0.17
Nodes (14): LAYOUT_DIRS, LayoutDir, panelState, restoreFilesView(), setLayoutDir(), setViewMode(), VIEW_MODES, ViewMode (+6 more)

### Community 58 - "Progress Overlay"
Cohesion: 0.13
Nodes (12): action, active, blocking, cancelable, detail, label, progress, ProgressAction (+4 more)

### Community 59 - "Thumbnail Pipeline Jobs"
Cohesion: 0.24
Nodes (6): collect_jobs(), collect_jobs_non_recursive_top_level_only(), collect_jobs_visible_level_first(), dir(), file(), start()

### Community 60 - "i18n Docs Concepts"
Cohesion: 0.17
Nodes (13): Configurable keyboard shortcuts, Multilingual UI (English / Russian), catalog (Record<Locale, Messages>), general.language setting, i18n localization layer (runes-based), initLocale() first-run OS detection, Per-language catalogs (en.ts, ru.ts), Locale / LOCALES / DEFAULT_LOCALE / ENDONYMS (+5 more)

### Community 61 - "LM Studio Provider"
Cohesion: 0.27
Nodes (11): ensure_running(), find_lms(), greets(), is_installed(), list_models(), lms_candidates(), native_list_keeps_vision_llms_only(), native_vision_models() (+3 more)

### Community 62 - "Ideas Issue Template"
Cohesion: 0.13
Nodes (14): description, label, multiple, options, placeholder, value, body, attributes (+6 more)

### Community 63 - "Provider and Model Catalog"
Cohesion: 0.22
Nodes (13): CHATGPT_MODELS, CLAUDE_MODELS, KnownModel, OfferedModel, OLLAMA_MODELS, OPENAI_MODELS, AuthMode, BASE_PROFILE_PROVIDER (+5 more)

### Community 64 - "Keyword Suggestions"
Cohesion: 0.19
Nodes (14): close(), handleBlur(), handleKeydown(), {
        inputEl,
        query,
        onSelect,
    }, runSearch(), scrollSelectedIntoView(), selectedIdx, selectSuggestion() (+6 more)

### Community 65 - "Settings Section Types"
Cohesion: 0.23
Nodes (8): SettingSectionComponent, SettingSectionProps, SettingsSection, FieldType, SettingComponent, SettingDescriptor, SettingFieldProps, SettingsSectionConfig

### Community 67 - "Ollama Provider"
Cohesion: 0.28
Nodes (10): base(), binary_candidates(), ensure_running(), generate(), http(), is_installed(), list_tags(), pull() (+2 more)

### Community 68 - "Batch Save Backend"
Cohesion: 0.30
Nodes (9): BatchState, cancel_batch(), requested_stem(), requested_stem_strips_only_image_extensions(), save_batch(), save_metadata_batch(), save_one(), saving_a_dotted_name_keeps_the_file() (+1 more)

### Community 69 - "Help: Batch and Save"
Cohesion: 0.17
Nodes (13): Active model, Attribute via … button, Auto-save (after 1 s of inactivity), Batch AI attribution, Batch field checkboxes and (mixed values), Batch Mode, MCP assistant capabilities, MCP jobs for long saves and attributions (+5 more)

### Community 70 - "Changelog Early Releases"
Cohesion: 0.25
Nodes (12): FilesPanel view preferences store, Release 0.1.0 (2026-03-16, initial), Release 0.3.0 (2026-03-28), Unsaved changes dialog, AGPL-3.0 license, Attributor desktop app, Auto-save (1-second debounce), Batch mode (+4 more)

### Community 71 - "Bug Report Template"
Cohesion: 0.14
Nodes (13): description, label, placeholder, body, attributes, id, type, validations (+5 more)

### Community 72 - "Metadata Load, Save and Wipe"
Cohesion: 0.24
Nodes (14): captureSnapshot(), checkFileMetadata(), doSave(), extractStem(), flush(), followRename(), handleRevert(), handleWipe() (+6 more)

### Community 73 - "MCP Client Install API"
Cohesion: 0.29
Nodes (13): Client, .ALL, ClaudeCode, ClaudeDesktop, Codex, ClientStatus, http_clients_round_trip_through_their_config_dirs(), install() (+5 more)

### Community 74 - "Help: UI and Hierarchy"
Cohesion: 0.20
Nodes (13): Attributor — User Guide (EN), Docking system, Drop zones (panel rearranging), File watcher, Filename field, Hierarchy panel (file tree), Hierarchy view modes (Table / Content / Icons), Layout direction (Vertical / Horizontal) (+5 more)

### Community 75 - "Theme and Early Releases"
Cohesion: 0.19
Nodes (12): Appearance settings (theme, interface font size), Stock keyword preset groups, KeywordSuggestions component, Release 0.1.2 (2026-03-21), Release 0.2.0 (2026-03-22), Session restore (window, panels, last folder/file), Theme system (CSS custom properties, _themes.scss), Keyword autocomplete (fuzzy, 1000+ stock terms) (+4 more)

### Community 76 - "File Watcher and Logging"
Cohesion: 0.19
Nodes (3): all_thumbnail_paths(), start_watching(), THUMB_DIR

### Community 77 - "Q&A Issue Template"
Cohesion: 0.15
Nodes (12): description, label, placeholder, value, body, attributes, id, type (+4 more)

### Community 78 - "Feature Request Template"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 79 - "Question Issue Template"
Cohesion: 0.15
Nodes (12): description, label, body, attributes, id, type, validations, description (+4 more)

### Community 80 - "ChatGPT Login Registration"
Cohesion: 0.24
Nodes (9): authorize_url(), forget_client(), load_registration(), params(), random_token(), registering_sign_in_uses_the_reserved_client(), Registration, returning_sign_in_asks_for_consent_only_after_a_decline() (+1 more)

### Community 81 - "ChatGPT Token Refresh"
Cohesion: 0.17
Nodes (13): is_terminal_refresh_error(), now_secs(), persist_tokens(), read_error(), refresh(), RefreshError, Terminal, Transient (+5 more)

### Community 82 - "Help: Metadata Fields"
Cohesion: 0.28
Nodes (12): Attribution flags (Editorial / Mature content / Illustration), Categories field (photoshop:Category), Clear (remove metadata from file and app), Control panel (metadata form), CSV preset fields (column header + value source), Description field (dc:description), Optional section (collapsible), Release Filename field (+4 more)

### Community 83 - "Keyword Dictionary Search"
Cohesion: 0.20
Nodes (5): all_keywords(), KEYWORDS, KEYWORDS_RAW, search_keywords_impl(), search_keywords()

### Community 84 - "Markdown and Unsaved Dialogs"
Cohesion: 0.17
Nodes (6): buttons, {
        filename,
        onDiscard,
        onSave,
        onCancel,
    }, PopupPosition, popupStyle, {
        source,
        width,
        height,
        position,
        buttons = [],
        onClose,
        backdrop = true,
    }, DialogButton

### Community 85 - "MCP Settings Validation"
Cohesion: 0.39
Nodes (10): PROFILE_PROVIDERS, checkCsvPresets(), Checked, checkProfiles(), checkSetting(), checkString(), fail(), inRange() (+2 more)

### Community 86 - "CSV Presets Page"
Cohesion: 0.18
Nodes (8): createEmptyPreset(), uid(), create(), editing, isNew, presets, {section, resetSection}, takenIdentifiers

### Community 87 - "Keyword Editing and Store Flush"
Cohesion: 0.17
Nodes (12): addBatchKeyword(), addKeyword(), flushStore(), handleAddKeyword(), handleAttribute(), handleBatchKeywordInput(), handleBatchKeywordKeydown(), handleKeywordInput() (+4 more)

### Community 88 - "MCP Preview and Save Tools"
Cohesion: 0.18
Nodes (12): stem_of(), check_attributable(), check_image(), get_preview(), image_paths_are_checked(), WithContent, PreviewArgs, PreviewSize (+4 more)

### Community 89 - "MCP Tool Host Trait"
Cohesion: 0.24
Nodes (7): CallContext, tool_error(), ToolHost, AppHost, Output, parse(), run()

### Community 90 - "Help: Keywords and Shortcuts"
Cohesion: 0.18
Nodes (12): Alt+click preview in Batch mode, Comma-space keyword separator, Keyboard shortcuts, Keyword autocomplete (fuzzy search over 1000+ stock terms), Keyword chips (drag to reorder, × to remove), Keyword Copy / Paste, Batch keyword union (solid / dashed chips, promote circle), Keywords field (dc:subject) (+4 more)

### Community 91 - "TypeScript Config"
Cohesion: 0.17
Nodes (11): compilerOptions, allowJs, checkJs, esModuleInterop, forceConsistentCasingInFileNames, moduleResolution, resolveJsonModule, skipLibCheck (+3 more)

### Community 92 - "Metadata Editing Releases"
Cohesion: 0.22
Nodes (10): Clear metadata button, Release 0.1.1 (2026-03-20), Release 0.2.1 (2026-03-23), Release 1.5.0 (2026-11-01), set_png_xmp (PNG XMP write), Tauri log plugin logging (log file, no console.*), WebP XMP in simple (VP8/VP8L) containers, XMP parser (rdf:li text accumulation, entity resolution) (+2 more)

### Community 93 - "AI Providers Release 1.3"
Cohesion: 0.33
Nodes (9): Sign in with ChatGPT, Downscaled JPEG upload (1568 px, EXIF orientation applied), On-demand provider startup (lms CLI, Ollama), Release 1.3.0 (2026-10-24), Release 1.4.1 (2026-10-25), AI providers (Ollama, llama.cpp, LM Studio, Jan, vLLM, Unsloth, OpenAI API, ChatGPT, Claude API), Model profiles, Ollama provider (+1 more)

### Community 94 - "Model Combobox"
Cohesion: 0.22
Nodes (10): all, filtered, inputEl, open, pick(), Suggestion, text, update() (+2 more)

### Community 95 - "File Tree Component"
Cohesion: 0.18
Nodes (10): cacheSmall, contentImage, expanded, inScope, isImage, lowReady, nestedFolders, {
        node,
        depth = 0,
        selectedPaths,
        activePath,
        viewMode = 'table' as 'table' | 'content',
        layoutDir = 'vertical' as 'vertical' | 'horizontal',
        onSelect,
        readyThumbs,
    } (+2 more)

### Community 96 - "Help (RU) and CSV Export"
Cohesion: 0.20
Nodes (11): Export to CSV, CSV export scope (selection or current folder), Settings dialog (File → Settings, Ctrl+,), Stock agencies (Shutterstock, Adobe Stock, Getty Images, iStock, Envato), CSV stock presets (Shutterstock, iStock, Adobe Stock, Envato), AI-атрибутация (AI Auto-Attribution), Attributor — Руководство пользователя (RU), Экспорт в CSV (Export to CSV) (+3 more)

### Community 97 - "Project Docs Index"
Cohesion: 0.27
Nodes (10): CHANGELOG, Help dialog, MarkdownPopup component, Release 1.2.0 (2026-07-02), Update check (GitHub releases), README (English), README (Russian), User Guide (Russian, static/Help.ru.md) (+2 more)

### Community 98 - "Metadata Conflict Handling"
Cohesion: 0.27
Nodes (8): handleBatchConflict(), handleConflict(), applyMetadataSource(), Metadata, MetadataResolution, ReadResult, StoredMetadata, SyncState

### Community 99 - "Local Store Release 1.0"
Cohesion: 0.33
Nodes (9): Attribution flags (editorial / mature content / illustration), Photo and thumbnail caching (optional lazy generation), Content fingerprint (size + mtime + xxHash), CSV export presets (Shutterstock, iStock, Adobe Stock, Envato), Release 1.0.0 (2026-06-30, first stable), Release 1.1.0 (2026-07-01), Single-instance app, CSV export (+1 more)

### Community 100 - "Help: MCP Server"
Cohesion: 0.25
Nodes (9): Attributor (desktop stock-photo metadata editor), Claude Desktop local bridge (attributor --mcp), MCP access token, MCP client install (Claude Desktop, Claude Code, ChatGPT / Codex), .attributor-backup client config backup, MCP recent calls log, Built-in MCP server (http://127.0.0.1:47821/mcp), Supported formats: JPEG, PNG, WebP (+1 more)

### Community 101 - "Theme Switching"
Cohesion: 0.29
Nodes (7): @tauri-apps/api, applyFontScale(), applyTheme(), DEFAULT_THEME, resolveTheme(), THEME_OPTIONS, ThemeId

### Community 102 - "Batch Mode Form"
Cohesion: 0.32
Nodes (8): batchFormState(), cancelBatchSave(), collectFileData(), computeNewKeywords(), handleBatchSave(), loadBatchData(), reloadBatch(), error

### Community 103 - "ChatGPT ID Token Verify"
Cohesion: 0.46
Nodes (7): claims(), email_from_claims(), id_token_verification_accepts_valid_tokens(), id_token_verification_rejects_wrong_claims_and_tampering(), jwt_parts(), signed_token(), verify_id_token()

### Community 104 - "ChatGPT Stream Parsing"
Cohesion: 0.25
Nodes (7): find_event_end(), plan_error(), plan_errors_are_explained(), read_stream(), sse_event_boundaries_handle_lf_and_crlf(), stream_accumulator_falls_back_to_deltas(), StreamAccumulator

### Community 105 - "MCP Release 1.4"
Cohesion: 0.52
Nodes (6): Local MCP bridge (attributor --mcp), MCP long-running jobs (save / attribution), Settings > MCP page, Release 1.4.0 (2026-10-25), AI auto-attribution, MCP server for AI assistants

### Community 106 - "Dock Persistence"
Cohesion: 0.29
Nodes (7): findSavePoint(), getFirstPanelId(), removePanel(), serializeLayout(), handleCloseWindow(), handleLayoutChange(), persistDock()

### Community 108 - "Menu Bar"
Cohesion: 0.29
Nodes (3): barEl, {children}, openTabId

### Community 109 - "Menu Item"
Cohesion: 0.33
Nodes (5): handleClick(), handleKeydown(), {
        label,
        onClick,
        disabled = false,
        shortcut,
    }, menuBar, parentDropdown

### Community 110 - "Keyword Chip Drag"
Cohesion: 0.29
Nodes (5): calcDropInsert(), startBatchChipDrag(), onMove(), startChipDrag(), onMove()

### Community 112 - "MCP Save and Attribute Jobs"
Cohesion: 0.43
Nodes (6): attribute_job(), cancelled(), failed(), refresh(), save_job(), Shown

### Community 113 - "Tauri Capabilities"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 115 - "Install Entry States"
Cohesion: 0.50
Nodes (4): Entry, Absent, Current, Outdated

### Community 116 - "Save with Loader"
Cohesion: 0.67
Nodes (3): handleSave(), save(), saveWithLoader()

## Knowledge Gaps
- **75 isolated node(s):** `attributor`, `Terminal`, `UnknownClient`, `Ollama`, `Llamacpp` (+70 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 834 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `DbState` connect `SQLite Metadata Store` to `Tauri Command Entry Points`, `AI Attribution Pipeline`, `CSV Export Writer`, `Batch Save Backend`, `MCP Settings and Attribution Tools`, `MCP Metadata Arguments`, `MCP Preview and Save Tools`, `MCP Tool Dispatch`, `AI State and Commands`?**
  _High betweenness centrality (0.013) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `DbState` (e.g. with `attribute_batch()` and `save_metadata_batch()`) actually correct?**
  _`DbState` has 6 INFERRED edges - model-reasoned connections that need verification._
- **What connects `attributor`, `Terminal`, `UnknownClient` to the rest of the system?**
  _75 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Metadata Panel Editor` be split into smaller, more focused modules?**
  _Cohesion score 0.021505376344086023 - nodes in this community are weakly interconnected._
- **Why does `svelte` connect `Dialog Components` to `Metadata Panel Editor`, `Settings Section Types`, `Frontend Package Dependencies`, `Context Menu and Viewer`, `Main Page and App Actions`, `Dock Layout Drag and Split`, `Menu Bar`, `Menu Item`, `Root Layout Error Handling`, `Files Panel Selection`, `Dock Window`, `AI Settings Page`, `MCP Settings Page`, `Menu Tab Dropdown`, `App State Persistence`, `File Tree Component`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **Are the 32 inferred relationships involving `State` (e.g. with `ai_cancel()` and `ai_list_models()`) actually correct?**
  _`State` has 32 INFERRED edges - model-reasoned connections that need verification._
- **Should `Thumbnail Generation` be split into smaller, more focused modules?**
  _Cohesion score 0.061052631578947365 - nodes in this community are weakly interconnected._