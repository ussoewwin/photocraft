# Japanese Typography Specification & Native Font Support

This document details the architectural specification and implementation of native Japanese typography and font handling in PhotoCraft, establishing full parity with professional desktop image editing standards.

| Capability | Technical Implementation |
|---|---|
| Localized Family Names | Resolves localized native font family names (e.g. `HG行書体`, `ＭＳ ゴシック`, `游明朝`, `メイリオ`, `HG正楷書体-PRO`) via OpenType `name` records (Platform 3 / Language ID 0x0411) |
| Interface Language Coupling | Font names follow `TypePrefs.show_font_names_in_english` in every interface language (upstream `#10321`). With the default `false`, the pickers list each family by its record in the interface language (`rank::shown_name`: the exact language record, else one with the same primary language, else the family name) |
| Preference Defaults | `TypePrefs.show_font_names_in_english` defaults to `false`, providing immediate localized font listing out of the box |
| Kana Sample Previews | `craft-font-manager`'s `sample_text` (`rank.rs:560`) gives a face that draws every Kana of `KANA_SAMPLE` (`あいうえお`, `rank.rs:259`) that sample as its automatic preview text (`rank.rs:617-622`); a host that names its own preview text keeps it in every row |
| Sample Rows & Banner | The same sample text is drawn in each row and in the banner (`rank.rs:557-559`); the preview size follows `TypePrefs.font_preview` (`FontPreviewSize::None` .. `Huge`, set in `font_state`, `crates/ui-egui/src/tools/type_tool/fonts.rs:185-192`) |
| Visual Classification: Serif | Mapped via OpenType `sFamilyClass`, PANOSE, and name patterns (`mincho`, `明朝`, `sung`, `song`, `宋体`, `宋體`) |
| Visual Classification: Sans Serif | Mapped via name patterns (`gothic`, `ゴシック`, `ｺﾞｼｯｸ`, `meiryo`, `メイリオ`, `hei`, `maru`, `丸ゴシック`) |
| Visual Classification: Script | Mapped via name patterns (`gyosho`, `行書`, `kaisho`, `楷書`, `sousho`, `草書`, `reisho`, `隷書`, `kanteiryu`, `勘亭流`) including `HG行書体` and `HG正楷書体-PRO` |
| Visual Classification: Handwritten | Mapped via name patterns (`kyokasho`, `教科書`, `pop`, `ポップ`, `ﾎﾟｯﾌﾟ`) including `UD デジタル 教科書体` and `HG創英角ﾎﾟｯﾌﾟ体` |
| System CJK Fallback Matrix | Complete coverage of Windows standard Japanese fonts (`Yu Gothic`, `Yu Mincho`, `Meiryo`, `MS Gothic`, `MS Mincho`, `UD Digi Kyokasho N-R`) |

---

## 1. Technical Background & Requirements

### 1.1 Localized Family Resolution vs. ASCII Fallback
In digital typography on Windows, Japanese OpenType/TrueType collections (`.ttc` and `.ttf`) store multiple string records in their OpenType `name` table:
- Record ID 1 (Font Family Name) and Record ID 16 (Typographic / Preferred Family Name).
- Platform ID 3 (Windows), Encoding ID 1 (Unicode BMP), Language ID 0x0409 (`en-US`): e.g. `HGGyoshotai`, `MS Gothic`, `Yu Gothic`, `Meiryo`, `HGSeikaishotaiPRO`.
- Platform ID 3 (Windows), Encoding ID 1 (Unicode BMP), Language ID 0x0411 (`ja-JP`): e.g. `HG行書体`, `ＭＳ ゴシック`, `游ゴシック`, `メイリオ`, `HG正楷書体-PRO`.

With `show_font_names_in_english` (upstream `#10321`) at its default `false`, font pickers and character panels in a Japanese interface list fonts by these native Japanese names, indexed and sorted accordingly; enabling the preference lists the ASCII family names in every interface language (the fork's Japanese-only override was retired on `2026-12-18`).

### 1.2 Hiragana Glyph Preview vs. Latin Fallback (`AaBbCc`)
Standard desktop font menus display a visual sample of each font. Because standard Japanese fonts on Windows contain basic ASCII glyphs for half-width alphanumeric input, naive preview systems checked for ASCII coverage and rendered `AaBbCc`.

This was fundamentally insufficient:
- Latin letters in Japanese typefaces are secondary auxiliary glyphs that fail to exhibit the typeface's true aesthetic characteristics.
- Calligraphic brush scripts (such as `HG行書体` and `HG正楷書体-PRO`) or traditional text faces (`ＭＳ 明朝`, `游明朝`) cannot be meaningfully evaluated by looking at `AaBbCc`.
- Industry-standard typography engines detect whether a font contains core Japanese phonetic glyphs and render the canonical Japanese preview string `"あいうえお"`.

### 1.3 Typographic Classification of Japanese Faces
Professional font pickers categorize typefaces into visual filters:
- **Serif**: Mincho typefaces characterized by triangular stroke terminals (uroko) and horizontal/vertical stroke contrast.
- **Sans Serif**: Gothic typefaces characterized by uniform stroke thickness and square or rounded terminals.
- **Script**: Traditional calligraphic brush scripts, including Gyosho (`HG行書体`, `HGP行書体`, `HGS行書体`) and Kaisho (`HG正楷書体-PRO`).
- **Handwritten**: Educational textbook styles (`UD デジタル 教科書体`) and casual display fonts (`HG創英角ﾎﾟｯﾌﾟ体`).

Without explicit classification patterns, Japanese fonts were either dumped into unclassified buckets or improperly grouped.

---

## 2. Architecture & Pipeline

```
+---------------------------------------------------------------------------------+
|                                 PhotoCraft UI                                   |
|                                                                                 |
|   +-------------------------------------------------------------------------+   |
|   | Font Picker / Options Bar                                               |   |
|   |                                                                         |   |
|   |  +--------------------+  +--------------------------------------------+ |   |
|   |  | Filter Column      |  | Font List & Dynamic Previews               | |   |
|   |  |                    |  |                                            | |   |
|   |  | - All Classes      |  | [TT] HG行書体           あいうえお         | |   |
|   |  | - Serif            |  | [TT] ＭＳ ゴシック      あいうえお         | |   |
|   |  | - Sans Serif       |  | [TT] 游明朝             あいうえお         | |   |
|   |  | - Script           |  | [TT] メイリオ           あいうえお         | |   |
|   |  | - Handwritten      |  | [ O] Inter              AaBbCc             | |   |
|   |  +--------------------+  +--------------------------------------------+ |   |
|   +-------------------------------------------------------------------------+   |
+---------------------------------------------------------------------------------+
                                      |
         +----------------------------+----------------------------+
         |                                                         |
         v                                                         v
+-----------------------------------+     +---------------------------------------+
|  crates/ui-egui                   |     |  craft-libs / craft-font-manager      |
|                                   |     |                                       |
|  * font_state (type_tool/fonts.rs)|     |  * rank::classify (SSOT)              |
|  - names_in_english = the         |     |    - PANOSE & IBM Family Class        |
|    show_font_names_in_english pref|     |    - CJK Mincho/Gothic/Script/Pop     |
|                                   |     |    - localized_families fallback      |
|  * i18n.rs:97 (Kana sample row)   |     |  * rank::sample_text / KANA_SAMPLE    |
|    - fontPicker.sample row        |     |  * OpenType name table resolution     |
|  * font_state: FontPreviewSize    |     |    - StringId::TYPOGRAPHIC_FAMILY     |
|    - None..Huge from the pref     |     |    - StringId::FAMILY_NAME (Lang 0x411)|
+-----------------------------------+     +---------------------------------------+
```

---

## 3. Implementation Details

### 3.1 Localized OpenType Name Resolution & Font Management Consolidation
OpenType name table records are resolved with language precedence:
1. Queries `StringId::TYPOGRAPHIC_FAMILY` (16) and `StringId::FAMILY_NAME` (1).
2. Searches for Windows Platform (3), Unicode encoding (1), Language ID `0x0411` (Japanese).
3. Evaluates Macintosh Platform (1), Roman encoding (0), Language ID `11` (Japanese).
4. If no language tag strictly matches but a name record contains non-ASCII multi-byte characters (`!b.is_ascii()`), it is extracted as the localized representation.
5. Populates `FaceInfo.localized_family` alongside the standard ASCII `family`.

### 3.2 Kana Sample Previews (`craft-font-manager/src/picker/rank.rs`, `crates/ui-base/src/i18n.rs`)
`crates/ui-egui/src/text/font_preview.rs` (the `JAPANESE_CORE` / `JAPANESE_SAMPLE` offscreen renderer) was removed in `#15449`; neither constant exists in the tree any more. The sample text is resolved by `craft-font-manager` now:
```rust
const KANA_SAMPLE: &str = "\u{3042}\u{3044}\u{3046}\u{3048}\u{304A}"; // "あいうえお"   (rank.rs:259)
fn has_kana_sample(drawn: &dyn Fn(&str) -> bool) -> bool { drawn(KANA_SAMPLE) } // (rank.rs:262)
```
`sample_text` (`rank.rs:560`) returns, for a family's regular face:
- `KANA_SAMPLE` when the sample is the automatic one and the face draws (inked) every Kana (`rank.rs:617-622`),
- else the picker's sample word (`fontPicker.sample`, `picker.rs:78`) when the face draws it, else the shown family name, else the first of the script samples it draws, else the first glyphs the face has (`rank.rs:623-626`).

PhotoCraft supplies the Japanese sample word itself: `JAPANESE_FONT_SAMPLE` (`crates/ui-base/src/i18n.rs:102`, moved from `crates/ui-egui/src/i18n.rs` in `v1.7.6`) adds the catalog row `@id\tfontPicker.sample\tあいうえお` to the Japanese catalog while no catalog translates it (`new_framework_i18n`, `crates/ui-base/src/i18n.rs:61`, appended at `:71`).

The same text is drawn in each row and in the banner (`rank.rs:557-559`), and the preview size is `TypePrefs.font_preview` (`FontPreviewSize::None` .. `Huge`, set in `font_state`, `crates/ui-egui/src/tools/type_tool/fonts.rs:185-192`), so Mincho, Gothic, Gyosho and Kaisho faces are told apart at a glance.

### 3.3 Visual Class Classification (Consolidated in `craft-font-manager/rank.rs`)
Previously, PhotoCraft maintained duplicate classification heuristics in `crates/text/src/font_class.rs`. In v1.3.6, this downstream logic was completely consolidated into `craft-libs/crates/font-manager/src/picker/rank.rs` with `localized_families` fallback, establishing a single source of truth (SSOT) across the workspace:
- **Serif**: Matches `mincho`, `明朝`, `sung`, `song`, `宋体`, `宋體` (foundry-guarded against Latin script collisions like `WindSong`).
- **Sans Serif**: Matches `gothic`, `ゴシック`, `ｺﾞｼｯｸ`, `meiryo`, `メイリオ`, `hei`, `maru`, `丸ゴシック`.
- **Script**: Matches `script`, `gyosho`, `行書`, `kaisho`, `楷書`, `sousho`, `草書`, `reisho`, `隷書`, `kanteiryu`, `勘亭流`. Covers `HG行書体`, `HGP行書体`, `HGS行書体`, and `HG正楷書体-PRO`.
- **Handwritten**: Matches `hand`, `marker`, `brush`, `chalk`, `kyokasho`, `教科書`, `pop`, `ポップ`, `ﾎﾟｯﾌﾟ`. Covers `UD デジタル 教科書体` and `HG創英角ﾎﾟｯﾌﾟ体`.
- **Fallback Resolution**: When an ASCII family name does not match CJK heuristics, `rank.rs` evaluates `localized_families` (e.g. native Japanese family names), ensuring consistent classification without redundant code in `photocraft/crates/text`.

### 3.4 UI Preferences & Font Synchronization (`crates/ui-egui/src/tools/type_tool/fonts.rs`)
- `TypePrefs.show_font_names_in_english` (upstream `#10321`) defaults to `false`.
- The preference is applied as-is in every interface language: the fork's per-language override (`english_font_names`, which forced localized names in a Japanese interface) was retired on `2026-12-18`.
```rust
settings.names_in_english = prefs.type_.show_font_names_in_english;
```
- With `names_in_english` false, `craft::font_manager`'s `shown_name(info, family, language, english)` picks the family's record in the interface language (exact language, else the same primary language, else the family name).
- Populates `font_names` with `localized_families` while preserving ASCII indexing for persistent document interchange.

### 3.5 System CJK Fallback Integration (`crates/text/src/cjk.rs`)
Windows system fallback chains provide seamless rendering across:
- `Yu Gothic` (`YuGothR.ttc`, `YuGothM.ttc`)
- `Yu Mincho` (`yumin.ttf`)
- `Meiryo` (`meiryo.ttc`)
- `MS Gothic` (`msgothic.ttc`)
- `MS Mincho` (`msmincho.ttc`)
- `UD Digi Kyokasho N-R` (`UDDigiKyokashoN-R.ttc`)

---

## 4. Verification & Validation

1. **Unit Testing**:
   - `craft-font-manager`: `tests/it/picker.rs` (`classifies_japanese_and_cjk_families`, `picker.rs:581`) validates the classification of `MS Mincho`, `游明朝`, `MS Gothic`, `游ゴシック`, `Meiryo`, `メイリオ`, `HGGyoshotai`, `HG行書体`, `HG正楷書体-PRO`, and `UD デジタル 教科書体`; the file declares 79 `#[trial]` functions. The suite total measured at `f59cd08e953a` is `craftlibs_fork_tests` **7,257 passed (1 slow), 3 skipped**.
   - `photocraft-text`: `cjk::tests::type_tool_fallback_follows_locale` (`crates/text/src/cjk.rs:733`) validates locale-driven candidate ordering; `tests::works_without_craft_fonts` (`crates/text/src/tests.rs:2829`) validates fallback stability. The suite total measured at `fd4eefc602` is `photocraft_workspace_tests` **28,805 passed (10 slow, 1 flaky), 101 skipped**.
2. **Binary Verification**:
   - `photocraft_build_release` at `fd4eefc602`: `photocraft.exe` 382,364,160 B (`06C86585E51A8D83`), smoke `EXITED: 0`.
   - The font picker display with Windows native Japanese fonts was not re-validated by hand in this round.

> Paths & convergence status updated `2026-12-26` (`photocraft v1.7.6` / `craft-libs v1.4.0`; `cc29d43194` / `cb4caf5c82`, verified code `f66bbdc85a` / `d9ca93445f`; note `JAPANESE_FONT_SAMPLE` and `i18n/fork/ja/*.tsv` embedding moved to `crates/ui-base/`):
> - `crates/ui-egui/src/text/font_preview.rs` -> removed in `#15449`; Kana sample injection for `craft::font_manager` (`JAPANESE_FONT_SAMPLE`) now lives in `crates/ui-base/src/i18n.rs:102` (`new_framework_i18n` at `L61`, appended at `L71`).
> - `crates/text/src/fonts.rs` (`localized_fonts_text`) -> converged 100% with upstream (`0` diff as of `2026-12-05`); fork marker `localized_fonts_text` was retired.
> - `sync_font_names` (the v1.3.6-era coupling that checked `i18n::current()`) -> no longer exists; the preference is applied in `font_state` (`crates/ui-egui/src/tools/type_tool/fonts.rs:178`, `names_in_english` at `L193`) and the language rule is `craft-font-manager`'s `shown_name` (`rank.rs:728`).
> - Non-craft scripts (e.g. Tamil) -> `crates/ui-egui/src/theme.rs:994` extends `craft_faces` with `crate::cjk_fonts::uncovered_script_faces()` (restored in `fca7c1d02a`) so the first pass that draws each offered language finds a face.
> - Fork UI localization rule (`localized_fonts_ui`) -> retired 2026-12-18: the fork font-name default (`show_font_names_in_english = true`) and the Japanese override (`english_font_names`) were removed to follow upstream `#10321`; `craft-font-manager/src/picker/rank.rs` now uses upstream `shown_name` and font names follow the preference in every interface language (`localized_font_order_tests.rs` restored to upstream).

