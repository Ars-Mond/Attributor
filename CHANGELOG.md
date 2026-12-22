# Changelog

## [1.6.1] - 2026-12-22

### Added
- **Linux ARM64 builds** — releases now include DEB, RPM and AppImage packages and a plain binary for 64-bit ARM Linux (for example Raspberry Pi 4 and 5), next to the x86-64 ones.

### Changed
- The notes of a GitHub release list its downloads in a table by platform and architecture, with a hint on which file to pick.

## [1.6.0] - 2026-12-15

### Added
- **Thumbnail strip in batch mode** — every file of the batch is shown as a thumbnail above the keywords. Hovering a keyword highlights the files that have it, and hovering a thumbnail dims the keywords that file lacks.
- **Per-file keywords in batch mode** — click a keyword to add it to single files or take it off them on the strip, or click a thumbnail to edit that file alone: its own keywords, the ones other files have (added with one click), and everything typed, pasted or picked goes to that file only. A keyword can also be dragged onto a thumbnail, and clicking a thumbnail shows the file in the View panel.
- **Removed** row in batch mode: keywords removed from every file stay there until the batch is saved and can be restored with the files they had. A line under the keywords sums up the unsaved keyword changes.

### Changed
- A batch keyword that only some files have shows a counter (for example `3/6`) and a fill of the same share instead of the grey dashed chip with a dot; **Add to all files** in the keyword's status line replaces the dot.
- **Clear** in batch mode moves every keyword to the **Removed** row instead of dropping them at once.

### Fixed
- The keyword order set by dragging in batch mode is now written to the files: dragged and added keywords take the place the batch order gives them, the other keywords keep each file's own order, and a file whose keywords were not touched is written back unchanged. Before, dragging in batch mode changed nothing in the files.

## [1.5.0] - 2026-11-01

### Added
- **Clear** button in the editor (red, left of the attribute button): removes the title, description, keywords and categories from the image file, with its whole XMP block, and deletes the photo's metadata kept in the app, including the release file name and the flags. It is enabled only when the file holds such metadata, and asks for confirmation first.

### Changed
- Saving a photo with **Save Changes**, `Ctrl+S` or the unsaved-changes prompt shows a progress bar and freezes the app until the file is written; the file is written off the main thread, so the window keeps drawing. Auto-save still runs in the background.

### Fixed
- Edits typed while a photo is being saved (for example during an auto-save) stay pending instead of being marked as saved, and opening another photo during an auto-save no longer mixes the two photos up in the editor.
- Saving a PNG or WebP photo with every field emptied now removes the metadata from the file; before, the old values stayed in its XMP.
- Saving metadata into a WebP file that came with XMP in a simple (VP8 or VP8L) container, as stock sites deliver them, now replaces the old values instead of leaving them in place.

## [1.4.1] - 2026-10-25

### Added
- **Copy link** in the ChatGPT sign-in window, to sign in from a browser other than the default one. The sign-in also keeps waiting when no browser could be opened, so the copied link still works.

## [1.4.0] - 2026-10-25

### Added
- **MCP server for AI assistants** — while Attributor is open, Claude Desktop, Claude Code and ChatGPT / Codex can work with it through the Model Context Protocol: see what is open, open a folder, show images to you, read metadata and previews, change metadata of one photo or a batch, save it into the files exactly like the **Save** button (with the same checks), revert photos or resolve conflicts, run AI attribution with the configured provider, and read or change settings. Long saves and attributions run as jobs the assistant can follow and cancel.
- New **Settings → MCP** page: turn the server on, see its address (`http://127.0.0.1:47821/mcp` by default) and access token, change the port, issue a new token, allow or forbid AI-settings changes, install Attributor into Claude Desktop, Claude Code and ChatGPT / Codex with one click (or copy the entry for manual setup), and follow the recent calls.
- The server accepts connections only from this computer and only with the access token, and refuses requests from web pages. MCP settings, API keys and the ChatGPT sign-in are never available to assistants, and AI settings change only after you allow it. Claude Desktop connects through the app itself started as a local bridge (`attributor --mcp`). Installing merges Attributor's entry into the client's configuration file, keeps everything else and saves the previous file as `.attributor-backup`.

### Fixed
- The Hierarchy panel's view mode (Table / Content / Icons) and layout direction are remembered between launches instead of returning to the defaults.
- Saving a photo whose name contains a dot (e.g. `IMG_1.edit.jpg`), alone or in a batch, no longer renames the file by cutting its name at the last dot; only an image extension typed into the file name is dropped.
- Opening a photo for the first time no longer overwrites metadata stored for it at the same moment by another operation.

## [1.3.0] - 2026-10-24

### Added
- **More AI providers** — besides Ollama, auto-attribution now works with the local servers **llama.cpp** (`llama-server`), **LM Studio**, **Jan**, **vLLM** and **Unsloth** (Studio / Desktop) through their OpenAI-compatible APIs, and with the cloud **OpenAI API**, **ChatGPT** (your Plus/Pro plan via the official *Sign in with ChatGPT*) and **Claude API**. Pick the provider in **Settings → AI attribution**; each provider keeps its own address, key and active model.
- API keys are stored in the operating system's credential store (never in the settings file); ChatGPT tokens are kept in a file encrypted with a key from that store.
- LM Studio is started on demand through its `lms` CLI, like Ollama.
- Model profiles now belong to a provider, so each provider can have its own prompt, thinking mode and run options (and its own `base` fallback profile). Profiles of the **Base** pseudo-provider apply to every provider; the most specific profile wins (the provider's profile for the model, a Base profile for the model, the provider's `base`, then Base's `base`).
- **Duplicate** a model profile (the copy opens as a new profile with a numbered name, e.g. *Base 2*) and **reorder** profiles by dragging the grip to the left of the name.

### Changed
- **Settings → Ollama** is now **Settings → AI attribution** (with a provider selector at the top), and **Ollama Models** is now **Model profiles**. Existing Ollama settings and profiles are carried over unchanged.
- The attribute button names the active provider (e.g. *Attribute via LM Studio*).
- Providers other than Ollama receive the photo as a JPEG downscaled to 1568 px with the EXIF orientation applied; Ollama still receives the original file.
- When no profile matches the active model, the built-in stock-metadata prompt is used instead of a short placeholder.
- New default model profiles (first run and **Reset to defaults**): **Base** for all providers with thinking off, Ollama's fallback renamed **Base Ollama**, and the **Gemma4 Cloud** prompt gains two title/description rules (no leading article; how to reflect an obvious visual effect).

## [1.2.0] - 2026-07-02

### Added
- **Update check** — check GitHub for a newer version from **Help → Check for updates**, and (optionally) quietly on startup via the new **"Check for updates on startup"** setting; the app notifies you when a newer release is available and links to the download page. It never downloads or installs automatically, and pre-release suffixes (e.g. `-beta.2`) are ignored when comparing versions.

## [1.1.0] - 2026-07-01

### Added
- **CSV export** — export the app's stored metadata to CSV spreadsheets, one file per photo-stock, into a folder you choose (**File → Export to CSV**). Each photo-stock is configured as a preset in **Settings → CSV Export**: a display name, a unique file-name identifier (used as the CSV file name), a per-preset column delimiter (comma / semicolon / tab), and an ordered, add/remove/reorder field list. Each field maps a CSV column to an app value — none (with a constant default value), file name, title, description, keywords, category, release filename, or the editorial / mature-content / illustration flags (with a yes/no vs true/false format). The export scope is the current selection, or every photo in the current folder (excluding sub-folders) when nothing is selected; values come only from the metadata store, and photos without a stored record are skipped and reported.
- Ready-to-use default CSV presets for **Shutterstock**, **iStock**, **Adobe Stock**, and **Envato**.

## [1.0.0] - 2026-06-30

First stable release.

### Added
- **AI auto-attribution (Ollama)** — generate title, description, keywords, categories, and content flags (editorial / mature content / illustration) from a local Ollama vision model; single-photo and batch modes with a cancelable, blocking progress overlay; installed/local/cloud model picker, per-model profiles (prompt + parameters), a configurable response-format heading, and one-click Ollama install / model pull
- **Local SQLite metadata store** — metadata is kept in an app database as you work (new "in app" file status); **Save** writes it into the image file, **Reset** reverts the photo to the file; external file changes are detected via a content fingerprint (size + mtime + xxHash) and resolved with a keep-app-or-file prompt (single and batch apply-to-all)
- **Russian UI localization** — full English / Russian interface, switchable in settings and auto-detected from the OS on first run
- **Appearance settings** — Light / Dark / System theme and adjustable interface font size
- **Configurable keyboard shortcuts** — view and rebind shortcuts, including the file-navigation arrows
- **Attribution flags** — Editorial / Mature content / Illustration, filled by AI attribution and kept in the app store
- **Configurable photo & thumbnail caching** — per-view caching options with optional lazy generation
- **Single-instance** — launching the app a second time focuses the existing window instead of opening a new one
- Stock keyword presets moved into an on-demand popup opened from an icon button next to the keyword input

### Changed
- Metadata now flows through the local store: edits and AI results are saved to the app database first and committed to the image file on **Save** (previously every edit wrote the file directly)
- The footer Cancel control is now **Reset** (reverts the photo to the file) and asks for confirmation
- Frontend logging is routed through the Tauri log plugin (no `console.*`)

## [0.3.0] - 2026-03-28

### Added
- Multi-select files in the file browser for batch metadata editing
- Batch keyword editing: shows which files contain each keyword; promote (●) and remove (×) per-keyword controls
- Batch keywords: drag-to-reorder, copy/paste buttons, comma-separated bulk input
- Alt+click on a file in batch mode previews it in the viewer without changing selection
- Table, Content, and Icons view modes for the file browser with vertical / horizontal layout toggle
- Icons view: full-bleed images filling the cell, hover overlay with filename tooltip
- Word and character count shown below title and description fields; keyword count shown in the keywords header
- About dialog with app version (read from `tauri.conf.json` at runtime), description, and license
- Custom right-click context menu (Copy / Paste) for all text input and textarea fields
- Reusable `MarkdownPopup` component: renders Markdown with configurable size (supports px, %, vh, vw, etc.), position, and fully styled action buttons
- Help dialog loading `Help.md` via `MarkdownPopup`

### Changed
- FilesPanel view preferences (mode, layout, sort) extracted into a persistent Svelte store
- Icon selection highlight switched from box-shadow to outline so it remains visible over images
- Closed dock panels now restore to their original position and size when re-opened

### Fixed
- Icon selection highlight was hidden beneath the photo — replaced with `outline: 2px solid` overlay

## [0.2.1] - 2026-03-23

### Fixed
- Apostrophes and special characters (e.g. `mother's day`) in keywords now preserved correctly
  — XMP parser now accumulates text per `<rdf:li>` element and handles `Event::GeneralRef`
  for proper XML entity resolution (`&apos;` → `'`, `&amp;` → `&`, etc.)
- Duplicate keywords from XMP files are now filtered on read

### Added
- Log file output: logs are saved to `%AppData%\Local\loc.am.attributor\logs\attributor.log` (example, windows)
- Frontend errors and uncaught exceptions forwarded to Tauri log backend


## [0.2.0] - 2026-03-22

### Added
- Light / Dark theme switcher with persistent selection
  — Themes defined via CSS custom properties; new themes can be added in `_themes.scss`
  — Window frame follows selected theme via Tauri `setTheme()`
- Theme switcher dropdown in the viewer toolbar (top-right corner)
- Persist description textarea height across sessions
- Persist collapsible sections state (Stock Keywords, Optional) across sessions
- Fuzzy keyword autocomplete with suggestions dropdown (arrow-key navigation)
- Clipboard copy / paste for keyword list
- Keyword drag & drop reordering

### Changed
- Window is hidden on startup and shown only after full UI initialization (theme, panels, last file) to prevent flash of unstyled content


## [0.1.2] - 2026-03-21

### Added
- Session restore: window size, panel widths, last opened folder and file
  are saved and restored on next launch
- Keyword preset groups (Nature, People, Urban, Concepts, Animals, Seasons)
- Keywords suggestions extracted into a separate `KeywordSuggestions` component

### Changed
- Stock keywords presets section layout reworked


## [0.1.1] - 2026-03-20

### Added
- Minimum window size enforced (1280 × 720)
- Context menu disabled globally
- File navigation with Arrow Up / Down keys
- Arrow key navigation inside keyword suggestions popup works independently of file-panel navigation

### Fixed
- Folder dialog no longer freezes the UI (runs on a separate thread)
- Atomic file write to prevent data loss on save (TOCTOU fix)
- Critical data loss bug in PNG XMP write (`set_png_xmp`)


## [0.1.0] - 2026-03-16

### Added
- Initial release
- Three-panel layout: Metadata editor · Image viewer · File browser
- XMP metadata read / write for JPEG, PNG, WebP
- Fields: filename (rename on save), title, description, keywords, categories, release filename
- Auto-save toggle with 1-second debounce
- Unsaved changes dialog when switching files
- File-gone toast when the open file is deleted or renamed externally
- Resizable panels with persisted widths
- Folder watcher with debounced refresh
