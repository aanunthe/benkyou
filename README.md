# Benkyou (勉強)

Pure-Rust, zero-AI, **100% offline** trainer for **JLPT N5–N1 kanji, Hiragana, and Katakana** with strict KanjiVG stroke-order grading, contextual Japanese sentence reading, FSRS-6 spaced repetition, and a deterministic on-device certification planner.

Built with **Dioxus 0.7**, targeting **Android**, **iOS**, **Offline iOS PWA**, and **Desktop** from a single Rust codebase.

## Design Principles

- **Goal-oriented, not gamified:** No streaks, XP, gems, mascots, or ads. Readiness is displayed as exact FSRS stability-weighted percentages (e.g., `N5: 20.4% ready · 46/46 Hiragana · 46/46 Katakana · 18/79 Kanji retained · 14 due`).
- **Strictly 5 levels (`N5`–`N1`):** Hiragana and Katakana are integrated inside **N5** (`Hiragana` → `Katakana` → `N5 Kanji` → `N4` → `N3` → `N2` → `N1`), totaling 2,211 JLPT kanji plus complete kana Gojūon, dakuten/handakuten marks, yōon, sokuon, and confusable-pair word drills.
- **Strict 80% prerequisite gating & Mastery Exam:** Each stage unlocks only at `≥ 80%` readiness. Experienced learners cannot skip freely — they must pass a strict proctored blank-canvas writing + contextual reading **Mastery Exam** (`≥ 80%` in both tracks, zero hints).
- **Learn → Practice loop:** Every new character begins with an explicit stroke-order Learn walkthrough before entering FSRS practice.
- **No leniency toggle:** Handwriting scaffolding progresses automatically (`Trace` → `Start Hint` → `Blank Recall`) as memory stability grows, while canonical KanjiVG stroke order, direction, and geometry are always enforced in pure Rust (`kurbo` + Discrete Fréchet + banded DTW).
- **Contextual reading:** Real open-source Japanese sentences (`JMdict_e_examp` + `JmdictFurigana`) with target kanji highlighted, built-in offline **romaji→kana** input, and tap-any-word offline glosses.
- **Dual independent FSRS tracks:** Writing and Contextual Reading maintain separate FSRS-6 memory states weighted 50/50 into stage readiness.
- **Local JSON backup:** Export and restore full progress offline without accounts or cloud servers.

## Offline Footprint

All data is sharded into 6 compact `postcard` + gzip binary packs (`manifest` + `N5`–`N1`) alongside a subsetted `Klee One` Japanese textbook font (`KleeOne-JLPT.woff2`) so mobile devices keep a tiny installed footprint (~12–16 MB total) and load only the active level into memory.

## How to Install

### Android (`.apk`)
Download `Benkyou-android.apk` from [GitHub Releases](https://github.com/aanunthe/benkyou/releases) (built in CI via `dx bundle --platform android --release`).

### iOS (`.ipa` or Offline PWA)
Apple does not allow installing raw `.app` bundles. Benkyou ships three iOS installation paths:
1. **AltStore / SideStore / Sideloadly ($0, no Apple Dev account):** Download `Benkyou-ios-unsigned.ipa` from Releases and install with your Apple ID (SideStore/AltStore auto-refresh weekly).
2. **TestFlight / App Store:** Configure Apple signing secrets (`SIGNING_CERTIFICATE_BASE64`, `P12_PASSWORD`, `APPSTORE_PROVISIONING_PROFILE_BASE64`, `KEYCHAIN_PASSWORD`, `ASC_KEY_ID`, `ASC_ISSUER_ID`, `ASC_API_KEY_PEM`) in GitHub Secrets and push a `v*` tag to trigger automated signing and upload in `.github/workflows/release.yml`.
3. **Offline iOS PWA ($0, zero sideloading, no 7-day expiry):** Open `https://aanunthe.github.io/benkyou/` in Safari, tap **Share → Add to Home Screen**. The Service Worker caches the WASM app, subsetted font, and all 6 data packs for 100% airplane-mode offline use.

### Publishing a Release
Once your changes are pushed to GitHub (and **Settings → Pages → Source: GitHub Actions** is enabled for the PWA):

```bash
git tag v0.1.0
git push origin v0.1.0
```

That runs `.github/workflows/release.yml` to build and publish `Benkyou-android.apk` and `Benkyou-ios-unsigned.ipa` on the GitHub Releases page, optionally sign/upload to TestFlight if Apple secrets are set, and deploy the offline PWA to GitHub Pages.

## Development & Rebuilding Data

```bash
# Run core tests (includes real KanjiVG stroke checks & bundled SQLite)
cargo test -p kanji-core --features sqlite

# Build Web / Offline PWA bundle
dx bundle --platform web --release -p benkyou

# Rebuild all N5-N1 + Kana packs from raw archives in .data-cache/
cargo run --release -p kanji-data-builder
```

## Licensing & Attributions

- Application Rust source code: licensed under `Apache-2.0` (`LICENSE`).
- Compiled offline data packs: `CC BY-SA 4.0` — see [`ATTRIBUTION.md`](ATTRIBUTION.md) for full KanjiVG, EDRDG KANJIDIC2/JMdict, JmdictFurigana, Tatoeba, Waller, and Klee One font notices.
