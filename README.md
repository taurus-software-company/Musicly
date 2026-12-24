<div align="center">

<img src="./docs/assets/banner.png" alt="Musicly logo" width="96" height="96" />

# Musicly

**A chord-sheet and tab platform for musicians — with live chord synthesis and an AI analysis layer.**

[![CI](https://github.com/taurus-software-company/Musicly/actions/workflows/ci.yml/badge.svg)](https://github.com/taurus-software-company/Musicly/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-7C5CFF.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Dioxus](https://img.shields.io/badge/Dioxus-0.6-00D4FF)](https://dioxuslabs.com/)
[![Status](https://img.shields.io/badge/status-alpha-FF5C7A)](ROADMAP.md)

</div>

---

## What is Musicly?

Musicly is a desktop application in the spirit of Ultimate Guitar, built for musicians who want more than static text. It renders chord sheets in the classic **chords-over-lyrics** layout, lets you **transpose** live, **play** any chord with synthesized audio, **autoscroll** hands-free, and ask an **AI assistant** for a song analysis — all from a Figma-styled interface with a custom icon set.

```
┌──────────────────────────────────────────────────────────────────────────┐
│  🎸 Musicly     🔍 Search songs, artists, tabs…          ⊕  Add song     │
├──────────────────────────────────────────────────────────────────────────┤
│  LIBRARY         │  Let It Be                       [✨ AI Assist] [▶]   │
│                  │  The Beatles · 74 BPM                                │
│  🎸 Let It Be    │                                                      │
│     The Beatles  │  [−] Key: C [+]  [♭ Flats]  [↓ Autoscroll]           │
│  🎸 Wonderwall   │  ──────────────────────────────────────────────────  │
│     Oasis        │  VERSE 1                                             │
│  🎸 Knockin' on  │  C        G        Am      F                         │
│     Heaven's Door│  When I   find my  self    in times of trouble        │
│     Bob Dylan    │                                                      │
└──────────────────┴──────────────────────────────────────────────────────┘
```

---

## Features

### 🎼 Chord sheets
- Ultimate Guitar–style **chords over lyrics** layout
- ChordPro parsing — accepts `[C]When I [G]find my[Am]self` and `[Verse 1]` sections
- Section labels, blank lines, chord-only lines, and plain lyric lines
- Clickable chord labels — click any chord to hear it

### 🎹 Live chord synthesis
- Real audio via **rodio**, no sample files
- Root + third + fifth triad with a short attack/release envelope
- Major and minor chord detection (`m`, `m7`, `m9`, … — correctly excludes `maj*`)
- Runs on a dedicated audio thread; the UI never blocks on device I/O
- Silent fallback when no audio device is available

### 🔀 Transposition
- Shift any sheet by semitones in real time
- Toggle **sharps ↔ flats** accidentals
- Key pill updates live; every chord in the sheet re-renders
- Preserves slashed chords (`C/G` → `D/A`) and non-chord tokens (`N.C.`)

### 📜 Autoscroll
- Hands-free scrolling for practice sessions
- Toggleable from the toolbar, powered by the webview's JS bridge

### ✨ AI Assist
- **Offline by default** — deterministic `MockAi` provider computes difficulty, tips, capo suggestion, and progression analysis from the song model
- **HTTP provider** — enable with `MUSICLY_AI_ENDPOINT` + `MUSICLY_AI_API_KEY`; OpenAI-compatible chat completions
- **Trait-based** — implement `MusicAi` to plug in any provider without touching the UI
- Returns: summary, key, tempo, difficulty, practice tips, suggested chords, capo, progression analysis

### 🎨 Figma-style design system
- Dark mode with token-driven CSS variables (`--bg`, `--panel`, `--accent`, `--chord`, …)
- Inter typeface with a defined typographic scale
- 8 custom inline SVG icons — no icon fonts, no external asset requests
- Consistent 10px / 14px / pill radii across components
- Full design specification in [`docs/DESIGN_TOKENS.md`](docs/DESIGN_TOKENS.md)

### 🧪 Pure, testable core
- Chord math, ChordPro parsing, and synthesis are pure functions
- Integration tests cover transposition round-trips, parser edge cases, and synthesis envelopes
- No audio device or network required to run `cargo test`

---

## Quick start

### Prerequisites

- **Rust 1.75+** — [rustup.rs](https://rustup.rs)
- **Linux only** — ALSA development headers for `rodio`:

  ```bash
  sudo apt-get install -y libasound2-dev pkg-config
  ```

### Run

```bash
git clone https://github.com/taurus-software-company/Musicly.git
cd Musicly
cargo run
```

### Optional: enable the HTTP AI provider

```bash
cp .env.example .env
# Edit .env and set:
#   MUSICLY_AI_ENDPOINT=https://api.openai.com/v1/chat/completions
#   MUSICLY_AI_API_KEY=sk-...
#   MUSICLY_AI_MODEL=gpt-4o-mini
cargo run
```

If either variable is missing, Musicly falls back to the offline `MockAi` provider.

---

## Architecture

```
┌────────────────────────────────────────────────────────────┐
│                     UI Layer (Dioxus)                      │
│  App ──┬── Sidebar        (song library)                   │
│        ├── SongHeader     (transpose, autoscroll, AI)      │
│        ├── AiPanel        (analysis results)               │
│        └── SheetView      (chord-over-lyric renderer)      │
├────────────────────────────────────────────────────────────┤
│                   Application Layer                        │
│  AudioEngine (SPSC channel → audio thread)                 │
│  AiHandle    (Arc<dyn MusicAi>)                            │
│  SongRepository (trait + in-memory impl)                   │
├────────────────────────────────────────────────────────────┤
│                     Domain Layer (pure)                    │
│  Chord (theory, transposition)                             │
│  Song / SheetLine / ChordSegment (render model)            │
│  Parser (ChordPro → SheetLine)                             │
│  Synth  (pure function: chord → PCM samples)               │
├────────────────────────────────────────────────────────────┤
│                      Infrastructure                        │
│  rodio  •  tracing  •  reqwest  •  config  •  error        │
└────────────────────────────────────────────────────────────┘
```

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the full module map and design decisions.

---

## Project structure

```
Musicly/
├── Cargo.toml
├── README.md
├── ARCHITECTURE.md
├── ROADMAP.md
├── CONTRIBUTING.md
├── LICENSE
├── .env.example
├── .gitignore
├── .github/workflows/ci.yml
├── docs/
│   ├── DESIGN_TOKENS.md
│   ├── AI_STRATEGY.md
│   ├── KEYBOARD_SHORTCUTS.md
│   └── assets/
│       ├── logo.svg
│       └── banner.svg
├── src/
│   ├── main.rs              # entry point
│   ├── lib.rs               # crate root + tracing init
│   ├── config.rs            # env-based config
│   ├── error.rs             # MusiclyError
│   ├── domain/              # Chord, Song, SheetLine
│   ├── parser/              # ChordPro parser
│   ├── audio/               # synth + engine
│   ├── ai/                  # MusicAi trait + providers
│   ├── data/                # repository + seed library
│   └── ui/                  # Dioxus shell, icons, theme
└── tests/
    ├── chord_transposition.rs
    ├── chordpro_parser.rs
    └── audio_synth.rs
```

---

## AI providers

| Provider | Activation | Behavior |
|----------|------------|----------|
| `MockAi` | Default (always available) | Deterministic, offline. Derives difficulty from distinct-chord count and emits fixed, musically sensible tips. |
| `HttpAi` | Set `MUSICLY_AI_ENDPOINT` + `MUSICLY_AI_API_KEY` | OpenAI-compatible chat completions. 20-second timeout. Expects a JSON insight payload. |

Adding a provider:

1. Create `src/ai/<name>.rs` implementing `MusicAi`.
2. Register it in `src/ui/app.rs` inside the `use_hook` that builds `AiHandle`.
3. Add a test in `tests/` that runs against a seed song.
4. Document any required config keys in this README.

See [`docs/AI_STRATEGY.md`](docs/AI_STRATEGY.md) for the full contract.

---

## Development

```bash
# Format
cargo fmt --all

# Lint (CI treats warnings as errors)
cargo clippy --all-targets --all-features -- -D warnings

# Test
cargo test

# Run
cargo run

# Release build
cargo build --release
```

### Linux audio dependency

`rodio` links against ALSA. On Debian/Ubuntu:

```bash
sudo apt-get install -y libasound2-dev pkg-config
```

### Logging

Musicly uses `tracing`. Control verbosity with `RUST_LOG`:

```bash
RUST_LOG=musicly=debug cargo run
```

---

## Testing

The test suite runs headless — no audio device and no network required.

| Test file | Covers |
|-----------|--------|
| `tests/chord_transposition.rs` | Root parsing, up/down transposition, sharps ↔ flats, round-trip stability, invalid input preservation |
| `tests/chordpro_parser.rs` | Section markers, blank lines, chord/lyric splitting, chord-only lines, multi-bracket lines |
| `tests/audio_synth.rs` | MIDI→Hz reference frequencies, sample count, non-silence, major vs minor difference |

```bash
cargo test
```

---

## Roadmap

| Phase | Status | Highlights |
|-------|--------|------------|
| 0 · Scaffold | ✅ Done | Cargo, CI, config, error types |
| 1 · Domain | ✅ Done | Chord, Song, SheetLine models |
| 2 · Parser | ✅ Done | ChordPro → render model |
| 3 · Audio | ✅ Done | Synthesized chord playback |
| 4 · UI | ✅ Done | Dioxus desktop shell, custom icons, Figma tokens |
| 5 · AI | ✅ Done | `MusicAi` trait, `MockAi`, `HttpAi` |
| 6 · Data | ✅ Done | Repository trait, seed library |
| 7 · Hardening | 🔜 Next | Keyboard shortcuts, error toast, persist selection, search filter |
| 8 · Future | 📋 Planned | Cloud sync, ASCII tab renderer, MIDI output, chord diagrams, community uploads, mobile |

Full roadmap in [`ROADMAP.md`](ROADMAP.md).

---

## Keyboard shortcuts

Planned for Phase 7 — the contract the implementation must satisfy:

| Shortcut | Action |
|----------|--------|
| `Space` | Play / stop the chord under focus |
| `+` / `=` | Transpose up 1 semitone |
| `-` | Transpose down 1 semitone |
| `[` / `]` | Transpose down / up 1 semitone |
| `F` | Toggle sharps / flats |
| `A` | Toggle autoscroll |
| `Ctrl+F` | Focus the search input |
| `1`–`9` | Jump to the N-th song in the library |

Full list in [`docs/KEYBOARD_SHORTCUTS.md`](docs/KEYBOARD_SHORTCUTS.md).

---

## Design system

Musicly's visual language is fully documented in [`docs/DESIGN_TOKENS.md`](docs/DESIGN_TOKENS.md). Key tokens:

| Token | Value | Use |
|-------|-------|-----|
| `--bg` | `#0A0B0F` | App background |
| `--panel` | `#11131A` | Header, sidebar |
| `--panel-2` | `#171A23` | Inputs, cards |
| `--border` | `#232735` | Dividers |
| `--text` | `#EEF0F6` | Primary copy |
| `--muted` | `#8A91A5` | Secondary copy |
| `--accent` | `#7C5CFF` | Primary actions |
| `--accent-2` | `#00D4FF` | Hover, gradient end |
| `--chord` | `#58A6FF` | Chord labels |

**Typography:** Inter · `system-ui` fallback.
**Icons:** 8 custom inline SVGs on a 24×24 grid with 1.8px strokes.

---

## Tech stack

| Layer | Choice | Why |
|-------|--------|-----|
| UI | **Dioxus 0.6** (desktop) | Native webview, component functions, signals |
| Audio | **rodio 0.20** | Zero-config device handling, accepts raw `Vec<f32>` |
| HTTP | **reqwest** (rustls) | Blocking HTTP for the AI provider |
| Serialization | **serde** + **serde_json** | Config, AI payloads |
| Errors | **thiserror** | Structured error type |
| Logging | **tracing** + **tracing-subscriber** | Structured logs with `RUST_LOG` filter |

---

## Contributing

Contributions are welcome! See [`CONTRIBUTING.md`](CONTRIBUTING.md) for setup, code placement rules, and the PR checklist.

Quick summary:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

---

## License

Musicly is released under the **MIT License**. See [LICENSE](LICENSE) for the full text.

```
MIT License · Copyright (c) 2026 Musicly Team & TAURUS SOFTWARE
```

---

<div align="center">

**Built with Rust, Dioxus, and rodio.**
Star the repo if Musicly helps you learn a song. ⭐

</div>
