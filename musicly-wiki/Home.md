Welcome to the **Musicly** wiki — the engineer's companion to the [README](https://github.com/taurus-software-company/Musicly#readme).

Musicly is a desktop chord-sheet and tab platform written in Rust. It renders chords over lyrics, transposes live, synthesizes chord audio, autoscrolls hands-free, and offers an AI analysis layer — all inside a Figma-token UI.

---

## Start here

| If you want to… | Read |
|-----------------|------|
| Install and run Musicly | [Installation](Installation) |
| Understand the codebase | [Architecture](Architecture) |
| Learn the domain model | [Domain Model](Domain-Model) |
| Understand ChordPro parsing | [ChordPro Parser](ChordPro-Parser) |
| Understand audio synthesis | [Audio Engine](Audio-Engine) |
| Add or swap AI providers | [AI Providers](AI-Providers) |
| Read or modify the UI | [UI Components](UI-Components) |
| Change the visual language | [Design System](Design-System) |
| Run tests locally or in CI | [Testing](Testing) |
| Open a pull request | [Contributing](Contributing) |
| See what's next | [Roadmap](Roadmap) |
| Fix a broken build or crash | [Troubleshooting](Troubleshooting) |
| Get a quick answer | [FAQ](FAQ) |

---

## Quick facts

| | |
|---|---|
| **Language** | Rust 1.75+ |
| **UI framework** | Dioxus 0.6 (desktop) |
| **Audio** | rodio 0.20 |
| **License** | MIT |
| **Repo** | [taurus-software-company/Musicly](https://github.com/taurus-software-company/Musicly) |
| **Status** | Alpha — Phases 0–6 complete |

---

## Layered view
UI (Dioxus) → thin shell, props + signals
Application → AudioEngine, AiHandle, SongRepository
Domain (pure) → Chord, Song, SheetLine, parser, synth
Infrastructure → rodio, tracing, reqwest, config, error

---

## Wiki conventions

- **Page links** use wiki syntax: `[Page Name](Page-Name)`.
- **Cross-links** point to other wiki pages; external links use full URLs.
- **Code blocks** always specify a language (`rust`, `bash`, `toml`, …).
- **File paths** are written relative to the repo root (`src/domain/chord.rs`).
- **Token names** use the CSS variable form (`--accent`) from [Design System](Design-System).

---

## Getting help

- **Bug or question?** Open an [issue](https://github.com/taurus-software-company/Musicly/issues).
- **Design discussion?** Start a [discussion](https://github.com/taurus-software-company/Musicly/discussions).