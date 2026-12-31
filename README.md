# Benkyou (勉強)

Pure-Rust, offline-first trainer for **JLPT N5–N1 kanji, Hiragana, Katakana, vocabulary, grammar, and reading** with strict KanjiVG stroke-order grading, contextual Japanese sentences, and FSRS-6 spaced repetition.

Built with **Dioxus 0.7**, targeting **Android**, **iOS**, **Offline iOS PWA**, and **Desktop** from a single Rust codebase.

## Design Principles

- **Dark-only matte UI:** Matte-black zero-blue palette with dynamic scaling across phones, foldables, tablets, and desktop.
- **Strictly 5 levels (`N5`–`N1`):** Hiragana and Katakana come first inside **N5** (`Hiragana` → `Katakana` → `N5 Kanji` → `N4` → `N3` → `N2` → `N1`), totaling 2,211 JLPT kanji plus kana drills, vocabulary, and grammar.
- **Strict 80% gates, no skipping:** Everyone starts at **N5**. Each stage unlocks only at `≥ 80%` FSRS readiness while a silent local engine adapts session pacing from accuracy and response time.
- **First-boot privacy onboarding:** Two screens on fresh installs — upfront disclaimer that Benkyou tracks nothing, followed by optional offline practice reminder setup.
- **No-spoiler active recall:** Learn walks through `Trace → Recall`; match and writing drills use Hepburn romaji for kana and strip Japanese parenthetical leaks.
- **Practice reminders & Android widget:** Casual cheering offline notifications with customizable times/days, plus a resizable **Word of the Day** home-screen widget rotating every 4 hours.
- **Drills beyond flashcards:** Inflections, transitivity, keigo, counters, nuances, mimetics, idioms, particles, adverbs, star-order sentences, and mini reading passages.
- **Direct file backups & optional update check:** Export/restore JSON progress backups straight via device Files/Downloads. Progress stays 100% local on-device; an optional toggleable startup check reads only public GitHub Releases metadata (`zero` personal or study data sent).

## Offline Footprint

All data is sharded into 6 compact `postcard` + gzip binary packs (`manifest` + `N5`–`N1`) alongside a subsetted `Klee One` textbook font (`KleeOne-JLPT.woff2`).

## How to Install

### Android (`.apk`)
Download `Benkyou-android.apk` from [GitHub Releases](https://github.com/aanunthe/benkyou/releases).

### iOS (`.ipa` or Offline PWA)
1. **AltStore / SideStore / Sideloadly:** Download `Benkyou-ios-unsigned.ipa` from Releases and sideload with your Apple ID.
2. **TestFlight / App Store:** Configure Apple signing secrets in GitHub Secrets and push a `v*` tag to trigger automated signing/upload in `.github/workflows/release.yml`.
3. **Offline iOS PWA:** Open the deployed GitHub Pages site in Safari and tap **Share → Add to Home Screen**. The generated Service Worker caches the app shell, WASM, font, and all 6 data packs for offline use.

### Publishing a Release

```bash
git tag v1.0.0
git push origin v1.0.0
```

That runs `.github/workflows/release.yml` to build and publish `Benkyou-android.apk` and `Benkyou-ios-unsigned.ipa`.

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

- Application Rust source code: `Apache-2.0` (`LICENSE`).
- Compiled offline data packs: `CC BY-SA 4.0` — see [`ATTRIBUTION.md`](ATTRIBUTION.md) for KanjiVG, EDRDG KANJIDIC2/JMdict, JmdictFurigana, Tatoeba, Waller, and Klee One font credits.
