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
#[allow(dead_code)]
pub static SW_JS_ASSET: Asset = asset!(
    "/assets/pwa/sw.js",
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
pub fn open_user_store() -> Box<dyn UserStore> {
    #[cfg(target_arch = "wasm32")]
    {
        Box::new(WebUserStore::load_or_create())
    }
    #[cfg(all(not(target_arch = "wasm32"), any(feature = "desktop", feature = "mobile")))]
    {
        if let Some(path) = app_data_db_path() {
            if let Ok(store) = SqliteUserStore::open(path) {
                return Box::new(store);
            }
        }
        Box::new(
            SqliteUserStore::open_in_memory()
                .expect("in-memory SQLite fallback must initialize"),
        )
    }
    #[cfg(all(not(target_arch = "wasm32"), not(any(feature = "desktop", feature = "mobile"))))]
    {
        Box::new(kanji_core::InMemoryUserStore::default())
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

/// Triggers a browser file download for JSON backup on Web/PWA.
#[cfg(target_arch = "wasm32")]
pub fn trigger_json_download(filename: &str, json: &str) -> bool {
    use wasm_bindgen::JsCast;
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(json));
    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type("application/json");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &bag) else {
        return false;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return false;
    };
    let Ok(elem) = document.create_element("a") else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    let Ok(anchor) = elem.dyn_into::<web_sys::HtmlAnchorElement>() else {
        let _ = web_sys::Url::revoke_object_url(&url);
        return false;
    };
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    true
}

#[cfg(not(target_arch = "wasm32"))]
pub fn trigger_json_download(_filename: &str, _json: &str) -> bool {
    false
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
