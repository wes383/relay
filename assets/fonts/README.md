# Fonts

## Inter (Latin, digits, Latin punctuation)

Static Inter cut, version 4.1, extracted from the official release archive (`Inter-4.1.zip` from https://github.com/rsms/inter/releases/tag/v4.1, under `extras/ttf/`).

| File | Weight |
|---|---|
| `Inter-Regular.ttf` | 400 |
| `Inter-Medium.ttf` | 500 |
| `Inter-SemiBold.ttf` | 600 |
| `Inter-Bold.ttf` | 700 |

## Relay wordmark (Geist Medium)

Subset of the Geist variable font from [google/fonts](https://github.com/google/fonts/tree/main/ofl/geist), instantiated at weight 500 and reduced to the `Relay` wordmark glyphs.

| File | Weight | Glyphs |
|---|---|---|
| `RelayWordmark-Geist-Medium.ttf` | 500 | `R`, `e`, `l`, `a`, `y` |

## Chinese (CJK)

No CJK font is bundled. Chinese text uses the same platform fallback order as the web app's `--font-sans` stack (`Inter` → `PingFang SC` → `Microsoft YaHei UI` → `Microsoft YaHei` → `Noto Sans SC`), configured in `vendor/cosmic-text/src/font/fallback/{windows,macos,unix}.rs`. Linux also lists `Noto Sans CJK SC` before generic sans-serif because many distributions register that family name.

## Licenses

- Inter: SIL Open Font License 1.1 — see `OFL.txt`.
- Geist: SIL Open Font License 1.1 — see `Geist-OFL.txt`.

Embed Inter with `include_bytes!` and register it via `iced::application(...).font(...)`; `theme::default_font()` stays Inter. Plain Inter text falls back to the platform CJK fonts during shaping, so mixed Latin/CJK strings keep Inter for Latin/digits without span splitting.