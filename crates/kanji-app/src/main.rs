mod components;
mod platform;
mod state;
mod views;

use dioxus::prelude::*;
use kanji_core::{parse_github_release_status, CurriculumCache, JlptLevel};
use state::{AppRoute, AppState};
use views::conjugation::ConjugationView;
use views::dashboard::DashboardView;
use views::learn::LearnView;
use views::levels::LevelsView;
use views::onboarding::OnboardingView;
use views::practice::PracticeView;
use views::reading::ReadingView;
use views::settings::SettingsView;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut state = AppState::init();

    // Install lightweight JS bridges for Android Back presses and async update notifications.
    use_effect(move || {
        let _ = document::eval(
            r#"
if (!window.__benkyouBridges) {
  window.__benkyouBridges = true;
  window.__benkyouPendingBack = false;
  window.__benkyouBackWaiter = null;
  window.__benkyouDispatchBack = () => {
    if (window.__benkyouBackWaiter) {
      const w = window.__benkyouBackWaiter;
      window.__benkyouBackWaiter = null;
      w(true);
    } else {
      window.__benkyouPendingBack = true;
    }
  };
  window.__benkyouWaitForBack = () => new Promise((resolve) => {
    if (window.__benkyouPendingBack) {
      window.__benkyouPendingBack = false;
      resolve(true);
    } else {
      window.__benkyouBackWaiter = resolve;
    }
  });

  window.__benkyouUpdateReady = false;
  window.__benkyouUpdateWaiter = null;
  window.__benkyouDispatchUpdate = () => {
    if (window.__benkyouUpdateWaiter) {
      const w = window.__benkyouUpdateWaiter;
      window.__benkyouUpdateWaiter = null;
      w(true);
    } else {
      window.__benkyouUpdateReady = true;
    }
  };
  window.__benkyouWaitForUpdate = () => new Promise((resolve) => {
    if (window.__benkyouUpdateReady) {
      window.__benkyouUpdateReady = false;
      resolve(true);
      return;
    }
    let settled = false;
    const finish = (ok) => {
      if (settled) return;
      settled = true;
      window.__benkyouUpdateWaiter = null;
      clearTimeout(timer);
      resolve(ok);
    };
    const timer = setTimeout(() => finish(false), 8000);
    window.__benkyouUpdateWaiter = () => finish(true);
  });

  window.__benkyouNativeReady = false;
  window.__benkyouNativeWaiter = null;
  window.__benkyouDispatchNative = () => {
    if (window.__benkyouNativeWaiter) {
      const w = window.__benkyouNativeWaiter;
      window.__benkyouNativeWaiter = null;
      w(true);
    } else {
      window.__benkyouNativeReady = true;
    }
  };
  window.__benkyouWaitForNative = () => new Promise((resolve) => {
    if (window.__benkyouNativeReady) {
      window.__benkyouNativeReady = false;
      resolve(true);
    } else {
      window.__benkyouNativeWaiter = resolve;
    }
  });
}
"#,
        );
    });

    // Boot offline manifest & N5 pack lazily; optionally run one silent read-only update check.
    use_future(move || async move {
        match platform::load_manifest().await {
            Ok(manifest) => {
                state.cache.set(CurriculumCache::new(manifest.clone()));
                state.manifest.set(Some(manifest));
                match platform::load_level_pack(JlptLevel::N5).await {
                    Ok(n5) => {
                        state.cache.write().insert_pack(n5);
                    }
                    Err(err) => {
                        state.load_error.set(Some(err));
                    }
                }
                state.sync_widget_pool();
                state.sync_native_reminders();
                if state.preferences.read().onboarding_completed {
                    if let Some(item_id) = platform::consume_pending_open_item_id() {
                        state.open_word_item(item_id);
                    }
                }
            }
            Err(err) => {
                state.load_error.set(Some(err));
            }
        }

        let should_check = {
            let prefs = state.preferences.read();
            prefs.onboarding_completed
                && prefs.auto_check_updates
                && !*state.update_check_busy.read()
        };
        if should_check {
            state.update_check_busy.set(true);
            if let Some(raw) = platform::fetch_latest_release_json().await {
                if let Ok(Some(info)) = parse_github_release_status(
                    &raw,
                    env!("CARGO_PKG_VERSION"),
                    platform::release_platform(),
                ) {
                    state.available_update.set(Some(info));
                }
            }
            state.update_check_busy.set(false);
        }
    });

    // Sync Android predictive/hardware back callback enablement with the in-app route stack.
    #[cfg(target_os = "android")]
    use_effect(move || {
        let can_back = state.can_go_back();
        platform::set_android_can_go_back(can_back);
    });

    // Handle Android Back button presses by popping the in-app route stack.
    #[cfg(target_os = "android")]
    use_future(move || async move {
        loop {
            let eval = document::eval(
                "return window.__benkyouWaitForBack ? await window.__benkyouWaitForBack() : false;",
            );
            match eval.await {
                Ok(val) if val.as_bool() == Some(true) => {
                    let _ = state.go_back();
                }
                Ok(_) => {
                    let _ = document::eval(
                        "await new Promise((r) => setTimeout(r, 150)); return true;",
                    )
                    .await;
                }
                Err(_) => break,
            }
        }
    });

    // Handle Android pending widget taps or imported backups on resume AND direct native dispatch (split-screen safe).
    #[cfg(target_os = "android")]
    use_future(move || async move {
        loop {
            let eval = document::eval(
                r#"
return await new Promise((resolve) => {
  let done = false;
  const finish = () => {
    if (done) return;
    done = true;
    document.removeEventListener("visibilitychange", onVis);
    window.removeEventListener("focus", finish);
    if (window.__benkyouNativeWaiter === onNative) {
      window.__benkyouNativeWaiter = null;
    }
    setTimeout(() => resolve(true), 120);
  };
  const onVis = () => {
    if (!document.hidden) finish();
  };
  const onNative = () => finish();
  if (window.__benkyouNativeReady) {
    window.__benkyouNativeReady = false;
    resolve(true);
    return;
  }
  window.__benkyouNativeWaiter = onNative;
  document.addEventListener("visibilitychange", onVis);
  window.addEventListener("focus", finish, { once: true });
});
"#,
            );
            if eval.await.is_err() {
                break;
            }
            if state.preferences.read().onboarding_completed {
                if let Some(item_id) = platform::consume_pending_open_item_id() {
                    state.open_word_item(item_id);
                }
            }
            if let Some(raw_json) = platform::consume_pending_import_json() {
                match state.import_backup_json(&raw_json) {
                    Ok(()) => state.set_banner("Backup restored from file.", false),
                    Err(err) => state.set_banner(format!("Could not restore backup: {err}"), true),
                }
            }
        }
    });

    // Register root-scoped Service Worker on Web/PWA for offline iOS Home Screen use.
    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = document::eval(
                "if ('serviceWorker' in navigator) { navigator.serviceWorker.register('./sw.js', { scope: './' }).catch(() => {}); }",
            );
        }
    });

    // Cross-platform desktop/web keyboard shortcuts (1-4 ratings, Enter advance, Escape close)
    // guarded so typing inside inputs, textareas, selects, or IME composition is never intercepted.
    use_effect(move || {
        let _ = document::eval(
            r#"
if (!window.__benkyouKbd) {
  window.__benkyouKbd = true;
  window.addEventListener("keydown", (e) => {
    if (e.defaultPrevented || e.isComposing || e.metaKey || e.ctrlKey || e.altKey) return;
    const ae = document.activeElement;
    const tag = ae ? ae.tagName : "";
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || (ae && ae.isContentEditable)) return;
    if (e.key === "1" || e.key === "2" || e.key === "3" || e.key === "4") {
      const el = document.querySelector('[data-kbd="' + e.key + '"]');
      if (el && !el.disabled) {
        e.preventDefault();
        el.click();
      }
    } else if (e.key === "Enter" && tag !== "BUTTON" && tag !== "A") {
      const el = document.querySelector('[data-kbd="enter"]') || document.querySelector(".rating-btn.suggested");
      if (el && !el.disabled) {
        e.preventDefault();
        el.click();
      }
    } else if (e.key === "Escape") {
      const el = document.querySelector('[data-kbd="esc"]');
      if (el && !el.disabled) {
        e.preventDefault();
        el.click();
      }
    }
  });
}
"#,
        );
    });

    let route = state.route.read().clone();
    let is_focus = route.is_focus_mode();
    let banner = state.status_banner.read().clone();
    let load_err = state.load_error.read().clone();
    let storage_warn = state.storage_warning.read().clone();
    let show_update = if !is_focus && !*state.update_dismissed.read() {
        state.available_update.read().clone()
    } else {
        None
    };

    let font_css = format!(
        "@font-face {{ font-family: 'KleeOneJLPT'; src: url('{}') format('woff2'); font-weight: 400 700; font-style: normal; font-display: swap; }}",
        platform::KLEE_FONT_ASSET
    );

    rsx! {
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1.0, viewport-fit=cover" }
        document::Meta { name: "color-scheme", content: "dark" }
        document::Meta { name: "theme-color", content: "#0D0D0D" }
        document::Meta { name: "apple-mobile-web-app-capable", content: "yes" }
        document::Meta { name: "apple-mobile-web-app-status-bar-style", content: "black-translucent" }
        document::Meta { name: "apple-mobile-web-app-title", content: "Benkyou" }
        document::Link { rel: "manifest", href: "./manifest.webmanifest" }
        document::Link { rel: "icon", r#type: "image/svg+xml", href: platform::ICON_SVG_ASSET }
        document::Link { rel: "icon", r#type: "image/png", sizes: "192x192", href: platform::ICON_192_ASSET }
        document::Link { rel: "icon", r#type: "image/png", sizes: "512x512", href: platform::ICON_512_ASSET }
        document::Link { rel: "apple-touch-icon", href: platform::APPLE_ICON_ASSET }
        document::Link { rel: "stylesheet", href: platform::MAIN_CSS_ASSET }
        document::Style { {font_css} }

        div {
            class: "sheet",

            main {
                class: if is_focus { "sheet-body focus" } else { "sheet-body" },

                if let Some(warn) = storage_warn {
                    div { class: "notice error",
                        "{warn}"
                    }
                }

                if let Some(err) = load_err {
                    div { class: "notice error",
                        "Could not load offline data: {err}"
                    }
                }

                if let Some((msg, is_err)) = banner {
                    div {
                        class: if is_err { "notice error banner-bar" } else { "notice ok banner-bar" },
                        span { "{msg}" }
                        button {
                            r#type: "button",
                            class: "btn-text",
                            onclick: move |_| state.clear_banner(),
                            "Dismiss"
                        }
                    }
                }

                if let Some(info) = show_update {
                    div { class: "update-card stack-xs",
                        div { class: "row-between",
                            strong { class: "body-sm", style: "color: var(--ink);",
                                {format!("Update available · v{}", info.version)}
                            }
                            span { class: "caption quiet tabular",
                                {format!("Current v{}", env!("CARGO_PKG_VERSION"))}
                            }
                        }
                        if !info.release_notes.is_empty() {
                            p { class: "caption muted", style: "margin: 0;", "{info.release_notes}" }
                        }
                        div { class: "update-actions",
                            button {
                                r#type: "button",
                                class: "btn btn-primary",
                                onclick: move |_| {
                                    if !platform::open_external_url(&info.download_url) {
                                        state.set_banner("Could not open the download link.", true);
                                    }
                                },
                                "Download"
                            }
                            button {
                                r#type: "button",
                                class: "btn",
                                onclick: move |_| state.update_dismissed.set(true),
                                "Later"
                            }
                        }
                    }
                }

                match route {
                    AppRoute::Onboarding { step } => rsx! { OnboardingView { state, step } },
                    AppRoute::Dashboard => rsx! { DashboardView { state } },
                    AppRoute::Levels => rsx! { LevelsView { state } },
                    AppRoute::Settings => rsx! { SettingsView { state } },
                    AppRoute::Learn { item_id, in_session } => rsx! {
                        LearnView { state, item_id, in_session }
                    },
                    AppRoute::Practice { single_item } => rsx! {
                        PracticeView { state, single_item }
                    },
                    AppRoute::Conjugation => rsx! {
                        ConjugationView { state }
                    },
                    AppRoute::Reading => rsx! {
                        ReadingView { state }
                    },
                }
            }

            if !is_focus {
                {
                    let is_today = matches!(*state.route.read(), AppRoute::Dashboard);
                    let is_levels = matches!(*state.route.read(), AppRoute::Levels);
                    let is_settings = matches!(*state.route.read(), AppRoute::Settings);
                    let due_badge = state.today_due_count();
                    rsx! {
                        div { class: "dock-wrap",
                            nav { class: "bottom-dock", "aria-label": "Main navigation",
                                button {
                                    r#type: "button",
                                    class: if is_today { "dock-tab active" } else { "dock-tab" },
                                    "aria-current": if is_today { "page" } else { "" },
                                    onclick: move |_| state.navigate_tab(AppRoute::Dashboard),
                                    svg {
                                        width: "18",
                                        height: "18",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "1.8",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        "aria-hidden": "true",
                                        circle { cx: "12", cy: "12", r: "4.2" }
                                        path { d: "M12 2.5v2.2M12 19.3v2.2M4.9 4.9l1.6 1.6M17.5 17.5l1.6 1.6M2.5 12h2.2M19.3 12h2.2M4.9 19.1l1.6-1.6M17.5 6.5l1.6-1.6" }
                                    }
                                    span { "Today" }
                                    if due_badge > 0 {
                                        span { class: "dock-badge tabular", "{due_badge}" }
                                    }
                                }
                                button {
                                    r#type: "button",
                                    class: if is_levels { "dock-tab active" } else { "dock-tab" },
                                    "aria-current": if is_levels { "page" } else { "" },
                                    onclick: move |_| {
                                        let lvl = *state.selected_level.read();
                                        state.ensure_pack_async(lvl);
                                        state.navigate_tab(AppRoute::Levels);
                                    },
                                    svg {
                                        width: "18",
                                        height: "18",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "1.8",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        "aria-hidden": "true",
                                        rect { x: "3.5", y: "3.5", width: "17", height: "17", rx: "2.5" }
                                        line { x1: "12", y1: "3.5", x2: "12", y2: "20.5" }
                                        line { x1: "3.5", y1: "12", x2: "20.5", y2: "12" }
                                    }
                                    span { "Levels" }
                                }
                                span { class: "dock-divider", "aria-hidden": "true" }
                                button {
                                    r#type: "button",
                                    class: if is_settings { "dock-icon-btn active" } else { "dock-icon-btn" },
                                    "aria-label": "Settings",
                                    title: "Settings",
                                    "aria-current": if is_settings { "page" } else { "" },
                                    onclick: move |_| state.navigate_tab(AppRoute::Settings),
                                    svg {
                                        width: "18",
                                        height: "18",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "1.8",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        "aria-hidden": "true",
                                        circle { cx: "12", cy: "12", r: "3" }
                                        path { d: "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
