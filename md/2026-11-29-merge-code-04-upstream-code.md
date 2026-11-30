# 04 - the upstream lines that forced each answer

Each line is quoted with its path and line number, at the revision named. The two sections are the ones
the release bodies carry, so no line of either is retyped by hand.

## photocraft

Each line is quoted with its path and line number, so the answer can be checked against the code that asked for
it.

1. `crates/ui-egui/src/canvas/document_windows.rs:65` at `ba409bd7f` — `pub(crate) fn full_screen_shows_active(app: &PhotocraftApp) -> bool`. Upstream `63ee08a5b` decides there which document a pass shows in a full-screen mode, so a pass is no longer always the main viewport's. The fork's answer is `canvas.rs:179` (`app.current_viewport = …`) and the viewport the window records at `document_windows.rs:106`.
2. `crates/ui-egui/src/canvas/document_windows.rs:76` at `ba409bd7f` — `if full_screen_shows_active(app)`. That single-document branch is why the fork's per-window transfer needs a place to finish: it now runs at `document_windows.rs:138`, inside the window body, so it completes whichever branch drew.
3. `crates/engine-core/src/lib.rs:138` at `ba409bd7f` — `pub use cmd::sam3_select_cmds;`. Upstream's list at `ba409bd7f^2` has no such line: the module is the fork's own, and the export is what keeps its command table on the crate's surface.
4. `crates/engine/tests/it/smart_filter_stages.rs` at `ba409bd7f^2` — the whole file is upstream's new copy of a trial the fork already carries at `crates/engine/tests/global_state/smart_filter_stages.rs`. Measured: one trial each, the same name, and the fork's copy adds `crate::lock(&crate::PROCESS)` and `crate::purge_all_caches()`. The fork's answer is to keep its copy and not compile upstream's a second time.
5. `crates/ui-egui/src/prefs/prefs_ui/tests.rs:1846` at `ba409bd7f` — `/// The rows of Preferences › Performance that draw their own label or heading show it once: the window adds no second`. Upstream `8c807a9a0`'s rule is that a control in a field's row paints its own label, so this comment and the expectation below it are what the repair rewrote.
6. `crates/ui-egui/src/dialogs/file_ui/custom_paper_tests.rs:93` at `ba409bd7f` — `pub(super) fn click(h: &mut Harness<'_, Box<PhotocraftApp>>, label: &str)`. The `reveal` helper beside it is what the wider popover padding (`c0461c346`) broke: it wheeled three lines a step over a list that now fits one row fewer, and skipped `A4`.

## craft-libs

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

> Paths updated 2026-12-01, against the tree after v1.4.9. The paths above are the ones this
> document was written against; what the tree holds now:
> - `crates/engine/tests/it/smart_filter_stages.rs` -> `crates/engine/tests/global_state/smart_filter_stages.rs`

