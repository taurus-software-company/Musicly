**Musicly Wiki**

---

### Getting started
- [Home](Home)
- [Installation](Installation)
- [FAQ](FAQ)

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