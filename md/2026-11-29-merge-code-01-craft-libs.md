# 01 - craft-libs: the merge, and the code the release carries

craft-libs follows `storytold/craft-libs` `main` at `07a8c471e` (307 commits over `19c98d6f5`, 161 of them
non-merge, merged as `38cd9c4d7`: 260 files, +12,742 / −1,274) and keeps this fork's own rules on top of it.
Two files conflicted (`CHANGELOG.md` and the colour picker's units cell), and one repair commit `54f86174b`
follows the merge. The fork's Japanese font rules — the kana sample, the Japanese family names in a Japanese
interface, the CJK name markers, the private-use and empty-outline rules — are carried across upstream's new
`FontScript::EastAsian`, and Space activation now happens on the release so it survives a focus that moved
between the press and the key up.

## What's Changed

- **The framework rides the current official upstream**: `07a8c471e`, 307 commits over `19c98d6f5` (161 non-merge),
  260 files, +12,742 / −1,274, merged as `38cd9c4d7`. Two files conflicted and both keep both sides' work.
- **The colour types keep one home**: `COLORED_TEXT_LIMIT`, `ColorRange`, `ColorRanges` and `RangeInk` are
  re-exported from `runtime::egui::text_ink`, and upstream's second copy under `primitives/` is not carried —
  two files of the same four types made two distinct types.
- **The Japanese font rules are carried across upstream's new script**: a face that draws あいうえお gets the
  kana sample (unless the host named its own preview text), a `ja` interface lists Japanese families in
  Japanese whatever the English-names preference says, and the CJK name markers classify 明朝 / ゴシック /
  教科書体 / 行書体 and the foundry Song stems while leaving `WindSong` and `Pop Script` alone.
- **A face is a drawn face only if a glyph draws**: a CFF face whose CharString is empty no longer counts as
  having the character, and private-use icons are not used as a sample's fallback.
- **Space activates on the release**: the press holds the stop, the release activates it — as a mouse click
  does — even when the focus moved in between, and an auto-repeat neither creates nor replaces a hold.
- **A rail flyout answers Space**: the face runs its command as a tap does and opens no flyout.
- **The repair `54f86174b`** removes the unused import the merge left in the units cell and opens the
  changelog at `v1.1.4`.

## The code the release carries

Fourteen files differ from both parents of merge `38cd9c4d7`: each is code the fork keeps that upstream does not
have in that form. One more file is the repair commit `54f86174b`, whose second file is `CHANGELOG.md` (the
entry this release carries). Each file below carries its role, the diff verbatim, one numbered item per hunk,
and the check that catches a revert.

### `CHANGELOG.md`

**Role.** the release history: one `## vX.Y.Z` heading per release with its date, the upstream commit it rode, and what it changed.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- CHANGELOG.md`):

```diff
diff --git a/CHANGELOG.md b/CHANGELOG.md
index c2e322855..fad04cc5e 100644
--- a/CHANGELOG.md
+++ b/CHANGELOG.md
@@ -13,6 +13,310 @@ All crates share the workspace version. See [the versioning policy](docs/version
   schema: readers reject version 1 and other unsupported versions. Builds predating this change
   cannot open version 2 files.
 
+## v1.1.3
+
+- **Release Notes:** [GitHub Release v1.1.3](https://github.com/ussoewwin/craft-libs/releases/tag/v1.1.3)
+
+### 2026-11-29 - `main` at `1abc877a4`, the Colour Types at One Home
+
+- **Merged `storytold/craft-libs` into the fork's `main`:** `main` at `1abc877a4`, 1,384 commits over
+  `075cfdc29`, merged as `c7c5e27ae` - two files conflicted (`crates/print/src/lib.rs`,
+  `crates/ui-contract/src/primitives/text_input.rs`) and both take upstream's side: upstream removed the
+  layer-3 re-export, and rewrote the printer listing around a `Clock` that checks no exit status.
+  `git rev-list --count HEAD..upstream/main` is 0 after it.
+- **The colour types have one home.** Upstream defines `COLORED_TEXT_LIMIT`, `RangeInk`, `ColorRange` and
+  `ColorRanges` in `runtime/egui/text_ink.rs`; the fork's copies in `primitives/color_ranges.rs` made two
+  distinct types with the same names, and `text_adapter.rs` handed one to the other. The duplicate file is
+  gone and `primitives` re-exports the new home's names.
+- **`color-ui`'s picker goes through the runtime.** Its units cell read context data with
+  `ctx.data_mut(..)`, `ctx.data(..)`, `get_temp` and `insert_temp`; six `contract/memory` findings. It now
+  calls `runtime::egui::memory`'s `take`, `peek_copy` and `put`, which are public for the crates above the
+  contract; the design lint reports zero findings.
+- **The printer listing keeps its checked form.** The fork's `printers_via_checked` stays, taking
+  upstream's `Clock` and returning `None` when the spooler did not answer, so a failed listing is still
+  not read as a system without printers.
+- **Measured:** `cargo check --workspace --all-targets` finishes with no error; `cargo fmt --all -- --check`
+  is clean; `cargo clippy --workspace --all-targets -- -D warnings` passes (the vendor crates' warnings
+  aside); `craft-design-lint`'s workspace trial reports zero findings; the workspace runs **20,445 passed
+  / 0 failed / 62 skipped**.
+
+## v1.1.2
+
+- **Release Notes:** [GitHub Release v1.1.2](https://github.com/ussoewwin/craft-libs/releases/tag/v1.1.2)
+
+### 2026-11-28 - `main` at `51fcc3b04`, the Coloured-Text Ink at Its Own Layer
… the rest of the block, the fork's released versions, newest first
```

**What each hunk does.**

1. 304 lines added under upstream's `## Unreleased`: the fork's released blocks, `## v1.1.3` first and then older, newest first. Upstream's file carries only `Unreleased`; the fork keeps every release it cut, and both sides add at the top, so the merge puts upstream's block first and the fork's history under it.

**If this were reverted / how it is checked.** `git show HEAD:CHANGELOG.md | Select-String '^## '` answers `## v1.1.4`, `## Unreleased`, `## v1.1.3`, …: the order is the check, and the release gate reads the same headings.


### `crates/color-ui/src/ui/picker/channel.rs`

**Role.** the colour picker's channel rows, including the units cell that counts a double click on its number field.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/color-ui/src/ui/picker/channel.rs`):

```diff
diff --git a/crates/color-ui/src/ui/picker/channel.rs b/crates/color-ui/src/ui/picker/channel.rs
index 53411dd79..3b2e71065 100644
--- a/crates/color-ui/src/ui/picker/channel.rs
+++ b/crates/color-ui/src/ui/picker/channel.rs
@@ -13,6 +13,7 @@ use craft_ui::contract::{
 use craft_ui::form::{Field, FieldDecimals, SliderField, SliderFieldLayout};
 use craft_ui::layout_components::Row;
 use craft_ui::primitives::{PaintShape, StrokeWidth};
+use craft_ui::runtime::egui::memory;
 use craft_ui::runtime::env::{Label, UnitKind};
 use craft_ui::runtime::memory::sub;
 use craft_ui::runtime::pointer;
@@ -355,12 +356,14 @@ impl Component for UnitsCell {
         let first = sub(cx.core.id, "units-first-click");
         // A press off the cell ends the cell's click run, even when it starts a new count that the next click on the
         // cell continues.
+
         if pointer::frame(&cx.response.ctx).press.is_some_and(|press| !cx.response.rect.contains(press.origin)) {
             *cx.core.memory.shown::<Option<(f64, u32)>>(first) = None;
         }
         let PressPhase::Release { start, click: true, .. } = cx.part(UNITS).press.phase else { return };
         // The click count also counts a press just beside the cell, on the number field, so a click is the second of a
         // double click only when the click just before it, by the count, was a click on this cell.
+
         let earlier = *cx.core.memory.shown::<Option<(f64, u32)>>(first);
         let follows = earlier.is_some_and(|(time, clicks)| start.clicks == clicks + 1 && start.time - time <= MULTI_CLICK_TIME);
         if start.clicks >= 2 && follows {
```

**What each hunk does.**

1. leaves `use craft_ui::runtime::egui::memory;`. The merge kept it from the fork's side, but the body reads the click count through `cx.core.memory.shown::<T>()`, upstream's shape, so nothing uses the import; the repair `54f86174b` removes it, because `cargo clippy -- -D warnings` fails on it (`error: unused import`).
2. adds two blank lines inside the cell's body, between the comment and the statement it explains. Nothing in the code differs; `cargo fmt --check` accepts both, and they are named here so the difference from upstream is not read as behaviour.

**If this were reverted / how it is checked.** `cargo clippy -p craft-color-ui --all-targets -- -D warnings`: without the repair it answers `error: unused import: craft_ui::runtime::egui::memory`; with it, clean. Two blank lines pass every check, which is why they are recorded rather than measured.


### `crates/font-manager/src/picker.rs`

**Role.** the picker's public face: the font classes, the preview size, and the codec a row uses to show a family.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/font-manager/src/picker.rs`):

```diff
diff --git a/crates/font-manager/src/picker.rs b/crates/font-manager/src/picker.rs
index 45ab39f1d..c7f384c34 100644
--- a/crates/font-manager/src/picker.rs
+++ b/crates/font-manager/src/picker.rs
@@ -145,6 +145,11 @@ impl FontClass {
     pub fn of(catalog: &Catalog, family: &str) -> Option<FontClass> {
         rank::class_of(catalog, family)
     }
+
+    /// Classify a font family from its name, `sFamilyClass`, PANOSE, and fixed-pitch flag.
+    pub fn classify(family: &str, family_class: i16, panose: [u8; 10], fixed_pitch: bool) -> Option<FontClass> {
+        rank::classify(family, family_class, panose, fixed_pitch)
+    }
 }
 
 /// Photoshop's Font Preview Size (Type › Font Preview Size): how large the sample in each row is,
@@ -588,7 +593,7 @@ struct FamilyCodec {
 
 impl FamilyCodec {
     fn shown(&self, family: &str, info: &Info) -> String {
-        shown_name(info, family, &self.language, false)
+        shown_name(&info.localized, family, &self.language, false)
     }
 }
 
```

**What each hunk does.**

1. adds `FontClass::classify(family, family_class, panose, fixed_pitch)`, which forwards to `rank::classify`: a host or a trial can ask the class of a name without building a catalog.
2. passes `&info.localized` to `shown_name` instead of the whole `Info`: the function needs the localized names and the language only, and the Japanese rule below reads nothing else.

**If this were reverted / how it is checked.** `cargo nextest run -p craft-font-manager`: the crate's trials, including `classifies_japanese_and_cjk_families` through this entry point. A revert makes that trial unresolved at compile time.


### `crates/font-manager/src/picker/rank.rs`

**Role.** how a family is classified (class, PANOSE, weight) and what a row's sample says, which is where this fork's Japanese rules live.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/font-manager/src/picker/rank.rs`):

```diff
diff --git a/crates/font-manager/src/picker/rank.rs b/crates/font-manager/src/picker/rank.rs
index 5955c4c5e..aa7023a2c 100644
--- a/crates/font-manager/src/picker/rank.rs
+++ b/crates/font-manager/src/picker/rank.rs
@@ -64,6 +64,14 @@ pub struct FamilyInfos {
     samples: Mutex<HashMap<(String, String), String>>,
 }
 
+/// The Japanese Kana sample a font that draws it gets: the canonical five basic vowels.
+const KANA_SAMPLE: &str = "\u{3042}\u{3044}\u{3046}\u{3048}\u{304A}"; // "あいうえお"
+
+/// Whether a face gets the Japanese Kana sample: `drawn` draws the five basic vowels.
+fn has_kana_sample(drawn: &dyn Fn(&str) -> bool) -> bool {
+    drawn(KANA_SAMPLE)
+}
+
 impl FamilyInfos {
     /// The family data of `catalog` as it is now; build it again when the catalog's generation moves.
     pub fn of(catalog: &Catalog) -> FamilyInfos {
@@ -107,22 +115,28 @@ impl FamilyInfos {
     /// What a family's sample says, in its row and in the banner: `sample` when the family's regular face (`face`, as
     /// the face registry loaded it) draws it, else its name, else the first glyphs the face has (a symbol face, or a
     /// face without the sample's script).
-    pub(super) fn sample_text(&self, family: &str, sample: &str, shown: &str, face: &FaceBytes) -> String {
+    pub(super) fn sample_text(&self, family: &str, sample: &str, shown: &str, face: &FaceBytes, auto: bool) -> String {
         let key = (family.to_owned(), sample.to_owned());
         if let Some(text) = lock(&self.samples).get(&key) {
             return text.clone();
         }
-        let text = draws(face, sample, shown).unwrap_or_default();
+        let text = draws(face, sample, shown, auto).unwrap_or_default();
         lock(&self.samples).insert(key, text.clone());
         text
     }
 }
 
-fn draws(face: &FaceBytes, sample: &str, shown: &str) -> Option<String> {
+fn draws(face: &FaceBytes, sample: &str, shown: &str, auto: bool) -> Option<String> {
     let font = FontRef::from_index(&face.bytes, face.index).ok()?;
     let map = font.charmap();
     let inked = inked(&font);
     let drawn = |t: &str| t.chars().filter(|c| !c.is_whitespace()).all(|c| map.map(c).is_some_and(&inked));
+    // The fork's kana sample, taken after upstream's inked test: a face that draws kana is listed
+    // by what it draws, and a face with the codepoints but no ink is not. It is the automatic sample
+    // only: a host that names its preview text keeps it in every row.
+    if auto && has_kana_sample(&drawn) {
+        return Some(KANA_SAMPLE.to_owned());
+    }
     if drawn(sample) {
         return Some(sample.to_owned());
     }
@@ -133,37 +147,73 @@ fn draws(face: &FaceBytes, sample: &str, shown: &str) -> Option<String> {
         .mappings()
         .filter(|(_, glyph)| inked(*glyph))
         .filter_map(|(cp, _)| char::from_u32(cp))
-        .filter(|c| !c.is_whitespace() && !c.is_control())
+        .filter(|c| !c.is_whitespace() && !c.is_control() && !is_private_use(*c))
         .take(6)
         .collect();
     Some(first)
 }
 
+/// Whether `c` is in a private-use area: an icon a font's maker mapped there (a patched Nerd Font
+/// starts its character map with them), not a character a sample should stand for.
+fn is_private_use(c: char) -> bool {
+    matches!(c as u32, 0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x100000..=0x10FFFD)
+}
+
 /// Whether a glyph of `font` has an outline, which is all the sample painter draws: a TrueType glyph with contours, or
-/// any glyph of a CFF face. A colour bitmap face (sbix, CBDT) maps its characters to glyphs without outlines.
-fn inked<'a>(font: &FontRef<'a>) -> impl Fn(GlyphId) -> bool + 'a {
+/// a glyph of a CFF face whose CharString draws something. A colour bitmap face (sbix, CBDT) maps its characters to
+/// glyphs without outlines, and CFF and CFF2 allow an empty CharString, so a mapped character is not a drawn one.
+fn inked<'a>(font: &'a FontRef<'a>) -> impl Fn(GlyphId) -> bool + 'a {
     let truetype = font.loca(None).ok().zip(font.glyf().ok());
-    let cff = font.cff().is_ok() || font.cff2().is_ok();
+    let cff = (font.cff().is_ok() || font.cff2().is_ok()).then_some(font);
     move |glyph| match &truetype {
         Some((loca, glyf)) => loca.get_glyf(glyph, glyf).ok().flatten().is_some(),
-        None => cff,
+        None => cff.is_some_and(|font| outlines(font, glyph)),
     }
 }
 
+/// Whether `font`'s glyph emits at least one drawing command: an empty CharString of a CFF face emits none, so a
+/// face with visible Latin glyphs and mapped but empty Kana ones keeps a sample that draws.
+fn outlines(font: &FontRef<'_>, glyph: GlyphId) -> bool {
+    struct Ink(bool);
+    impl skrifa::outline::OutlinePen for Ink {
+        fn move_to(&mut self, _: f32, _: f32) {
+            self.0 = true;
+        }
+        fn line_to(&mut self, _: f32, _: f32) {
+            self.0 = true;
+        }
+        fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {
+            self.0 = true;
+        }
+        fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
+            self.0 = true;
+        }
+        fn close(&mut self) {}
+    }
+    let Some(outline) = font.outline_glyphs().get(glyph) else { return false };
+    let location = skrifa::instance::Location::default();
+    let settings = skrifa::outline::DrawSettings::unhinted(skrifa::instance::Size::unscaled(), &location);
+    let mut ink = Ink(false);
+    outline.draw(settings, &mut ink).is_ok() && ink.0
+}
+
 /// The upright face nearest weight 400.
 pub(super) fn regular_face(faces: &[FaceInfo]) -> Option<&FaceInfo> {
     faces.iter().min_by_key(|f| (f.italic, (f.weight - 400.0).abs() as u32))
 }
 
 /// The name shown for a family: its record in the interface language, else the family name.
-pub(super) fn shown_name(info: &Info, family: &str, language: &str, english: bool) -> String {
+pub(super) fn shown_name(localized: &[LocalizedName], family: &str, language: &str, english: bool) -> String {
     let primary = |tag: &str| tag.split(['-', '_']).next().unwrap_or(tag).to_ascii_lowercase();
-    if english || primary(language) == "en" {
+    let is_ja = primary(language) == "ja";
+    // In a Japanese interface, Photoshop always lists Japanese font names in Japanese,
+    // regardless of the English font names preference. In other languages, English names preference decides.
+    if (!is_ja && english) || primary(language) == "en" {
         return family.to_owned();
     }
     let exact = |n: &&LocalizedName| n.language.as_deref().is_some_and(|l| l.replace('_', "-").eq_ignore_ascii_case(&language.replace('_', "-")));
     let same_language = |n: &&LocalizedName| n.language.as_deref().is_some_and(|l| primary(l) == primary(language));
-    info.localized.iter().find(exact).or_else(|| info.localized.iter().find(same_language)).map_or_else(|| family.to_owned(), |n| n.name.clone())
+    localized.iter().find(exact).or_else(|| localized.iter().find(same_language)).map_or_else(|| family.to_owned(), |n| n.name.clone())
 }
 
 /// Whether a family name of the face is in Japanese.
@@ -187,7 +237,10 @@ fn east_asian_name(face: &FaceInfo) -> bool {
 /// A face's class, PANOSE and weight from its `OS/2` and `post` tables, as the catalog's scan recorded them.
 fn read_traits(face: &FaceInfo) -> Traits {
     let weight = face.weight_class.unwrap_or(400).clamp(1, 1000);
-    Traits { class: classify(&face.family, face.family_class, face.panose, face.fixed_pitch), panose: face.panose, weight }
+    // A Japanese face named only in Latin (`MS Mincho`) reads as its localized name does ('MS Mincho' in kana).
+    let class = classify(&face.family, face.family_class, face.panose, face.fixed_pitch)
+        .or_else(|| face.localized_families.iter().find_map(|n| classify(&n.name, face.family_class, face.panose, face.fixed_pitch)));
+    Traits { class, panose: face.panose, weight }
 }
 
 /// The JIS/Japan bit of `ulCodePageRange1`.
@@ -229,6 +282,28 @@ pub(super) fn class_of(catalog: &Catalog, family: &str) -> Option<FontClass> {
 /// Name fragments (lowercase) that mark a blackletter face; the tables have no class for it.
 const BLACKLETTER: [&str; 7] = ["fraktur", "blackletter", "black letter", "textura", "old english", "schwabacher", "rotunda"];
 
+fn is_cjk_boundary(c: char) -> bool {
+    matches!(
+        c,
+        '\u{3040}'..='\u{309F}'
+        | '\u{30A0}'..='\u{30FF}'
+        | '\u{31F0}'..='\u{31FF}'
+        | '\u{4E00}'..='\u{9FFF}'
+        | '\u{3400}'..='\u{4DBF}'
+        | '\u{F900}'..='\u{FAFF}'
+        | '\u{AC00}'..='\u{D7AF}'
+    )
+}
+
+/// A CJK Song (宋) serif's Latin name: a foundry-prefixed stem such as `STSong`, `STZhongsong` or `FZFangSong`.
+/// A bare English word that ends in `song` is not one — `WindSong` is a script family, and reading its ending as the
+/// Chinese serif marker filed a script face under Serif.
+fn is_cjk_song(word: &str) -> bool {
+    const FOUNDRIES: [&str; 9] = ["st", "fz", "hg", "hy", "df", "gb", "sim", "adobe", "noto"];
+    ["song", "songti", "sungti"].iter().any(|ending| word.len() > ending.len() && word.ends_with(ending))
+        && FOUNDRIES.iter().any(|prefix| word.starts_with(prefix))
+}
+
 /// Classify from the OS/2 `sFamilyClass` (high byte: the IBM class), the PANOSE digits, the
 /// `post` fixed-pitch flag and, last, the family name.
 pub(super) fn classify(family: &str, family_class: i16, panose: [u8; 10], fixed_pitch: bool) -> Option<FontClass> {
@@ -270,18 +345,43 @@ pub(super) fn classify(family: &str, family_class: i16, panose: [u8; 10], fixed_
         }
     }
     // Last, the name.
-    if words.iter().any(|w| matches!(*w, "mono" | "monospace" | "monospaced" | "code" | "courier") || w.starts_with("consol")) {
+    if words.iter().any(|w| matches!(*w, "mono" | "monospace" | "monospaced" | "code" | "courier" | "等幅") || w.starts_with("consol"))
+        || has(&["等幅"])
+    {
         Some(FontClass::Monospace)
     } else if has(&["slab"]) {
         Some(FontClass::SlabSerif)
-    } else if has(&["sans", "grotesk", "grotesque", "gothic"]) {
+    } else if has(&["sans", "grotesk", "grotesque", "gothic", "ゴシック", "ｺﾞｼｯｸ", "meiryo", "メイリオ", "黑体", "黑體", "丸ゴシック"])
+    {
         Some(FontClass::SansSerif)
-    } else if has(&["serif", "roman", "garamond", "times", "bodoni", "baskerville", "caslon"]) {
+    } else if has(&["serif", "roman", "garamond", "times", "bodoni", "baskerville", "caslon", "mincho", "明朝", "宋体", "宋體"])
+        || name
+            .split(|c: char| !c.is_alphabetic() || is_cjk_boundary(c))
+            .any(|w| matches!(w, "sung" | "song" | "sungti" | "songti") || is_cjk_song(w))
+    {
         Some(FontClass::Serif)
-    } else if has(&["hand", "marker", "brush", "chalk"]) {
+    } else if has(&["hand", "marker", "brush", "chalk", "kyokasho", "教科書", "ポップ", "ﾎﾟｯﾌﾟ"])
+        || name.ends_with("poptai")
+        || name.split(|c: char| !c.is_alphabetic() || is_cjk_boundary(c)).any(|w| w == "poptai")
+    {
         Some(FontClass::Handwritten)
-    } else if has(&["script"]) {
+    } else if has(&["script", "gyosho", "行書", "kaisho", "楷書", "sousho", "草書", "reisho", "隷書", "kanteiryu", "勘亭流"]) {
         Some(FontClass::Script)
+    } else if name
+        .split(|c: char| !c.is_alphabetic() || is_cjk_boundary(c))
+        .any(|w| matches!(w, "hei" | "heiti") || w.ends_with("hei") || w.ends_with("heiti"))
+    {
+        // A `hei` (黑) name is a CJK sans serif, but a name that also carries a script marker is a script: this
+        // waits until after the script markers, so `Xhei Script` keeps Script and `SimHei` stays a sans.
+        Some(FontClass::SansSerif)
+    } else if name.split(|c: char| !c.is_alphabetic() || is_cjk_boundary(c)).any(|w| w == "pop") {
+        // A standalone `pop` is a rounded Japanese display face, not a script: after the script markers, so
+        // `Pop Script` keeps Script.
+        Some(FontClass::Handwritten)
+    } else if name.split(|c: char| !c.is_alphabetic() || is_cjk_boundary(c)).any(|w| matches!(w, "maru")) {
+        // A standalone `maru` is a round gothic, so a sans serif, but only after the handwritten
+        // and script markers: `Maru Script` and `Maru Hand` keep their own class.
+        Some(FontClass::SansSerif)
     } else {
         None
     }
@@ -336,7 +436,7 @@ pub(super) fn list(
         .filter(|family| !is_private_family(family))
         .filter_map(|family| {
             let info = infos.families.get(family)?;
-            let shown = shown_name(info, family, listing.language, english);
+            let shown = shown_name(&info.localized, family, listing.language, english);
             let names = [family.as_str(), shown.as_str()].into_iter().chain(info.localized.iter().map(|n| n.name.as_str()));
             let rank = names.filter_map(|name| matcher.score(name)).map(|m| m.rank).min()?;
             let row = FamilyRow {
@@ -434,3 +534,59 @@ pub(super) fn host_rows(groups: &[HostFontGroup<'_>], query: &str, folder: &Fold
         .map(|(group, at, _)| (group, at))
         .collect()
 }
+
+#[cfg(test)]
+pub(crate) mod tests {
+    use craft_ui::testing::trial;
+
+    fn maps(chars: &str) -> impl Fn(&str) -> bool + '_ {
+        move |text| text.chars().filter(|c| !c.is_whitespace()).all(|c| chars.contains(c))
+    }
+
+    #[trial]
+    fn a_kana_sample_needs_every_canonical_vowel() {
+        assert!(super::has_kana_sample(&maps(super::KANA_SAMPLE)));
+        assert!(!super::has_kana_sample(&maps("AaBbCc")), "a Latin-only face");
+        for missing in super::KANA_SAMPLE.chars() {
+            let partial: String = super::KANA_SAMPLE.chars().filter(|c| *c != missing).collect();
+            assert!(!super::has_kana_sample(&maps(&partial)), "without U+{:04X}", missing as u32);
+        }
+    }
+
+    #[trial]
+    fn classifies_japanese_and_cjk_families() {
+        use super::classify;
+        use crate::picker::FontClass;
+        const NONE: [u8; 10] = [0; 10];
+        assert_eq!(classify("MS Mincho", 0, NONE, false), Some(FontClass::Serif));
+        assert_eq!(classify("ＭＳ 明朝", 0, NONE, false), Some(FontClass::Serif));
+        assert_eq!(classify("Yu Gothic", 0, NONE, false), Some(FontClass::SansSerif));
+        assert_eq!(classify("游ゴシック", 0, NONE, false), Some(FontClass::SansSerif));
+        assert_eq!(classify("Meiryo", 0, NONE, false), Some(FontClass::SansSerif));
+        assert_eq!(classify("メイリオ", 0, NONE, false), Some(FontClass::SansSerif));
+        assert_eq!(classify("HG行書体", 0, NONE, false), Some(FontClass::Script));
+        assert_eq!(classify("HG正楷書体-PRO", 0, NONE, false), Some(FontClass::Script));
+        assert_eq!(classify("UD デジタル 教科書体", 0, NONE, false), Some(FontClass::Handwritten));
+        assert_eq!(classify("HG創英角ﾎﾟｯﾌﾟ体", 0, NONE, false), Some(FontClass::Handwritten));
+        assert_eq!(classify("MS Gothic 等幅", 0, NONE, false), Some(FontClass::Monospace));
+    }
+
+    #[trial]
+    fn a_japanese_interface_lists_japanese_family_names() {
+        use super::shown_name;
+        use craft_font_catalog::LocalizedName;
+
+        let localized = vec![
+            LocalizedName { language: Some("ja".into()), name: "ＭＳ ゴシック".into() },
+            LocalizedName { language: Some("en".into()), name: "MS Gothic".into() },
+        ];
+
+        // In a Japanese interface, always Japanese regardless of the English font names preference:
+        assert_eq!(shown_name(&localized, "MS Gothic", "ja", true), "ＭＳ ゴシック");
+        assert_eq!(shown_name(&localized, "MS Gothic", "ja", false), "ＭＳ ゴシック");
+        // In other languages:
+        assert_eq!(shown_name(&localized, "MS Gothic", "en", true), "MS Gothic");
+        assert_eq!(shown_name(&localized, "MS Gothic", "en", false), "MS Gothic");
+        assert_eq!(shown_name(&localized, "MS Gothic", "fr", true), "MS Gothic");
+    }
+}
```

**What each hunk does.**

1. adds `KANA_SAMPLE` (`あいうえお`) and `has_kana_sample`: a face that draws all five basic vowels gets the kana sample.
2. `sample_text` takes `auto` and hands it to `draws`, so the cached sample records which text was the picker's own choice.
3. `draws` takes `auto`. After upstream's inked test, when `auto` is set and the face draws kana, the kana sample is the text; otherwise upstream's paths continue (the sample itself, then the first six drawn glyphs). The same hunk keeps private-use codepoints out of that fallback (`is_private_use`: U+E000–U+F8FF, the two supplementary planes), because a patched font maps its icons there and they are not characters a sample should stand for. The hunk also makes `inked` ask a CFF or CFF2 face whether the glyph draws anything (`outlines`, an `Ink` pen that records any command): an empty CharString maps but draws nothing, so a face with visible Latin and mapped-but-empty kana no longer loses its sample. TrueType faces keep upstream's `loca`/`glyf` answer.
4. `shown_name` takes `&[LocalizedName]` and adds the Japanese rule: in a `ja` interface a Japanese family is listed by its Japanese name whether or not the English-names preference is on. Every other language keeps upstream's rule.
5. `read_traits` falls back to the localized family names when the ASCII name classifies as nothing, so a face named only in Latin reads as its localized name does (`MS Mincho` as `ＭＳ 明朝`).
6. adds the CJK name markers to `classify`: 等幅 for monospace; ゴシック, ｺﾞｼｯｸ, メイリオ, 黑体, 黑體, 丸ゴシック for sans; 明朝, 宋体, 宋體 for serif; 教科書, ポップ, ﾎﾟｯﾌﾟ, `poptai` for handwritten; 行書, 楷書, 草書, 隷書, 勘亭流 for script. `is_cjk_boundary` splits a name at CJK characters so a Latin word inside a Japanese name is read on its own, and `is_cjk_song` reads a foundry-prefixed Song stem (`STSong`, `STZhongsong`, `FZFangSong`) as a serif while a bare English word ending in `song` (`WindSong`) is not. Three fallbacks follow the script markers on purpose: `hei` (黑) is a sans, `pop` a rounded display face, `maru` a round gothic, so `Xhei Script`, `Pop Script` and `Maru Hand` keep their own class.
7. the `list()` call site passes `&info.localized`, the same signature change as `picker.rs`.
8. adds `#[cfg(test)] mod tests` with three trials: the kana sample needs every one of the five vowels (each omitted vowel fails), the Japanese and CJK names classify as the table above says, and a `ja` interface lists Japanese names in Japanese whatever the preference says.

**If this were reverted / how it is checked.** `cargo nextest run -p craft-font-manager`: the crate's trials. `classifies_japanese_and_cjk_families` is the one that names each name in the table above, and `a_japanese_interface_lists_japanese_family_names` names the interface rule; a revert of the markers turns the first red with the name it misread.


### `crates/font-manager/src/picker/rows.rs`

**Role.** the picker's rows: which text each sample draws, and the banner that follows the hovered row.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/font-manager/src/picker/rows.rs`):

```diff
diff --git a/crates/font-manager/src/picker/rows.rs b/crates/font-manager/src/picker/rows.rs
index 3c54d291f..9dbddd72a 100644
--- a/crates/font-manager/src/picker/rows.rs
+++ b/crates/font-manager/src/picker/rows.rs
@@ -471,6 +471,14 @@ fn filter_chips(
     });
 }
 
+/// The text a row draws, and whether the picker chose it: a face that draws kana replaces the automatic
+/// sample, and a host's own text is kept as it is given.
+#[derive(Clone, Copy)]
+struct RowText<'a> {
+    text: &'a str,
+    auto: bool,
+}
+
 /// The sample of a family row: its text ([`row_text`]) in the regular face of `family` at `size.side × SAMPLE_EM`, in a
 /// band of the thumbnail side `size.side` as the banner's, named "{shown}: {text}" as the font manager names its
 /// samples, so the row keeps the family's name to itself; no face for a family the catalog lacks.
@@ -480,7 +488,7 @@ fn sample<'a>(
     infos: &'a FamilyInfos,
     family: &str,
     shown: &str,
-    text: &str,
+    text: RowText<'_>,
     size: Sample,
 ) -> FontSample<'a> {
     let text = row_text(at, catalog, infos, family, text, shown);
@@ -491,13 +499,12 @@ fn sample<'a>(
 
 /// What `family`'s sample says ([`FamilyInfos::sample_text`]) once its regular face is ready; `text` while it loads,
 /// when the sample shows nothing yet.
-fn row_text(at: &impl FacesCx, catalog: &Arc<Catalog>, infos: &FamilyInfos, family: &str, text: &str, shown: &str) -> String {
-    let Some(info) = infos.families.get(family) else { return text.to_owned() };
+fn row_text(at: &impl FacesCx, catalog: &Arc<Catalog>, infos: &FamilyInfos, family: &str, text: RowText<'_>, shown: &str) -> String {
+    let Some(info) = infos.families.get(family) else { return text.text.to_owned() };
     match faces::shown(at, catalog, Owner::Installed, &info.regular) {
-        Shown::Ready(_) => {
-            faces::bytes(at, Owner::Installed, &info.regular).map_or_else(|| text.to_owned(), |face| infos.sample_text(family, text, shown, &face))
-        }
-        _ => text.to_owned(),
+        Shown::Ready(_) => faces::bytes(at, Owner::Installed, &info.regular)
+            .map_or_else(|| text.text.to_owned(), |face| infos.sample_text(family, text.text, shown, &face, text.auto)),
+        _ => text.text.to_owned(),
     }
 }
 
@@ -530,7 +537,7 @@ fn banner_shown_name(slots: &[Slot], infos: &FamilyInfos, family: &str, language
     });
     row.or_else(|| {
         let english = settings.is_some_and(|s| s.names_in_english);
-        infos.families.get(family).map(|info| shown_name(info, family, language, english))
+        infos.families.get(family).map(|info| shown_name(&info.localized, family, language, english))
     })
     .unwrap_or_else(|| family.to_owned())
 }
@@ -630,6 +637,8 @@ pub(super) fn popup<'a>(picker: &mut FontPicker<'a>, ui: &mut OverlayUi<'_>, cx:
     let banner_text = host_text.or((!plain).then_some(words.sample.as_str()));
     // Every row's sample is the banner's text: the host's text, else the sample word.
     let sample_text = host_text.unwrap_or(words.sample.as_str());
+    // The fallback sample word is the only text the picker chose itself.
+    let sample_auto = host_text.is_none();
     let name = words.list.clone();
     let mut stars: Vec<(String, bool)> = Vec::new();
     let mut over_rows = false;
@@ -650,7 +659,7 @@ pub(super) fn popup<'a>(picker: &mut FontPicker<'a>, ui: &mut OverlayUi<'_>, cx:
                 });
                 let label = words.preview_of.fill(&[("family", shown_name.as_str())]);
                 // What the family's row shows: the text, or its name or first glyphs when the face can't draw it.
-                let shown_text = row_text(faces_at, catalog, &infos, &banner_family, text, &shown_name);
+                let shown_text = row_text(faces_at, catalog, &infos, &banner_family, RowText { text, auto: sample_auto }, &shown_name);
                 FontPreviewBanner::new(label, &shown_name, &shown_text, face).on_white(on_white).show(ui);
             }
             if let Some(filters) = filters.as_mut() {
@@ -731,7 +740,16 @@ pub(super) fn popup<'a>(picker: &mut FontPicker<'a>, ui: &mut OverlayUi<'_>, cx:
                                 if size == ThumbSize::None {
                                     return line;
                                 }
-                                let sample = sample(faces_at, catalog, &infos, &row.family, &row.shown, sample_text, sample_size).on_white(on_white);
+                                let sample = sample(
+                                    faces_at,
+                                    catalog,
+                                    &infos,
+                                    &row.family,
+                                    &row.shown,
+                                    RowText { text: sample_text, auto: sample_auto },
+                                    sample_size,
+                                )
+                                .on_white(on_white);
                                 line.cell_field(SAMPLE, sample, |_| {})
                             }
                         });
```

**What each hunk does.**

1. adds `RowText { text, auto }`: the text a row draws and whether the picker chose it.
2. `sample()` takes `RowText` instead of a `&str`.
3. `row_text()` takes `RowText` and passes `auto` to `FamilyInfos::sample_text`, so a host's own preview text is kept in every row while the picker's fallback word lets a kana face replace it.
4. `banner_shown_name` passes `&info.localized`, the signature change.
5. the popup records `sample_auto = host_text.is_none()`: the fallback sample word is the only text the picker chose itself.
6. the banner preview builds `RowText { text, auto: sample_auto }`.
7. the row sample builds `RowText` the same way, so the banner and the rows agree.

**If this were reverted / how it is checked.** `cargo nextest run -p craft-font-manager`: the picker's row trials. A revert that drops `auto` makes the kana sample replace a host's own text, which the crate's trials for host rows name.


### `crates/font-manager/tests/it/picker.rs`

**Role.** the picker's integration trials: they drive the public API the way a host does.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/font-manager/tests/it/picker.rs`):

```diff
diff --git a/crates/font-manager/tests/it/picker.rs b/crates/font-manager/tests/it/picker.rs
index 9f830a4b4..5e2cd0e38 100644
--- a/crates/font-manager/tests/it/picker.rs
+++ b/crates/font-manager/tests/it/picker.rs
@@ -302,6 +302,36 @@ fn a_click_on_the_focused_closed_field_selects_the_name_so_typing_replaces_it()
     }
 }
 
+#[trial]
+fn classifies_japanese_and_cjk_families() {
+    use craft_font_manager::picker::FontClass;
+    const NONE: [u8; 10] = [0; 10];
+    assert_eq!(FontClass::classify("MS Mincho", 0, NONE, false), Some(FontClass::Serif));
+    assert_eq!(FontClass::classify("ＭＳ 明朝", 0, NONE, false), Some(FontClass::Serif));
+    assert_eq!(FontClass::classify("Yu Gothic", 0, NONE, false), Some(FontClass::SansSerif));
+    assert_eq!(FontClass::classify("游ゴシック", 0, NONE, false), Some(FontClass::SansSerif));
+    assert_eq!(FontClass::classify("Meiryo", 0, NONE, false), Some(FontClass::SansSerif));
+    assert_eq!(FontClass::classify("メイリオ", 0, NONE, false), Some(FontClass::SansSerif));
+    assert_eq!(FontClass::classify("HG行書体", 0, NONE, false), Some(FontClass::Script));
+    assert_eq!(FontClass::classify("HG正楷書体-PRO", 0, NONE, false), Some(FontClass::Script));
+    assert_eq!(FontClass::classify("UD デジタル 教科書体", 0, NONE, false), Some(FontClass::Handwritten));
+    assert_eq!(FontClass::classify("HG創英角ﾎﾟｯﾌﾟ体", 0, NONE, false), Some(FontClass::Handwritten));
+    assert_eq!(FontClass::classify("MS Gothic 等幅", 0, NONE, false), Some(FontClass::Monospace));
+    // A Latin word that merely ends in `song` is not a CJK serif (WindSong is a script family); the foundry stems
+    // keep their Song/Songti reading.
+    assert_eq!(FontClass::classify("WindSong", 0, NONE, false), None, "an English word ending in song is not a serif");
+    assert_eq!(FontClass::classify("STSong", 0, NONE, false), Some(FontClass::Serif));
+    assert_eq!(FontClass::classify("STZhongsong", 0, NONE, false), Some(FontClass::Serif));
+    assert_eq!(FontClass::classify("FZFangSong-Z02", 0, NONE, false), Some(FontClass::Serif));
+    // A generic `pop` fallback sits after the Script markers: `Pop Script` keeps Script, a bare `Pop` is the rounded
+    // display face.
+    assert_eq!(FontClass::classify("Pop Script", 0, NONE, false), Some(FontClass::Script));
+    assert_eq!(FontClass::classify("Pop", 0, NONE, false), Some(FontClass::Handwritten));
+    // A `hei` (黑) suffix is a CJK sans, but not against an explicit script marker: `Xhei Script` is a script.
+    assert_eq!(FontClass::classify("SimHei", 0, NONE, false), Some(FontClass::SansSerif));
+    assert_eq!(FontClass::classify("Xhei Script", 0, NONE, false), Some(FontClass::Script));
+}
+
 fn three_faces() -> Arc<Catalog> {
     catalog_of(&[epaint_default_fonts::HACK_REGULAR, epaint_default_fonts::UBUNTU_LIGHT, INTER_REGULAR])
 }
```

**What each hunk does.**

1. adds `classifies_japanese_and_cjk_families` through `FontClass::classify`: the Japanese names (明朝, ゴシック, メイリオ, 行書体, 楷書体, 教科書体, ﾎﾟｯﾌﾟ体, 等幅) and the edges the markers must not swallow (`WindSong` is no serif, `STSong`/`STZhongsong`/`FZFangSong-Z02` are, `Pop Script` stays Script, `Xhei Script` stays Script, `SimHei` is a sans).

**If this were reverted / how it is checked.** `cargo nextest run -p craft-font-manager --test it`: 1 trial in this hunk; it names each edge so a marker reordered turns it red with the name.


### `crates/ui-contract/src/primitives/mod.rs`

**Role.** the primitives module: what a component draws with, and where the shared types are exported from.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/ui-contract/src/primitives/mod.rs`):

```diff
diff --git a/crates/ui-contract/src/primitives/mod.rs b/crates/ui-contract/src/primitives/mod.rs
index 91e5b45f3..cf7a53659 100644
--- a/crates/ui-contract/src/primitives/mod.rs
+++ b/crates/ui-contract/src/primitives/mod.rs
@@ -2,7 +2,6 @@
 
 mod auto_scroll_mark;
 pub mod backdrop;
-mod color_ranges;
 mod content;
 mod draw;
 mod face;
@@ -35,8 +34,8 @@ mod text_input;
 pub mod textures;
 mod tool;
 
+pub use crate::runtime::egui::text_ink::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
 pub use auto_scroll_mark::AutoScrollMark;
-pub use color_ranges::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
 pub use content::{ContentPainterCx, DocRun, DocText, FaceRun};
 pub use draw::{Dashes, DataStrokeWidth, DataWidth, Draw, PaintShape, StrokeColor, StrokePlace, StrokeWidth, WellFill};
 pub use face::FacePaint;
```

**What each hunk does.**

1. drops `mod color_ranges;`: this fork keeps that module at `crates/ui-contract/src/runtime/egui/text_ink.rs`, so upstream's `primitives/color_ranges.rs` is not carried. Two files with the same four types made two distinct types, which is how `text_adapter.rs` once handed one to the other.
2. re-exports `COLORED_TEXT_LIMIT`, `ColorRange`, `ColorRanges` and `RangeInk` from `crate::runtime::egui::text_ink`, so every existing `primitives::` path still resolves.

**If this were reverted / how it is checked.** `cargo check -p craft-ui-contract`: the re-export is what `runtime/egui/text_edit.rs` and the text widgets import; a revert leaves both names unresolved.


### `crates/ui-contract/src/runtime/egui/mod.rs`

**Role.** the egui runtime's module list: the one place the runtime's submodules are made public.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/ui-contract/src/runtime/egui/mod.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/egui/mod.rs b/crates/ui-contract/src/runtime/egui/mod.rs
index 4e43041ab..976432536 100644
--- a/crates/ui-contract/src/runtime/egui/mod.rs
+++ b/crates/ui-contract/src/runtime/egui/mod.rs
@@ -34,6 +34,7 @@ pub mod style;
 #[cfg(feature = "testing")]
 pub(crate) mod surface;
 pub mod text_edit;
+pub mod text_ink;
 pub mod text_layout;
 pub mod textures;
 pub mod viewports;
```

**What each hunk does.**

1. adds `pub mod text_ink;`, the module this fork moved the colour-range types into.

**If this were reverted / how it is checked.** `cargo check -p craft-ui-contract`: without the line the re-export in `primitives` cannot resolve.


### `crates/ui-contract/src/runtime/egui/text_edit.rs`

**Role.** the one caller of egui's text editing, and the coloured ranges it paints.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/ui-contract/src/runtime/egui/text_edit.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/egui/text_edit.rs b/crates/ui-contract/src/runtime/egui/text_edit.rs
index f8f890a09..5f9135dcb 100644
--- a/crates/ui-contract/src/runtime/egui/text_edit.rs
+++ b/crates/ui-contract/src/runtime/egui/text_edit.rs
@@ -1,6 +1,6 @@
 //! Building `TextEdit` and its state: the one caller of egui's text editing.
 
-use crate::primitives::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
+use crate::runtime::egui::text_ink::{COLORED_TEXT_LIMIT, ColorRange, ColorRanges, RangeInk};
 use crate::runtime::env::Env;
 use craft_theme::TypeRole;
 use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
```

**What each hunk does.**

1. imports the four names from `crate::runtime::egui::text_ink` instead of `crate::primitives`, following the new home.

**If this were reverted / how it is checked.** `cargo check -p craft-ui-contract`; `cargo nextest run -p craft-ui-contract --test it -E 'test(/text/)'` names the editing trials.


### `crates/ui-contract/src/runtime/keys.rs`

**Role.** the key batch a pass carries: presses, releases, chords and the IME's edits.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/ui-contract/src/runtime/keys.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/keys.rs b/crates/ui-contract/src/runtime/keys.rs
index c9ab92e36..963ff2f9f 100644
--- a/crates/ui-contract/src/runtime/keys.rs
+++ b/crates/ui-contract/src/runtime/keys.rs
@@ -214,6 +214,11 @@ struct Batch {
     tabs: Vec<TabPress>,
     /// A lone Alt in a field that holds drafts was refused: the input hook calls `frame::refuse`.
     refused: bool,
+    /// A bare Space release of the pass: it ends a held Space activation (`route::space_held`).
+    space_released: bool,
+    /// A Space release the pass skipped because its press had not come yet: the hook reads it once, so it waits for
+    /// a press in a later pass (`route::space_held`).
+    space_release_pending: bool,
     /// The place of the event the strip reads now among the events the IME engine left in the frame's input: the
     /// engine places its edits by the same count (`ime::take_placed`), so an editor part reads the two in the order
     /// they arrived.
```

**What each hunk does.**

1. adds `space_released` (a bare Space release of the pass) and `space_release_pending` (a release the pass skipped because its press had not come yet; the hook reads it once, so it waits for a later pass). The two fields are what let a Space activation survive the pass boundary.

**If this were reverted / how it is checked.** `cargo nextest run -p craft-ui-contract --test it -E 'test(/keys|activation/)'`: the activation trials drive a press in one pass and a release in the next.


### `crates/ui-contract/src/runtime/keys/route.rs`

**Role.** key routing: which stop a press belongs to, what it activates, and how a release pairs with it.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/ui-contract/src/runtime/keys/route.rs`):

```diff
diff --git a/crates/ui-contract/src/runtime/keys/route.rs b/crates/ui-contract/src/runtime/keys/route.rs
index adf878984..77ca561bb 100644
--- a/crates/ui-contract/src/runtime/keys/route.rs
+++ b/crates/ui-contract/src/runtime/keys/route.rs
@@ -19,6 +19,19 @@ use std::sync::Arc;
 /// The begin hook's intents: the pass's key events, AccessKit requests and claimed chords, routed to the
 /// focused component (or to the component that owns a requested node). Returns how the pass's Escapes split
 /// between the captured press and the components.
+/// A held Space: a pass with neither a release nor a pending one clears the hold (a Space pressed in an earlier pass
+/// is still down), and the pass that brings the release activates the stop that was pressed - as a mouse release
+/// clicks, and even when the focus has moved since, since the held stop's member and root are what the release has.
+fn space_release(ctx: &Context, batch: &Batch, routed: &mut HashMap<Option<Id>, Routed>, activated: &mut IdMap<Id>) {
+    if !batch.space_release_pending && !batch.space_released {
+        return;
+    }
+    if let Some(held) = space_held::held(ctx) {
+        space_held::clear(ctx);
+        route_activate(ctx, &held.record(), routed, activated);
+    }
+}
+
 pub(crate) fn begin(ctx: &Context, press_captured: bool) -> EscapeRouting {
     let os = crate::runtime::windows::os_of(ctx);
     let target = focus::focused_rec(ctx);
@@ -97,6 +110,10 @@ pub(crate) fn begin(ctx: &Context, press_captured: bool) -> EscapeRouting {
         .map(|(at, _)| at)
         .chain(batch.presses.iter().filter(|press| held_press(press)).filter_map(|press| press.text))
         .collect();
+    // The release ends a Space hold whatever holds the focus, and with no stop focused at all: the stop
+    // that took the press is the one the release activates, and leaving the hold behind would let a later,
+    // unrelated Space release activate it.
+    space_release(ctx, &batch, &mut routed, &mut activated);
     if let Some(rec) = &target {
         for (press, taken) in batch.presses.iter().zip(&mut consumed).filter(|(press, taken)| !press.canvas && **taken == Taken::No) {
             *taken = if let Some(id) = hover_delete.filter(|id| Some(*id) != target.as_ref().map(|rec| rec.stop.id))
@@ -914,6 +931,8 @@ enum PressRoute {
     Move(NavMove, MoveMods),
     /// The stop's activation.
     Activate,
+    /// The press of Space on a stop that activates on it: the release is the activation.
+    Space,
     /// A close of the dropdown layer whose opener has the focus.
     Close(Id),
     /// An intent of the stop.
@@ -973,7 +992,13 @@ fn press_route(ctx: &Context, os: Os, rec: &StopRec, press: &Press, driven: Opti
         // app's.
         None if press.key == Key::Enter && stop.keys.activate.enter() && (plain || !commands::binds_scoped(ctx, &chord)) => PressRoute::Activate,
         None if press.key == Key::Enter && !press.mods.cmd && !press.mods.ctrl => PressRoute::Intent(Intent::Submit),
-        None if press.key == Key::Space && plain && stop.keys.activate.space() => PressRoute::Activate,
+        // Space activates only a stop that asks for it (a button, a rail tool, a member of a roving group): the
+        // release activates, as a mouse release does, and the press alone does nothing. `apply_press` holds the
+        // button down for the frames between. Every other stop leaves Space to the app, where it is the canvas's Hand
+        // key.
+        // Space activates a stop that asks for it, as a button does, whether it names Space there
+        // (`space_activates`) or among its activation keys (`ActivateKeys::Space`/`Both`).
+        None if press.key == Key::Space && plain && (stop.keys.space_activates || stop.keys.activate.space()) => PressRoute::Space,
         None if press.key == Key::Tab && plain && stop.keys.keep == focus::KeepKeys::Tab => PressRoute::Intent(Intent::Tab),
         // A document canvas's editor reads Shift+Tab itself (a word processor's outdent, the previous slot of an
         // equation). No other stop that keeps Tab gets it as an intent.
@@ -1024,7 +1049,19 @@ fn apply_press(
                 push(routed, id, Intent::Move(mv, mods), horizontal);
             }
         }
-        PressRoute::Activate => route_activate(ctx, rec, routed, activated),
+        PressRoute::Activate => {
+            space_held::clear(ctx);
+            route_activate(ctx, rec, routed, activated);
+        }
+        // The Space key activates on its release, as a click does: the press holds the stop, and the pass that brings
+        // the release activates it once (`space_release`), even when the focus moved in between.
+        // An auto-repeat keeps the hold it found: the stop that took the press is the one the release
+        // activates, so a repeat must neither create a hold nor replace one with a stop focused since.
+        PressRoute::Space => {
+            if !press.repeat {
+                space_held::hold(ctx, &rec.stop);
+            }
+        }
         PressRoute::Close(layer) => overlay::request_close(ctx, layer, overlay::CloseReason::Requested),
         PressRoute::Intent(intent) => push(routed, id, intent, false),
         PressRoute::Nudge(nudge) => routed.entry(id).or_default().nudge = Some(nudge),
@@ -1032,6 +1069,56 @@ fn apply_press(
     Taken::Yes
 }
 
+/// The stop whose Space is down: the press takes nothing, and the pass that brings the release activates the stop,
+/// which is what a mouse release does. A button that pressed its widget down here would stay pressed forever when the
+/// key up came before that widget was drawn.
+mod space_held {
+    use crate::runtime::egui::memory;
+    use crate::runtime::focus::{Stop, StopRec};
+    use egui::{Context, Id};
+
+    /// The stop a Space is down on. The runtime keeps it rather than that pass's record: the release may come with
+    /// another stop focused, and the activation belongs to the one that was pressed.
+    #[derive(Clone, Debug)]
+    pub(super) struct Held {
+        pub(super) id: Id,
+        pub(super) root: Id,
+        pub(super) group: Option<Id>,
+    }
+
+    /// The key of the hold in the context's memory: one per context, so two fixtures never share a hold.
+    fn key(ctx: &Context) -> Id {
+        memory::unique(("craft_ui.keys.space_held", ctx.viewport_id()))
+    }
+
+    /// The stop whose Space was released this pass.
+    pub(super) fn held(ctx: &Context) -> Option<Held> {
+        memory::peek_clone(ctx, key(ctx))
+    }
+
+    /// Holds `stop` until its Space release arrives: the press activates nothing on its own.
+    pub(super) fn hold(ctx: &Context, stop: &Stop) {
+        let held = Held { id: stop.id, root: stop.root, group: stop.group };
+        memory::put(ctx, key(ctx), held);
+    }
+
+    /// The pass is over: the stop is no longer the one being activated.
+    pub(super) fn clear(ctx: &Context) {
+        memory::take::<Held>(ctx, key(ctx));
+    }
+
+    impl Held {
+        /// The stop the release activates, as a record of its own: the release may come with nothing focused or with
+        /// another stop focused.
+        pub(super) fn record(&self) -> StopRec {
+            let mut stop = Stop::new(self.id, crate::runtime::focus::KeyUse::of(craft_behavior::Input::Pointer));
+            stop.root = self.root;
+            stop.group = self.group;
+            StopRec { stop, scope: None, group_position: false }
+        }
+    }
+}
+
 /// `Activate` of a group member goes to the group's root, which reads `activated_member`. A child or part of a
 /// collection row activates itself.
 fn route_activate(ctx: &Context, rec: &StopRec, routed: &mut HashMap<Option<Id>, Routed>, activated: &mut IdMap<Id>) {
```

**What each hunk does.**

1. adds `space_release()`: a pass with neither a release nor a pending one clears the hold (a Space pressed in an earlier pass is still down); the pass that brings the release activates the stop that was pressed, as a mouse release clicks, even when the focus has moved since.
2. calls it in `begin()` before the focus-dependent routing, so the release ends the hold whatever holds the focus, and with no stop focused at all.
3. adds `PressRoute::Space`: the press of Space on a stop that activates on it; the release is the activation.
4. `press_route` sends Space to `PressRoute::Space` for a stop that asks for it, either by naming Space (`space_activates`) or among its activation keys (`ActivateKeys::Space`/`Both`). Every other stop leaves Space to the application, where it is the canvas's Hand key.
5. `apply_press`: `PressRoute::Activate` clears any hold first (an Enter that activates must not leave a Space hold behind), and `PressRoute::Space` holds the stop unless the press is an auto-repeat, so a repeat neither creates a hold nor replaces one with a stop focused since.
6. adds `mod space_held`: `Held { id, root, group }` kept in the context's memory under one key per context (two fixtures never share a hold), with `held`, `hold`, `clear`, and `record()` rebuilding a `StopRec` so the release can route an activation for a stop that is no longer focused.

**If this were reverted / how it is checked.** `cargo nextest run -p craft-ui-contract --test it -E 'test(/activation|keys/)'`: the activation trials press Space, move the focus, release, and assert one activation; a revert activates on the press instead, which those trials name.


### `crates/ui-contract/tests/it/runtime/mod.rs`

**Role.** the module list of the runtime's integration-trial binary.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/ui-contract/tests/it/runtime/mod.rs`):

```diff
diff --git a/crates/ui-contract/tests/it/runtime/mod.rs b/crates/ui-contract/tests/it/runtime/mod.rs
index c30407d52..5438aa2e5 100644
--- a/crates/ui-contract/tests/it/runtime/mod.rs
+++ b/crates/ui-contract/tests/it/runtime/mod.rs
@@ -1,3 +1,4 @@
+pub(crate) mod activation;
 pub(crate) mod alt_code;
 pub(crate) mod chord_fallthrough;
 pub(crate) mod command_states;
```

**What each hunk does.**

1. registers `pub(crate) mod activation;`, the trial file that drives an activation across passes.

**If this were reverted / how it is checked.** `cargo nextest run -p craft-ui-contract --test it`: without the line the activation trials are not compiled, and the count drops.


### `crates/ui-panels/src/rails/flyout.rs`

**Role.** the rail's flyout button: the face that runs a tool's command and opens its flyout.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/ui-panels/src/rails/flyout.rs`):

```diff
diff --git a/crates/ui-panels/src/rails/flyout.rs b/crates/ui-panels/src/rails/flyout.rs
index 4f95ab1e6..fa2676876 100644
--- a/crates/ui-panels/src/rails/flyout.rs
+++ b/crates/ui-panels/src/rails/flyout.rs
@@ -5,7 +5,7 @@ use super::words::RailWords;
 use crate::buttons::{IconButton, PopupMark};
 use crate::contract::overlay::{Anchor, Place};
 use crate::contract::{
-    Access, Common, Component, Cx, DragPreview, Focus as _, MeasureCx, Name, NoValue, Outcome, OverlayUi, Overlays as _, PaintUi, PartsCx,
+    Access, Common, Component, Cx, DragPreview, Focus as _, Input, MeasureCx, Name, NoValue, Outcome, OverlayUi, Overlays as _, PaintUi, PartsCx,
     Pointer as _, PopupKind, Props as _, Remember as _, Role, Show as _, ShowContainer as _, Trigger, WordSetCx as _,
 };
 use crate::display::TargetMark;
@@ -14,6 +14,7 @@ use crate::menu::{self, Menu, MenuItem};
 use crate::primitives::{IconSpec, PaintShape, StrokeWidth};
 use crate::runtime::commands::{CommandRef, FireSource, ResolvedCommand};
 use crate::runtime::env::Label;
+use crate::runtime::focus::KeyUse;
 use crate::style::{ComponentStyle, FocusLook, GlyphRole, StyleColor, StyleCx};
 use craft_behavior::overlay::{Align, Side};
 use craft_behavior::{CursorIcon, HitLevel, HitPriority, IconId, Metrics, PartKey, PointerButton, PressPhase, Sense, Value};
@@ -243,6 +244,8 @@ impl<'a, T: Value + 'static> FlyoutButton<'a, T> {
 
 impl<T: Value + 'static> Component for FlyoutButton<'_, T> {
     const ROLE: Role = Role::BUTTON;
+    /// Space runs the face's command as a tap does: the focus has no held press, so it opens no flyout.
+    const KEYS: KeyUse = KeyUse::of(Input::Pointer).with_space_activation();
     const SHOWS_LABEL: bool = false;
     type Style = FlyoutButtonStyle;
     type Output = FlyoutOutput<T>;
```

**What each hunk does.**

1. adds `Input` to the contract import, which `KeyUse::of(Input::Pointer)` needs below.
2. imports `crate::runtime::focus::KeyUse`, the type of the constant the next hunk adds.
3. gives the button `const KEYS: KeyUse = KeyUse::of(Input::Pointer).with_space_activation()`: Space runs the face's command as a tap does, and because the focus has no held press, no flyout opens.

**If this were reverted / how it is checked.** `cargo nextest run -p craft-ui-panels`: the rail's trials. Without `KEYS` the button asks for no Space, so Space reaches the canvas instead of running the tool.


### `crates/ui-widgets/tests/it/pickers/date.rs`

**Role.** the date picker's trials: parsing at a precision, and moving across month and year edges.

**The diff, verbatim** (`git diff 38cd9c4d7^2 38cd9c4d7 -- crates/ui-widgets/tests/it/pickers/date.rs`):

```diff
diff --git a/crates/ui-widgets/tests/it/pickers/date.rs b/crates/ui-widgets/tests/it/pickers/date.rs
index 620c89691..7f8ae364a 100644
--- a/crates/ui-widgets/tests/it/pickers/date.rs
+++ b/crates/ui-widgets/tests/it/pickers/date.rs
@@ -1,7 +1,7 @@
 //! Date values and the calendar maths: parsing at a precision, and moves across month and year edges.
 
 use craft_behavior::NavMove;
-use craft_i18n::{DateFormat, Weekday};
+use craft_i18n::{DateFormat, NameLength, Weekday};
 use craft_ui::buttons::Button;
 use craft_ui::contract::{Bind, Show as _, ShowContainer as _};
 use craft_ui::pickers::{CalendarPopover, CalendarView, DatePicker, DatePrecision, PickedDate};
@@ -220,6 +220,11 @@ fn today_is_centred_and_clear_waits_for_a_value() {
     let texts = fixture.texts();
     let at = |word: &str| texts.iter().find(|run| run.text == word).unwrap_or_else(|| panic!("{word} is painted")).rect.center().x;
     assert!(texts.iter().all(|run| run.text != "Clear"), "no value, no Clear");
-    let middle = (at("Su") + at("Sa")) / 2.0;
+    // The heads follow the system region (`Env::dates`), so the trial reads them from that format
+    // instead of assuming English on whatever machine runs it.
+    let dates = DateFormat::new(&craft_i18n::Region::system());
+    let sunday = dates.weekday_name(Weekday::Sunday, NameLength::Short);
+    let saturday = dates.weekday_name(Weekday::Saturday, NameLength::Short);
+    let middle = (at(&sunday) + at(&saturday)) / 2.0;
     assert!((at("Today") - middle).abs() < 6.0, "Today is centred: {} against {middle}", at("Today"));
 }
```

**What each hunk does.**

1. imports `NameLength`.
2. reads the calendar's weekday heads from `DateFormat::new(&Region::system())` instead of assuming `Su` and `Sa`: the heads follow the system region, so a machine set to another language failed the trial with English names.

**If this were reverted / how it is checked.** `cargo nextest run -p craft-ui-widgets --test it -E 'test(/date/)'`: `today_is_centred_and_clear_waits_for_a_value` is the trial; on a Japanese-locale machine the old form fails and this one passes.

## The repair commit `54f86174b`

`54f86174b` is two files, +22 / −1: `CHANGELOG.md` (the `## v1.1.4` block above `## Unreleased`, which the
release reads) and the units cell below.

### `crates/color-ui/src/ui/picker/channel.rs`

**Role.** the colour picker's channel rows, including the units cell.

**The diff, verbatim** (`git show 54f86174b -- crates/color-ui/src/ui/picker/channel.rs`):

```diff
diff --git a/crates/color-ui/src/ui/picker/channel.rs b/crates/color-ui/src/ui/picker/channel.rs
index 3b2e71065..2fdba4aee 100644
--- a/crates/color-ui/src/ui/picker/channel.rs
+++ b/crates/color-ui/src/ui/picker/channel.rs
@@ -13,7 +13,6 @@ use craft_ui::contract::{
 use craft_ui::form::{Field, FieldDecimals, SliderField, SliderFieldLayout};
 use craft_ui::layout_components::Row;
 use craft_ui::primitives::{PaintShape, StrokeWidth};
-use craft_ui::runtime::egui::memory;
 use craft_ui::runtime::env::{Label, UnitKind};
 use craft_ui::runtime::memory::sub;
 use craft_ui::runtime::pointer;
```

**What each hunk does.**

1. removes the import `craft_ui::runtime::egui::memory`, which the merge left unused; `cargo clippy -- -D warnings` fails on it.

**If this were reverted / how it is checked.** `cargo clippy -p craft-color-ui --all-targets -- -D warnings`: clean after the repair, `error: unused import` before it.

## Upstream lines that forced each answer

Each line is quoted with its path and line number, at the revision named, so the answer can be checked against
the code that asked for it.

1. `crates/ui-contract/src/runtime/keys/route.rs:976` at `38cd9c4d7^2` — `None if press.key == Key::Space && plain && stop.keys.activate.space() => PressRoute::Activate,`. Upstream activated on the press. A press whose activation waits for a widget that the same pass may not draw leaves a button held forever when the key up comes first, so the fork routes Space to `PressRoute::Space` (`route.rs:1001`) and activates on the release.
2. `crates/ui-contract/src/runtime/keys/route.rs:438` at `38cd9c4d7^2` — `// was scalar's: only a release with no press of its own is paired to a scalar press by its key here.` The release can arrive in a later pass, with another stop focused, which is why the hold lives in the context's memory (`route.rs:1075`) rather than in the pass.
3. `crates/ui-contract/src/primitives/mod.rs:5` at `38cd9c4d7^2` — `mod color_ranges;`. Upstream's own module. The fork's copy is `crates/ui-contract/src/runtime/egui/text_ink.rs`, so `primitives/mod.rs:37` re-exports that file's four names and upstream's module is not compiled.
4. `crates/ui-contract/src/runtime/egui/mod.rs` at `38cd9c4d7^2` — the module list has no line containing `text_ink` (measured: none). The merged file adds `pub mod text_ink;` in its alphabetical place.
5. `crates/font-manager/src/picker/rank.rs:129` at `38cd9c4d7` — `fn draws(face: &FaceBytes, sample: &str, shown: &str, auto: bool) -> Option<String>`. Upstream's `draws`, with the fork's `auto` argument: the kana sample is taken only when the picker chose the text.
6. `crates/font-manager/src/picker/rank.rs:206` at `38cd9c4d7` — `pub(super) fn shown_name(localized: &[LocalizedName], family: &str, language: &str, english: bool) -> String`. The localized list is what the Japanese rule reads; the face data it used to receive is not.
7. `crates/ui-panels/src/rails/flyout.rs:248` at `38cd9c4d7` — `const KEYS: KeyUse = KeyUse::of(Input::Pointer).with_space_activation();`. Upstream's key use says a pointer stop; the fork adds Space activation so the rail's face answers it.
8. `crates/ui-widgets/tests/it/pickers/date.rs:225` at `38cd9c4d7` — `let dates = DateFormat::new(&craft_i18n::Region::system());`. The calendar's heads follow the region, so the trial reads them from the same format the calendar uses.

## What Was Checked

- `cargo check --workspace --all-targets`: 0 errors, 5 min 33 s, no repair needed after the merge.
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: passes.
- `craft-design-lint`: 28 of 28, `mapped_crates_have_no_findings` reports 0 findings.
- the workspace suite (`cargo nextest run --workspace`, `CARGO_BUILD_JOBS=4`, 4 test threads): **20,797 passed,
  0 failed, 67 skipped**, 1,240 s.
- `craft-ipc discovery::dir::tests::resolve_points_at_a_private_craft_dir` needs `LOCALAPPDATA`: it fails
  without it and passes with it set (both measured).

## What this does not prove

- The suite ran on Windows. The macOS and Linux paths of the key routing and the text ink were not run here.
- The Japanese rules are read from the parser and the trials' names, not from every installed Japanese face on
  this machine: the trials name the classes, and a face whose name matches none of the markers stays
  unclassified.
- `Cargo.lock` is not part of this merge: craft-libs is the workspace itself.
- The changelog's `## Unreleased` block is upstream's text, copied as it arrived; this release does not claim
  anything about it.
