mod ai;
pub mod batch;
mod csv;
pub mod events;
pub mod folder;
mod keywords;
mod mcp;
mod photo;
mod store;
mod types;
mod update;

// Re-exports required by integration tests (tests/metadata_test.rs)
pub use types::{ReadResult, SaveRequest};

pub mod photo_metadata {
    pub use super::photo::{
        ensure, ensure_thumbnails, read_metadata, thumbnail_dir_exists, write_metadata, Metadata,
        Photo, Thumbnails,
    };
}

use batch::{cancel_batch, save_metadata_batch, BatchState};
use folder::{FileNode, FolderState, GenConfig, PhotoFolder};
use log::info;
use std::path::Path;
use tauri::Manager;
use tauri_plugin_log::TimezoneStrategy;
use tauri_plugin_prevent_default::Flags;

// Log line layout: `[date][time][LEVEL][target] message` — level (fixed 5-wide) before target.
const LOG_TS_FORMAT: &[time::format_description::FormatItem<'_>] =
    time::macros::format_description!("[[[year]-[month]-[day]][[[hour]:[minute]:[second]]");

/// Current UTC timestamp formatted as `[YYYY-MM-DD][HH:MM:SS]` for a log line.
fn log_timestamp() -> String {
    TimezoneStrategy::UseUtc.get_now().format(&LOG_TS_FORMAT).unwrap_or_default()
}

/// ANSI SGR foreground color per level — applied to the colored stdout target only (the file stays plain).
fn level_ansi(level: log::Level) -> &'static str {
    match level {
        log::Level::Error => "1;31", // bold red
        log::Level::Warn => "33",    // yellow
        log::Level::Info => "32",    // green
        log::Level::Debug => "36",   // cyan
        log::Level::Trace => "90",   // bright black
    }
}

// ── Tauri command mirrors ─────────────────────────────────────────────────

#[tauri::command]
fn search_keywords(query: String, limit: Option<usize>) -> Vec<String> {
    keywords::search_keywords_impl(query, limit)
}

/// Best-effort OS UI language as a BCP-47 tag (e.g. "ru-RU"). Used once on first launch to pick a
/// default interface language. Returns "en" when the OS locale is unavailable; never errors for the
/// merely-absent case and never panics across the IPC boundary.
#[tauri::command]
fn detect_os_locale() -> Result<String, String> {
    match sys_locale::get_locale() {
        Some(tag) => Ok(tag),
        None => {
            log::warn!("detect_os_locale: OS locale unavailable, defaulting to en");
            Ok("en".to_string())
        }
    }
}

#[tauri::command]
fn read_metadata(path: String) -> Result<ReadResult, String> {
    let meta = photo::read_metadata(path)?;
    Ok(ReadResult {
        title: meta.title,
        description: meta.description,
        keywords: meta.keywords,
        categories: meta.category,
        release_filename: String::new(),
    })
}

/// The editor's Save. The file is written off the main thread, so the window stays responsive and can show its loader.
#[tauri::command]
async fn save_metadata(
    metadata: SaveRequest,
    state: tauri::State<'_, store::DbState>,
) -> Result<String, String> {
    let db = state.share();
    tokio::task::spawn_blocking(move || save_metadata_impl(metadata, &db))
        .await
        .map_err(|e| e.to_string())?
}

/// The Save button's path, shared with the MCP `save_metadata` tool: write the file (renaming it if the stem changed), then sync the store record. Returns the final path.
pub(crate) fn save_metadata_impl(metadata: SaveRequest, state: &store::DbState) -> Result<String, String> {
    // Single-file save delegates to the same per-file path used by every batch item,
    // so the result is identical whether saved alone or as part of a batch.
    let old_path = metadata.filepath.clone();
    let stored = store::StoredMetadata {
        title: metadata.title.clone(),
        description: metadata.description.clone(),
        keywords: metadata.keywords.clone(),
        categories: metadata.categories.clone(),
        release_filename: metadata.release_filename.clone(),
        editorial: metadata.editorial,
        mature_content: metadata.mature_content,
        illustration: metadata.illustration,
    };
    let final_path = batch::save_one(metadata)?;
    // After the file write, refresh the store record and mark it synced (FR-016).
    state.sync_after_save(&old_path, &final_path, &stored);
    Ok(final_path)
}

/// Clears a photo's metadata: the file is written as Save writes it with every field empty (the title, description, keywords and categories leave its EXIF, IPTC and XMP), checked to hold none of them any more, and only then is the store record, release file name and flags included, reset to match. The file keeps its name.
///
/// # Errors
///
/// Returns an error when the file cannot be written, still holds metadata afterwards, or the store record cannot be reset.
pub(crate) fn clear_metadata_impl(path: &str, state: &store::DbState) -> Result<(), String> {
    let stem = Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    let empty = SaveRequest {
        filepath: path.to_string(),
        filename: stem.to_string(),
        title: String::new(),
        description: String::new(),
        keywords: Vec::new(),
        categories: String::new(),
        release_filename: String::new(),
        editorial: false,
        mature_content: false,
        illustration: false,
    };
    let written = batch::save_one(empty)?;
    let left = photo::read_metadata(written.clone())?;
    if !left.title.is_empty() || !left.description.is_empty() || !left.keywords.is_empty() || !left.category.is_empty() {
        return Err("the file still holds metadata after clearing".into());
    }
    state.replace_synced(&written, &store::StoredMetadata::default())
}

/// The editor's Clear button: removes the photo's metadata from the file and from the app's store.
#[tauri::command]
async fn clear_metadata(path: String, state: tauri::State<'_, store::DbState>) -> Result<(), String> {
    let db = state.share();
    tokio::task::spawn_blocking(move || clear_metadata_impl(&path, &db))
        .await
        .map_err(|e| e.to_string())?
}

/// On-demand single-photo generation: produce the requested size(s) and return both cache paths.
/// Used by the viewer (high) and lazy list previews (low); CPU work runs off the UI thread.
/// An explicit viewer-open uses this regardless of the folder scope (FR-017).
#[tauri::command]
async fn cache_thumbnail(path: String, low: bool, high: bool) -> Result<photo::Thumbnails, String> {
    tokio::task::spawn_blocking(move || photo::ensure(std::path::Path::new(&path), low, high))
        .await
        .map_err(|e| e.to_string())?
}

/// Whether the `_thumbnail` cache folder still exists for an opened folder. The UI calls this when
/// switching to a thumbnail view so a cache deleted on disk can be detected and regenerated.
#[tauri::command]
fn thumbnail_dir_exists(path: String, recursive: bool) -> bool {
    photo::thumbnail_dir_exists(Path::new(&path), recursive)
}

#[tauri::command]
async fn scan_folder(
    app: tauri::AppHandle,
    state: tauri::State<'_, FolderState>,
    path: String,
    gen: GenConfig,
) -> Result<FileNode, String> {
    PhotoFolder::rescan(&app, state.inner(), Path::new(&path), gen).await
}

#[tauri::command]
async fn open_folder_path(
    app: tauri::AppHandle,
    state: tauri::State<'_, FolderState>,
    path: String,
    gen: GenConfig,
) -> Result<FileNode, String> {
    PhotoFolder::open(&app, state.inner(), Path::new(&path), gen).await
}

#[tauri::command]
async fn open_folder(
    app: tauri::AppHandle,
    state: tauri::State<'_, FolderState>,
    gen: GenConfig,
) -> Result<Option<FileNode>, String> {
    use tauri_plugin_dialog::DialogExt;

    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |result| {
        let _ = tx.send(result);
    });
    let Some(folder) = rx.await.map_err(|e| e.to_string())? else {
        info!("open_folder: cancelled");
        return Ok(None);
    };
    let path = folder.into_path().map_err(|e| e.to_string())?;
    info!("open_folder: {}", path.display());
    let node = PhotoFolder::open(&app, state.inner(), &path, gen).await?;
    Ok(Some(node))
}

// ── App entry ─────────────────────────────────────────────────────────────

/// Runs the MCP stdio bridge (`attributor --mcp`) instead of the app and returns the exit code.
pub fn run_mcp_bridge() -> i32 {
    mcp::run_bridge()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Registered first: a second launch focuses the existing window instead of
        // opening another instance.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .manage(FolderState::default())
        .manage(BatchState::default())
        .manage(ai::AiState::default())
        .manage(mcp::McpState::default())
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(if cfg!(debug_assertions) {
                    log::LevelFilter::Trace
                } else {
                    log::LevelFilter::Info
                })
                // Per-target formatting: neutralize the shared format, then format each target itself —
                // stdout gets ANSI colors, the log file stays plain (no escape codes).
                .clear_format()
                .clear_targets()
                .target(
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout).format(
                        |out, message, record| {
                            let level = record.level();
                            out.finish(format_args!(
                                "{}[\x1b[{}m{:<5}\x1b[0m][{}] {}",
                                log_timestamp(),
                                level_ansi(level),
                                level,
                                record.target(),
                                message
                            ));
                        },
                    ),
                )
                .target(
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
                        file_name: Some("attributor".into()),
                    })
                    .format(|out, message, record| {
                        out.finish(format_args!(
                            "{}[{:<5}][{}] {}",
                            log_timestamp(),
                            record.level(),
                            record.target(),
                            message
                        ));
                    }),
                )
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_prevent_default::Builder::new()
            .with_flags(Flags::all().difference(Flags::RELOAD))
            .build())
        .setup(|app| {
            // Open the intermediate metadata store in the app-data dir; degrades to direct file
            // access on any error so editing always works (FR-021).
            match app.path().app_data_dir() {
                Ok(dir) => {
                    std::fs::create_dir_all(&dir).ok();
                    app.manage(store::DbState::open(&dir.join("metadata.db")));
                }
                Err(e) => {
                    log::error!("app_data_dir unavailable: {e}; metadata store disabled");
                    app.manage(store::DbState::disabled());
                }
            }
            // Sealed AI credentials live in the local (non-roaming) data dir; without it ChatGPT sign-in is unavailable.
            match app.path().app_local_data_dir() {
                Ok(dir) => app.state::<ai::AiState>().set_storage_dir(dir.join("secrets")),
                Err(e) => log::error!("app_local_data_dir unavailable: {e}; ChatGPT sign-in disabled"),
            }
            // After the metadata store: MCP tools use it as soon as the server accepts connections.
            mcp::init(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            read_metadata,
            save_metadata,
            clear_metadata,
            save_metadata_batch,
            cancel_batch,
            store::open_metadata,
            store::store_metadata,
            store::revert_to_file,
            store::apply_metadata_source,
            csv::pick_export_dir,
            csv::export_csv,
            update::check_for_update,
            cache_thumbnail,
            thumbnail_dir_exists,
            open_folder,
            open_folder_path,
            scan_folder,
            search_keywords,
            detect_os_locale,
            ai::ai_status,
            ai::ai_list_models,
            ai::ai_set_api_key,
            ai::ai_has_api_key,
            ai::ai_cancel,
            ai::chatgpt_login,
            ai::chatgpt_logout,
            ai::chatgpt_account,
            ai::ollama_pull_model,
            ai::install_ollama,
            ai::attribute_photo,
            ai::attribute_batch,
            mcp::mcp_get_config,
            mcp::mcp_set_config,
            mcp::mcp_regenerate_token,
            mcp::mcp_activity,
            mcp::mcp_clear_activity,
            mcp::mcp_ui_ready,
            mcp::mcp_ui_reply,
            mcp::mcp_clients,
            mcp::mcp_install_client,
            mcp::mcp_uninstall_client,
            mcp::mcp_client_snippet,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_removes_the_metadata_from_the_file_and_the_store() {
        let dir = std::env::temp_dir().join(format!("attributor-clear-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = store::DbState::open(&dir.join("metadata.db"));
        let images = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test_images");
        for (source, name) in [
            ("test_img_exif.jpg", "photo.edit.jpg"),
            ("1662451436_803a15.png", "stock.png"),
            ("1662451436_e25f90.webp", "stock.webp"),
        ] {
            let path = dir.join(name);
            std::fs::copy(images.join(source), &path).unwrap();
            let p = path.to_string_lossy().into_owned();
            let stem = Path::new(name).file_stem().unwrap().to_string_lossy().into_owned();
            save_metadata_impl(
                SaveRequest {
                    filepath: p.clone(),
                    filename: stem,
                    title: "Title".into(),
                    description: "Description".into(),
                    keywords: vec!["one".into(), "two".into()],
                    categories: "Nature".into(),
                    release_filename: "release.pdf".into(),
                    editorial: true,
                    mature_content: false,
                    illustration: true,
                },
                &db,
            )
            .unwrap();
            let written = photo::read_metadata(p.clone()).unwrap();
            assert_eq!((written.title.as_str(), written.category.as_str()), ("Title", "Nature"), "{name}");

            clear_metadata_impl(&p, &db).unwrap();
            let cleared = photo::read_metadata(p.clone()).unwrap();
            assert!(cleared.title.is_empty() && cleared.description.is_empty() && cleared.keywords.is_empty() && cleared.category.is_empty(), "{name}: {cleared:?}");
            assert_eq!(db.fetch(&p), Some(store::StoredMetadata::default()), "{name}");
            assert!(path.is_file(), "{name} keeps its name");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
