mod components;
mod platform;
mod state;
mod views;

use dioxus::prelude::*;
use kanji_core::{CurriculumCache, JlptLevel, ThemeMode};
use state::{AppRoute, AppState};
use views::dashboard::DashboardView;
use views::exam::ExamView;
use views::learn::LearnView;
use views::levels::LevelsView;
use views::onboarding::OnboardingView;
use views::practice::PracticeView;
use views::settings::SettingsView;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut state = AppState::init();

    // Boot offline manifest & N5 pack lazily via `read_asset_bytes`.
    use_future(move || async move {
        match platform::load_manifest().await {
            Ok(manifest) => {
                state.cache.set(CurriculumCache::new(manifest.clone()));
                state.manifest.set(Some(manifest));
                if let Ok(n5) = platform::load_level_pack(JlptLevel::N5).await {
                    state.cache.write().insert_pack(n5);
                }
            }
            Err(err) => {
                state.load_error.set(Some(err));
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

    let theme = *state.theme.read();
    let route = state.route.read().clone();
    let is_focus = route.is_focus_mode();
    let banner = state.status_banner.read().clone();
    let load_err = state.load_error.read().clone();

    let font_css = format!(
        "@font-face {{ font-family: 'KleeOneJLPT'; src: url('{}') format('woff2'); font-weight: 400 700; font-style: normal; font-display: swap; }}",
        platform::KLEE_FONT_ASSET
    );

    rsx! {
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1.0, viewport-fit=cover" }
        document::Meta {
            name: "theme-color",
            content: if theme == ThemeMode::WashiLight { "#F8F9FA" } else { "#10141A" },
        }
        document::Meta { name: "apple-mobile-web-app-capable", content: "yes" }
        document::Meta { name: "apple-mobile-web-app-status-bar-style", content: "default" }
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
            "data-theme": theme.attr(),

            main {
                class: if is_focus { "sheet-body focus" } else { "sheet-body" },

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

                match route {
                    AppRoute::Onboarding => rsx! { OnboardingView { state } },
                    AppRoute::Dashboard => rsx! { DashboardView { state } },
                    AppRoute::Levels => rsx! { LevelsView { state } },
                    AppRoute::Settings => rsx! { SettingsView { state } },
                    AppRoute::Learn { item_id, in_session } => rsx! {
                        LearnView { state, item_id, in_session }
                    },
                    AppRoute::Practice { single_item } => rsx! {
                        PracticeView { state, single_item }
                    },
                    AppRoute::Exam { stage } => rsx! {
                        ExamView { state, stage }
                    },
                }
            }

            if !is_focus {
                nav { class: "bottom-nav",
                    button {
                        r#type: "button",
                        class: if matches!(*state.route.read(), AppRoute::Dashboard) { "nav-tab active" } else { "nav-tab" },
                        onclick: move |_| state.route.set(AppRoute::Dashboard),
                        "Today"
                    }
                    button {
                        r#type: "button",
                        class: if matches!(*state.route.read(), AppRoute::Levels) { "nav-tab active" } else { "nav-tab" },
                        onclick: move |_| {
                            let lvl = *state.selected_level.read();
                            state.ensure_pack_async(lvl);
                            state.route.set(AppRoute::Levels);
                        },
                        "Levels"
                    }
                    button {
                        r#type: "button",
                        class: if matches!(*state.route.read(), AppRoute::Settings) { "nav-tab active" } else { "nav-tab" },
                        onclick: move |_| state.route.set(AppRoute::Settings),
                        "Settings"
                    }
                }
            }
        }
    }
}
