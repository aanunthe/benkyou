use kanji_core::storage::UserStore;
use kanji_core::{decode_manifest, decode_pack, CurriculumManifest, JlptLevel, LevelPack};
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use kanji_core::storage::web::WebUserStore;
#[cfg(all(not(target_arch = "wasm32"), any(feature = "desktop", feature = "mobile")))]
use kanji_core::storage::sqlite::SqliteUserStore;

#[cfg(target_arch = "wasm32")]
pub static MANIFEST_ASSET: Asset = asset!("/assets/data/manifest.bin.gz");
#[cfg(target_arch = "wasm32")]
pub static PACK_N5_ASSET: Asset = asset!("/assets/data/pack_n5.bin.gz");
#[cfg(target_arch = "wasm32")]
pub static PACK_N4_ASSET: Asset = asset!("/assets/data/pack_n4.bin.gz");
#[cfg(target_arch = "wasm32")]
pub static PACK_N3_ASSET: Asset = asset!("/assets/data/pack_n3.bin.gz");
#[cfg(target_arch = "wasm32")]
pub static PACK_N2_ASSET: Asset = asset!("/assets/data/pack_n2.bin.gz");
#[cfg(target_arch = "wasm32")]
pub static PACK_N1_ASSET: Asset = asset!("/assets/data/pack_n1.bin.gz");

#[cfg(not(target_arch = "wasm32"))]
const EMBEDDED_MANIFEST: &[u8] = include_bytes!("../assets/data/manifest.bin.gz");
#[cfg(not(target_arch = "wasm32"))]
const EMBEDDED_PACK_N5: &[u8] = include_bytes!("../assets/data/pack_n5.bin.gz");
#[cfg(not(target_arch = "wasm32"))]
const EMBEDDED_PACK_N4: &[u8] = include_bytes!("../assets/data/pack_n4.bin.gz");
#[cfg(not(target_arch = "wasm32"))]
const EMBEDDED_PACK_N3: &[u8] = include_bytes!("../assets/data/pack_n3.bin.gz");
#[cfg(not(target_arch = "wasm32"))]
const EMBEDDED_PACK_N2: &[u8] = include_bytes!("../assets/data/pack_n2.bin.gz");
#[cfg(not(target_arch = "wasm32"))]
const EMBEDDED_PACK_N1: &[u8] = include_bytes!("../assets/data/pack_n1.bin.gz");

pub static KLEE_FONT_ASSET: Asset = asset!("/assets/fonts/KleeOne-JLPT.woff2");
pub static MAIN_CSS_ASSET: Asset = asset!("/assets/styles/main.css");
pub static ICON_SVG_ASSET: Asset = asset!(
    "/assets/icons/icon.svg",
    AssetOptions::builder().with_hash_suffix(false)
);
pub static ICON_192_ASSET: Asset = asset!(
    "/assets/icons/icon-192.png",
    AssetOptions::builder().with_hash_suffix(false)
);
pub static ICON_512_ASSET: Asset = asset!(
    "/assets/icons/icon-512.png",
    AssetOptions::builder().with_hash_suffix(false)
);
pub static APPLE_ICON_ASSET: Asset = asset!(
    "/assets/icons/apple-touch-icon.png",
    AssetOptions::builder().with_hash_suffix(false)
);
#[cfg(target_arch = "wasm32")]
#[allow(dead_code)]
pub static MANIFEST_WEB_ASSET: Asset = asset!(
    "/assets/pwa/manifest.webmanifest",
    AssetOptions::builder().with_hash_suffix(false)
);

#[cfg(target_arch = "wasm32")]
pub fn pack_asset(level: JlptLevel) -> &'static Asset {
    match level {
        JlptLevel::N5 => &PACK_N5_ASSET,
        JlptLevel::N4 => &PACK_N4_ASSET,
        JlptLevel::N3 => &PACK_N3_ASSET,
        JlptLevel::N2 => &PACK_N2_ASSET,
        JlptLevel::N1 => &PACK_N1_ASSET,
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn embedded_pack_bytes(level: JlptLevel) -> &'static [u8] {
    match level {
        JlptLevel::N5 => EMBEDDED_PACK_N5,
        JlptLevel::N4 => EMBEDDED_PACK_N4,
        JlptLevel::N3 => EMBEDDED_PACK_N3,
        JlptLevel::N2 => EMBEDDED_PACK_N2,
        JlptLevel::N1 => EMBEDDED_PACK_N1,
    }
}

/// Cross-platform curriculum loader:
/// - Web/PWA: lazily fetches SW-cached gzip packs via `read_asset_bytes`.
/// - Native/Mobile (Android, iOS, Desktop): decodes packs embedded directly into the binary
///   via `include_bytes!`, avoiding Android `aapt2` `.gz` stripping and missing asset-root issues.
pub async fn load_manifest() -> Result<CurriculumManifest, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let bytes = dioxus::asset_resolver::read_asset_bytes(&MANIFEST_ASSET)
            .await
            .map_err(|e| format!("failed to read manifest asset: {e}"))?;
        decode_manifest(&bytes).map_err(|e| format!("failed to decode manifest: {e}"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        decode_manifest(EMBEDDED_MANIFEST)
            .map_err(|e| format!("failed to decode embedded manifest: {e}"))
    }
}

pub async fn load_level_pack(level: JlptLevel) -> Result<LevelPack, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let asset = pack_asset(level);
        let bytes = dioxus::asset_resolver::read_asset_bytes(asset)
            .await
            .map_err(|e| format!("failed to read {level} pack asset: {e}"))?;
        decode_pack(&bytes).map_err(|e| format!("failed to decode {level} pack: {e}"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        decode_pack(embedded_pack_bytes(level))
            .map_err(|e| format!("failed to decode embedded {level} pack: {e}"))
    }
}

/// Initializes the appropriate offline persistent store for the current target platform.
/// Returns an optional user-facing warning if disk/browser storage failed or was rescued.
pub fn open_user_store() -> (Box<dyn UserStore>, Option<String>) {
    #[cfg(target_arch = "wasm32")]
    {
        let (store, warning) = WebUserStore::load_or_create_with_warning();
        (Box::new(store), warning)
    }
    #[cfg(all(not(target_arch = "wasm32"), any(feature = "desktop", feature = "mobile")))]
    {
        let err_detail = match app_data_db_path() {
            Some(path) => match SqliteUserStore::open(&path) {
                Ok(store) => return (Box::new(store), None),
                Err(e) => e.to_string(),
            },
            None => "could not resolve app data directory".to_string(),
        };
        (
            Box::new(
                SqliteUserStore::open_in_memory()
                    .expect("in-memory SQLite fallback must initialize"),
            ),
            Some(format!(
                "Storage unavailable ({err_detail}) — progress will not be saved after closing Benkyou."
            )),
        )
    }
    #[cfg(all(not(target_arch = "wasm32"), not(any(feature = "desktop", feature = "mobile"))))]
    {
        (Box::new(kanji_core::InMemoryUserStore::default()), None)
    }
}

#[cfg(all(not(target_arch = "wasm32"), any(feature = "desktop", feature = "mobile")))]
fn app_data_db_path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    {
        let ctx = ndk_context::android_context();
        if ctx.vm().is_null() || ctx.context().is_null() {
            return None;
        }
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let activity = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
        let path_str = (|| -> Option<String> {
            let files_dir = env
                .call_method(&activity, "getFilesDir", "()Ljava/io/File;", &[])
                .ok()?
                .l()
                .ok()?;
            let path_obj = env
                .call_method(&files_dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
                .ok()?
                .l()
                .ok()?;
            let path_jstr = jni::objects::JString::from(path_obj);
            let path: String = env.get_string(&path_jstr).ok()?.into();
            Some(path)
        })();
        let Some(path_str) = path_str else {
            let _ = env.exception_clear();
            return None;
        };
        let dir = std::path::PathBuf::from(path_str);
        let _ = std::fs::create_dir_all(&dir);
        Some(dir.join("benkyou_user.sqlite"))
    }
    #[cfg(target_os = "ios")]
    {
        let home = std::env::var("HOME").ok()?;
        let dir = std::path::PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("org.aanunthe.benkyou");
        let _ = std::fs::create_dir_all(&dir);
        Some(dir.join("benkyou_user.sqlite"))
    }
    #[cfg(all(not(target_os = "android"), not(target_os = "ios"), feature = "desktop"))]
    {
        let dirs = directories::ProjectDirs::from("org", "aanunthe", "benkyou")?;
        let dir = dirs.data_local_dir();
        let _ = std::fs::create_dir_all(dir);
        Some(dir.join("benkyou_user.sqlite"))
    }
    #[cfg(all(not(target_os = "android"), not(target_os = "ios"), not(feature = "desktop")))]
    {
        None
    }
}

/// Result of exporting a JSON backup file on the current platform.
#[allow(dead_code)]
pub enum ExportOutcome {
    PickerOpened(String),
    Downloaded(String),
    SavedToPath(String),
    Unavailable,
}

#[cfg(target_os = "ios")]
unsafe extern "C" {
    fn benkyou_ios_sync_reminders(json_utf8: *const std::ffi::c_char);
    fn benkyou_ios_export_json(
        filename_utf8: *const std::ffi::c_char,
        json_utf8: *const std::ffi::c_char,
    ) -> std::ffi::c_int;
    fn benkyou_ios_check_updates(url_utf8: *const std::ffi::c_char);
    fn benkyou_ios_consume_update_result() -> *mut std::ffi::c_char;
    fn benkyou_ios_free_string(ptr: *mut std::ffi::c_char);
    fn benkyou_ios_open_url(url_utf8: *const std::ffi::c_char) -> std::ffi::c_int;
}

/// Exports the backup JSON directly to the user's Files / save picker / Downloads.
pub fn export_backup_file(filename: &str, json: &str) -> ExportOutcome {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let Some(window) = web_sys::window() else {
            return ExportOutcome::Unavailable;
        };
        let Some(document) = window.document() else {
            return ExportOutcome::Unavailable;
        };
        let parts = js_sys::Array::new();
        parts.push(&wasm_bindgen::JsValue::from_str(json));
        let bag = web_sys::BlobPropertyBag::new();
        bag.set_type("application/json");
        let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &bag) else {
            return ExportOutcome::Unavailable;
        };
        let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
            return ExportOutcome::Unavailable;
        };
        let Ok(elem) = document.create_element("a") else {
            let _ = web_sys::Url::revoke_object_url(&url);
            return ExportOutcome::Unavailable;
        };
        let Ok(anchor) = elem.dyn_into::<web_sys::HtmlAnchorElement>() else {
            let _ = web_sys::Url::revoke_object_url(&url);
            return ExportOutcome::Unavailable;
        };
        anchor.set_href(&url);
        anchor.set_download(filename);
        anchor.click();
        let _ = web_sys::Url::revoke_object_url(&url);
        ExportOutcome::Downloaded(filename.to_string())
    }

    #[cfg(target_os = "android")]
    {
        let launched = with_android_activity(|env, activity| {
            let jname = env.new_string(filename).ok()?;
            let jjson = env.new_string(json).ok()?;
            let res = env
                .call_method(
                    activity,
                    "exportBackupToFiles",
                    "(Ljava/lang/String;Ljava/lang/String;)Z",
                    &[
                        jni::objects::JValue::Object(&jname),
                        jni::objects::JValue::Object(&jjson),
                    ],
                )
                .ok()?
                .z()
                .ok()?;
            Some(res)
        })
        .unwrap_or(false);
        if launched {
            ExportOutcome::PickerOpened(filename.to_string())
        } else {
            ExportOutcome::Unavailable
        }
    }

    #[cfg(target_os = "ios")]
    {
        let (Ok(c_name), Ok(c_json)) = (
            std::ffi::CString::new(filename),
            std::ffi::CString::new(json),
        ) else {
            return ExportOutcome::Unavailable;
        };
        let ok = unsafe { benkyou_ios_export_json(c_name.as_ptr(), c_json.as_ptr()) };
        if ok != 0 {
            ExportOutcome::PickerOpened(filename.to_string())
        } else {
            ExportOutcome::Unavailable
        }
    }

    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios"),
        feature = "desktop"
    ))]
    {
        let target_dir = directories::UserDirs::new()
            .and_then(|u| {
                u.download_dir()
                    .or_else(|| u.document_dir())
                    .or_else(|| Some(u.home_dir()))
                    .map(std::path::Path::to_path_buf)
            })
            .or_else(|| {
                directories::ProjectDirs::from("org", "aanunthe", "benkyou")
                    .map(|d| d.data_local_dir().to_path_buf())
            });
        let Some(dir) = target_dir else {
            return ExportOutcome::Unavailable;
        };
        if std::fs::create_dir_all(&dir).is_err() {
            return ExportOutcome::Unavailable;
        }
        let path = dir.join(filename);
        if std::fs::write(&path, json).is_ok() {
            ExportOutcome::SavedToPath(path.display().to_string())
        } else {
            ExportOutcome::Unavailable
        }
    }

    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios"),
        not(feature = "desktop")
    ))]
    {
        let _ = (filename, json);
        ExportOutcome::Unavailable
    }
}

/// Returns true on platforms where Benkyou can open a native file picker to restore a backup JSON.
pub fn supports_native_file_import() -> bool {
    cfg!(target_os = "android")
}

/// Launches the native file picker to select a backup JSON file for restore.
pub fn trigger_json_import() -> bool {
    #[cfg(target_os = "android")]
    {
        with_android_activity(|env, activity| {
            env.call_method(activity, "openBackupFromFiles", "()Z", &[])
                .ok()?
                .z()
                .ok()
        })
        .unwrap_or(false)
    }

    #[cfg(not(target_os = "android"))]
    {
        false
    }
}

/// Atomically consumes a backup JSON file selected via the Android document picker.
#[cfg(target_os = "android")]
pub fn consume_pending_import_json() -> Option<String> {
    with_android_activity(|env, activity| {
        let obj = env
            .call_method(activity, "consumePendingImportJson", "()Ljava/lang/String;", &[])
            .ok()?
            .l()
            .ok()?;
        if obj.is_null() {
            return None;
        }
        let jstr = jni::objects::JString::from(obj);
        let text: String = env.get_string(&jstr).ok()?.into();
        Some(text)
    })
}

/// Returns true on platforms that deliver offline OS-level local reminder notifications.
pub fn supports_native_notifications() -> bool {
    cfg!(any(target_os = "android", target_os = "ios"))
}

#[cfg(target_os = "android")]
fn with_android_activity<R>(
    f: impl FnOnce(&mut jni::JNIEnv<'_>, &jni::objects::JObject<'_>) -> Option<R>,
) -> Option<R> {
    let ctx = ndk_context::android_context();
    if ctx.vm().is_null() || ctx.context().is_null() {
        return None;
    }
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
    let res = f(&mut env, &activity);
    if res.is_none() {
        let _ = env.exception_clear();
    }
    res
}

/// Synchronizes offline recurring reminder notifications with the OS scheduler.
pub fn sync_native_reminders(payload: &kanji_core::NativeReminderPayload) {
    let Ok(json) = serde_json::to_string(payload) else {
        return;
    };

    #[cfg(target_os = "android")]
    {
        let enabled = payload.enabled;
        let _ = with_android_activity(|env, activity| {
            if enabled {
                let _ = env.call_method(activity, "requestNotificationPermissionIfNeeded", "()V", &[]);
                let _ = env.exception_clear();
            }
            let jjson = env.new_string(&json).ok()?;
            let arg = jni::objects::JValue::Object(&jjson);
            env.call_method(activity, "syncReminders", "(Ljava/lang/String;)V", &[arg])
                .ok()?;
            Some(())
        });
    }

    #[cfg(target_os = "ios")]
    {
        if let Ok(c_json) = std::ffi::CString::new(json) {
            unsafe {
                benkyou_ios_sync_reminders(c_json.as_ptr());
            }
        }
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = json;
    }
}

/// Pushes the active JLPT level's 4-hour Word of the Day pool to the Android home-screen widget.
pub fn sync_native_widget_pool(payload: &kanji_core::WidgetPoolPayload) {
    let Ok(json) = serde_json::to_string(payload) else {
        return;
    };

    #[cfg(target_os = "android")]
    {
        let _ = with_android_activity(|env, activity| {
            let jjson = env.new_string(&json).ok()?;
            let arg = jni::objects::JValue::Object(&jjson);
            env.call_method(activity, "syncWidgetPool", "(Ljava/lang/String;)V", &[arg])
                .ok()?;
            Some(())
        });
    }

    #[cfg(not(target_os = "android"))]
    {
        let _ = json;
    }
}

/// Returns the platform category used to pick release assets from GitHub Releases.
pub fn release_platform() -> kanji_core::ReleasePlatform {
    if cfg!(target_os = "android") {
        kanji_core::ReleasePlatform::Android
    } else if cfg!(target_os = "ios") {
        kanji_core::ReleasePlatform::Ios
    } else {
        kanji_core::ReleasePlatform::Other
    }
}

/// Syncs whether Android's predictive/hardware back callback should intercept Back presses.
#[cfg(target_os = "android")]
pub fn set_android_can_go_back(can_go_back: bool) {
    let _ = with_android_activity(|env, activity| {
        env.call_method(
            activity,
            "setCanGoBack",
            "(Z)V",
            &[jni::objects::JValue::Bool(u8::from(can_go_back))],
        )
        .ok()?;
        Some(())
    });
}

#[cfg(target_os = "android")]
fn trigger_android_update_check() -> bool {
    with_android_activity(|env, activity| {
        let jurl = env.new_string(kanji_core::GITHUB_LATEST_RELEASE_API).ok()?;
        env.call_method(
            activity,
            "checkForUpdatesAsync",
            "(Ljava/lang/String;)V",
            &[jni::objects::JValue::Object(&jurl)],
        )
        .ok()?;
        Some(())
    })
    .is_some()
}

#[cfg(target_os = "android")]
fn consume_android_update_result() -> Option<String> {
    with_android_activity(|env, activity| {
        let obj = env
            .call_method(
                activity,
                "consumePendingUpdateResult",
                "()Ljava/lang/String;",
                &[],
            )
            .ok()?
            .l()
            .ok()?;
        if obj.is_null() {
            return None;
        }
        let jstr = jni::objects::JString::from(obj);
        let text: String = env.get_string(&jstr).ok()?.into();
        Some(text)
    })
}

async fn fetch_latest_release_via_webview() -> Result<String, String> {
    let url_json = serde_json::to_string(kanji_core::GITHUB_LATEST_RELEASE_API)
        .map_err(|_| "invalid URL".to_string())?;
    let script = format!(
        r#"
const ctrl = new AbortController();
const timer = setTimeout(() => ctrl.abort(), 10000);
try {{
  const res = await fetch({url_json}, {{
    method: "GET",
    headers: {{ "Accept": "application/vnd.github+json" }},
    cache: "no-store",
    signal: ctrl.signal,
  }});
  if (!res.ok) return {{ ok: false, err: `HTTP ${{res.status}}` }};
  const body = await res.text();
  return body.length <= 524288
    ? {{ ok: true, body }}
    : {{ ok: false, err: "response too large" }};
}} catch (e) {{
  return {{ ok: false, err: (e && e.name) ? String(e.name) : "fetch failed" }};
}} finally {{
  clearTimeout(timer);
}}
"#
    );
    let val = document::eval(&script)
        .await
        .map_err(|_| "webview eval failed".to_string())?;
    if val.get("ok").and_then(serde_json::Value::as_bool) == Some(true) {
        val.get("body")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| "empty response".to_string())
    } else {
        let err = val
            .get("err")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("fetch failed");
        Err(err.to_string())
    }
}

/// Fetches the latest public GitHub Release JSON via a single read-only GET (zero user data sent).
pub async fn fetch_latest_release_json() -> Result<String, String> {
    #[cfg(target_os = "android")]
    {
        let mut native_err: Option<String> = None;
        if trigger_android_update_check() {
            let mut got_result = false;
            for _ in 0..80 {
                let _ = document::eval(
                    "await new Promise((r) => setTimeout(r, 200)); return true;",
                )
                .await;
                if let Some(raw) = consume_android_update_result() {
                    got_result = true;
                    if let Some(err) = raw.strip_prefix("__ERROR__:") {
                        native_err = Some(err.to_string());
                        break;
                    }
                    if raw == "__ERROR__" {
                        native_err = Some("native check failed".to_string());
                        break;
                    }
                    return Ok(raw);
                }
            }
            if !got_result {
                native_err = Some("timeout".to_string());
            }
        } else {
            native_err = Some("JNI unavailable".to_string());
        }

        match fetch_latest_release_via_webview().await {
            Ok(body) => Ok(body),
            Err(web_err) => Err(native_err.unwrap_or(web_err)),
        }
    }

    #[cfg(target_os = "ios")]
    {
        let c_url = std::ffi::CString::new(kanji_core::GITHUB_LATEST_RELEASE_API)
            .map_err(|_| "invalid URL".to_string())?;
        unsafe {
            benkyou_ios_check_updates(c_url.as_ptr());
        }
        let mut native_err: Option<String> = None;
        let mut got_result = false;
        for _ in 0..35 {
            let _ = document::eval("await new Promise((r) => setTimeout(r, 250)); return true;")
                .await;
            let ptr = unsafe { benkyou_ios_consume_update_result() };
            if !ptr.is_null() {
                got_result = true;
                let raw = unsafe {
                    let s = std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned();
                    benkyou_ios_free_string(ptr);
                    s
                };
                if raw == "__ERROR__" {
                    native_err = Some("native check failed".to_string());
                    break;
                }
                return Ok(raw);
            }
        }
        if !got_result {
            native_err = Some("timeout".to_string());
        }
        match fetch_latest_release_via_webview().await {
            Ok(body) => Ok(body),
            Err(web_err) => Err(native_err.unwrap_or(web_err)),
        }
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        fetch_latest_release_via_webview().await
    }
}

/// Opens an allowlisted Benkyou GitHub Releases URL in the device browser.
pub fn open_external_url(url: &str) -> bool {
    if !kanji_core::is_allowed_release_url(url) {
        return false;
    }

    #[cfg(target_os = "android")]
    {
        with_android_activity(|env, activity| {
            let jurl = env.new_string(url).ok()?;
            env.call_method(
                activity,
                "openExternalUrl",
                "(Ljava/lang/String;)Z",
                &[jni::objects::JValue::Object(&jurl)],
            )
            .ok()?
            .z()
            .ok()
        })
        .unwrap_or(false)
    }

    #[cfg(target_os = "ios")]
    {
        let Ok(c_url) = std::ffi::CString::new(url) else {
            return false;
        };
        unsafe { benkyou_ios_open_url(c_url.as_ptr()) != 0 }
    }

    #[cfg(target_arch = "wasm32")]
    {
        let Ok(url_json) = serde_json::to_string(url) else {
            return false;
        };
        let _ = document::eval(&format!(
            "window.open({url_json}, '_blank', 'noopener,noreferrer');"
        ));
        true
    }

    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    {
        #[cfg(target_os = "linux")]
        {
            std::process::Command::new("xdg-open")
                .arg(url)
                .spawn()
                .is_ok()
        }
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open").arg(url).spawn().is_ok()
        }
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("cmd")
                .args(["/C", "start", "", url])
                .spawn()
                .is_ok()
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            let _ = url;
            false
        }
    }
}

/// Atomically consumes a pending item ID delivered when tapping the home-screen widget.
pub fn consume_pending_open_item_id() -> Option<kanji_core::ItemId> {
    #[cfg(target_os = "android")]
    {
        let raw = with_android_activity(|env, activity| {
            env.call_method(activity, "consumePendingOpenItemId", "()I", &[])
                .ok()?
                .i()
                .ok()
        })?;
        if raw >= 0 {
            Some(kanji_core::ItemId::new(raw as u32))
        } else {
            None
        }
    }

    #[cfg(not(target_os = "android"))]
    {
        None
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn embedded_manifest_and_all_level_packs_decode_offline() {
        let manifest = decode_manifest(EMBEDDED_MANIFEST).expect("embedded manifest decodes");
        assert!(manifest.entries.len() >= 6000);
        let mut total_items = 0usize;
        for lvl in JlptLevel::ALL {
            let pack = decode_pack(embedded_pack_bytes(lvl)).expect("embedded pack decodes");
            assert_eq!(pack.level, lvl);
            assert!(!pack.items.is_empty());
            total_items += pack.items.len();
        }
        assert_eq!(total_items, manifest.entries.len());
    }
}
