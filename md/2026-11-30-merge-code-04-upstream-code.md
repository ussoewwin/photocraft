# The upstream lines behind each change, 2026-11-30 merge

Every adaptation in this merge was forced by a specific upstream line. This document quotes those lines
with their path and line number, says what they do, and says why the fork could not take them as they
stand.

The quotes are `git show <upstream-commit>:<path>` at generation time, never retyped.

| repository | upstream commit quoted |
|---|---|
| craft-libs | `f6aeb6b15` |
| photocraft | `006b03388` |
## craft-libs
### 1. `crates/nightly/src/validate.rs` — the resolver returns `Result`

**The upstream lines.**

```rust
  184| /// must resolve to an absolute directory boundary rather than being silently dropped.
  185| #[cfg(any(unix, windows))]
  186| fn configured_boundary(env: &dyn Env, key: &'static str) -> Result<Option<PathBuf>, ProfileError> {
  187|     let Some(value) = env.var_os(key).filter(|v| !v.is_empty()) else { return Ok(None) };
  188|     let path = PathBuf::from(value);
  189|     if !path.is_absolute() || path.components().any(|part| matches!(part, Component::ParentDir)) {
  190|         return Err(ProfileError::InvalidStableBoundary(key));
  191|     }
  192|     Ok(Some(path))
  193| }
  194| 
  195| #[cfg(any(unix, windows))]
  196| fn required_boundary(env: &dyn Env, key: &'static str) -> Result<PathBuf, ProfileError> {
  197|     configured_boundary(env, key)?.ok_or(ProfileError::MissingStableBoundary(key))
  198| }
  199| 
  200| fn stable_os_base_dirs(env: &dyn Env) -> Result<Vec<PathBuf>, ProfileError> {
  201|     let mut bases = Vec::new();
```

**What they do.** `configured_boundary` reads an environment variable and returns `Ok(None)` when it is
unset or empty, `Err(ProfileError::InvalidStableBoundary(key))` when it is relative or holds `..`, and
the path otherwise. `required_boundary` turns the `None` into `Err(ProfileError::MissingStableBoundary(key))`.

**Why the fork could not take them as they stand.** The fork's `parent_traversal_in_profile_root_is_refused`
built its path with `tmp.path().join("a").join("..").join("b")`. `TempDir` on Windows returns a verbatim
`\\?\` path, and `PathBuf::push("..")` against a verbatim path **pops** the last component instead of
appending one, so the test's path never contained a `..` component and the assertion passed only because
the root was refused for being verbatim. Upstream's resolver now walks `Component::ParentDir`, so the test
must present one: the fork builds it as text.

**The fork's answer.** Keep upstream's resolver whole; keep the fork's test change.

```rust
let sep = std::path::MAIN_SEPARATOR_STR;
let mut traversal = tmp.path().as_os_str().to_owned();
traversal.push(format!("{sep}a{sep}..{sep}b"));
```

**The check.** `cargo test -p craft-nightly --lib validate` — the test fails on Windows without the change.
### 2. `crates/ui-contract/src/runtime/layout_memory.rs` and `layout/label.rs` — the baseline pair is renamed

**The upstream lines.**

```rust
  528|     });
  529| }
  530| 
  531| /// Stores `baseline`, the distance from the top of the control of the labeled row `row` to its first baseline, for the
  532| /// next pass's label placement. With the control's `size`, it also notes the baseline for the first appearance of
  533| /// later rows with a control of that size ([`control_baseline_kind`]).
  534| pub(crate) fn record_control_baseline(ctx: &Context, row: Id, size: Option<craft_theme::ControlSize>, baseline: f32) {
  535|     record(ctx, crate::runtime::memory::sub(row, "baseline"), Vec2::new(0.0, baseline));
  536|     if let Some(size) = size {
  537|         note_typical(ctx, control_baseline_kind(size), Vec2::new(0.0, baseline));
  538|     }
  539| }
  540| 
  541| /// The key the baselines of the controls of `size` are noted under ([`typical`]).
  542| pub(crate) fn control_baseline_kind(size: craft_theme::ControlSize) -> Id {
```

```rust
   20| pub fn record_control_baseline(ui: &Ui, id: Id, size: ControlSize, baseline: f32) {
   21|     layout_memory::record_control_baseline(ui.ctx(), id, Some(size), baseline);
   22| }
   23| 
   24| /// The first baseline of the control of `size` of the row `id`, from its top, as `record_control_baseline` stored it
   25| /// last pass. A control that paints no text stored its center line instead; the label's baseline then sits where its
   26| /// text is centered on that line. A row that stored neither (on its first appearance) takes the baseline the last
   27| /// control of `size` stored before this pass, and its own baseline is compared with that one when it records.
   28| pub fn control_baseline(ctx: &egui::Context, id: Id, size: ControlSize, label: Vec2, label_baseline: f32) -> Option<f32> {
   29|     let own = layout_memory::read(ctx, sub(id, "baseline"))
   30|         .map(|size| size.y)
```

**What they do.** `record_control_baseline` writes a row's first baseline under `sub(row, "baseline")` and,
when the control's size is known, notes it under `control_baseline_kind(size)` for later rows of that
size. `layout/label.rs`'s public `record_control_baseline` forwards to it, and the access scope calls the
same runtime function at the container's report step.

**Why the fork could not take them as they stand.** Nothing in the names broke the fork: the merge kept
the fork's older copy (`record_baseline`, `baseline_kind`) beside upstream's renamed pair, so the file
carried two functions that did the same work and only one of them was called. The merge also concatenated
the two doc blocks, leaving `record_baseline` with a leading paragraph about `note_typical`.

**The fork's answer.** Delete the older pair (`36ec57161`), keeping upstream's names only.

**The check.** `cargo clippy --workspace --all-targets -- -D warnings` — before the repair it reported
`function 'record_baseline' is never used` and `function 'baseline_kind' is never used`.
### 3. `crates/ui-patterns/src/patterns/presets/browser.rs` — the derive now owns `host_version`

**The upstream lines.**

```rust
  364|     /// The version of everything the host's closures read: the tip painter (`tip`), the row menu's rows (`row_items`),
  365|     /// the drop rules (`takes_drop`) and the payload maps (`drag_payload`). The host gives a new version whenever one
  366|     /// of them would answer differently. While the version holds and nothing reaches the presets, their view repaints
  367|     /// its last run; without a version a browser with any of those closures runs its view in every pass.
  368|     #[prop]
  369|     host_version: Option<u64>,
```

**What they do.** `#[prop]` on `host_version: Option<u64>` makes the props derive generate the builder
`PresetBrowser::host_version(self, u64)`.

**Why the fork could not take it as it stands.** The fork had written that builder by hand and marked it
with `// design: allow[props/hand-setter]`, and it registered the marker in
`design/exceptions/craft-ui-patterns/presets.toml` with `count = 1`. With the derive generating the same
setter, the hand-written one is a duplicate definition (`error[E0592]: duplicate definitions with name
'host_version'`) and the exception has no site left.

**The fork's answer.** Drop the hand-written builder and the exception entry (`36ec57161`).

**The check.** `cargo nextest run -p craft-design-lint` — a stale entry fails with
`error[exception/stale] ... lists 1 site(s) of 'props/hand-setter' but 0 exist`.
## photocraft
### 4. `Cargo.toml` — upstream pins its own `craft-libs`

**The upstream lines.**

```rust
   15| craft = { git = "https://github.com/storytold/craft-libs", rev = "f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa", default-features = false }
   16| craft-tracked = { git = "https://github.com/storytold/craft-libs", rev = "f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa" }
   17| craft-ui-macros = { git = "https://github.com/storytold/craft-libs", rev = "f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa" }
   18| # internal
   19| photocraft-geom = { path = "crates/geom" }
```

**What they do.** Every craft crate resolves to `storytold/craft-libs` at
`f0f9bb38ff21cd1bf7fa68f08f9f0cc7f22983fa`.

**Why the fork could not take it.** The fork's product is built on its own craft-libs fork; resolving to
`storytold`'s commit drops every craft-libs change the fork carries.

**The fork's answer.** 41 pins to `36ec57161deb5b1d9f0e076ffe9fe5d6c7bc9840`, the merge commit of the
fork's craft-libs, plus `craft-nightly` (named by upstream's `apps/photocraft` for the first time) at the
same revision.

**The check.** `cargo metadata --format-version 1` lists no `craft-libs?rev=f0f9bb38`; `cargo fetch` exits 0.
### 5. `crates/ui-egui/src/canvas/paint_tool.rs` — the Paint Bucket fills on the release

**The upstream lines.**

```rust
   85|     /// Where the Paint Bucket was pressed: it fills there on the release (#17744).
   86|     pub(crate) bucket: Option<[f64; 2]>,
```

```rust
  303|     // The Paint Bucket fills on the release, at the press point (#17744): nothing changes while
  304|     // the button is held, and the drag is ignored.
  305|     if button == PointerButton::Primary && tool == Tool::PaintBucket {
  306|         state.bucket = Some(at);
  307|         return ToolAction::Claimed;
```

```rust
  443|                 return;
  444|             }
  445|             if let Some(at) = state.bucket.take() {
  446|                 click_tool(app, Tool::PaintBucket, at);
  447|                 return;
```

```rust
  476|     fn cancel(&mut self, _reason: CancelReason, cx: &mut ToolContext<'_>) {
  477|         let Self { scope, state } = self;
  478|         scope.with_app(|app| {
  479|             drop_stroke(app, state);
  480|             state.bucket = None;
  481|             with_resize(app, |r, app| r.cancel(app, cx));
  482|             // A cancelled right-press (Escape) ends the HUD whoever opened it; the held button's release is then no gesture.
```

**What they do.** The press stores the point in `state.bucket`; the release takes it and runs
`click_tool(app, Tool::PaintBucket, at)`; a cancel drops it.

**Why the fork could not take it as it stands.** The fork's `PaintState` carries another field,
`drag: InsideSelectionDrag`, for the Quick Selection outline drag (#11837), and the fork's `cancel` has a
different shape: it borrows `state` mutably and passes `reason` to `drag.cancel`. The merge took the
field and the press/release hunks but its `cancel` came from the fork's shape, so `state.bucket = None;`
was absent.

**The fork's answer.** Keep both fields and both paths, and add the missing line to the fork's `cancel`
(`dd7241826`).

**The check.** `cargo nextest run -p photocraft-ui-egui` — the bucket release test fails without the field;
an Escape cancelling a bucket press leaves the click pending without the `cancel` line.
### 6. `crates/ui-egui/src/canvas/cursor_policy.rs` and `tools/brush_cursor.rs` — two badge mechanisms

**The upstream lines.**

```rust
   42| pub(crate) fn quick_selection_badge(app: &PhotocraftApp, mods: Mods) -> Option<CursorBadge> {
   43|     (app.ui.tool == Tool::QuickSelection && mods.alt && !mods.shift && !mods.ctrl && super::tool_feedback::has_selection(app)).then_some(CursorBadge::Subtract)
```

```rust
  167|     // Lock or a small tip give were not measured and stay as they are.
  168|     let held = Mods { alt: option, shift: cx.mods.shift || app.ui.shell.latched.shift, ..cx.mods };
  169|     match (cursor, crate::canvas::cursor_policy::quick_selection_badge(app, held)) {
  170|         (Cursor::Painted(ring), Some(badge)) => Cursor::Painted(ring.marked(centre, Some(badge))),
  171|         (cursor, _) => cursor,
  172|     }
```

```rust
   73| /// Object Selection's pointer (#12865): a crosshair centred on the hotspot with a small dotted
   74| /// rectangle at its lower right, the same with ⇧, ⌥ or ⇧⌥ held (the keys still add, subtract and
   75| /// intersect, but draw no + / − / ×). The options bar's own mode (`bar_badge`, #12853) keeps the
   76| /// badged crosshair, with Precise Other Cursors or Caps Lock too, as before. Otherwise Precise
   77| /// Other Cursors (or Caps Lock, `precise`) keep the plain crosshair, as before: the reference was
   78| /// not measured in either case.
   79| pub(crate) fn object_selection_cursor(bar_badge: Option<CursorBadge>, precise: bool) -> Cursor {
   80|     match bar_badge {
   81|         Some(badge) => PaintedCursor::badged(craft::behavior::CursorIcon::Crosshair, badge).into(),
   82|         None if precise => Cursor::Painted(PaintedCursor::Crosshair),
   83|         None => Cursor::Painted(PaintedCursor::outline(object_selection_rings())),
   84|     }
   85| }
```

**What they do.** `quick_selection_badge` returns `Some(CursorBadge::Subtract)` while ⌥ is held on the
Quick Selection tool, and `brush_cursor.rs` folds it into the brush badge. `object_selection_cursor`
builds Object Selection's own pointer from the options bar's badge.

**Why the fork could not take them as they stand.** The fork replaced the `quick_selection_badge` route:
its `brush_cursor.rs` computes the badge from `tool_feedback::bar_mode` and the live modifier state and
calls `BrushCursor::badge`. Upstream's function therefore has no caller in the fork, and restoring it fails
`-D warnings` with `function 'quick_selection_badge' is never used`. The Object Selection function, by
contrast, is new in this range and the fork's retouch tool calls it.

**The fork's answer.** Take upstream's `object_selection_cursor` / `object_selection_rings` and the
`CursorBadge` import; drop `quick_selection_badge` (`dd7241826`).

**The check.** `cargo xtask ci lint` — its clippy step is the one that reported the dead code.
### 7. `crates/ui-egui/src/canvas/tools/retouch.rs` — Object Selection gets its own cursor

**The upstream lines.**

```rust
  285|         let at = cx.pointer.as_ref().map(|pointer| doc_point(pointer, cx));
  286|         if self.tool == Tool::ObjectSelection {
  287|             // No + / − / × for ⇧, ⌥ or ⇧⌥ (#12865): only the options bar's own mode shows.
  288|             let bar = self.scope.with_app(|app| tool_feedback::selection_op(Tool::ObjectSelection, app.ui.selection_mode, Mods::NONE, true).badge());
  289|             return crate::canvas::cursor_policy::object_selection_cursor(bar, cx.precise());
  290|         }
  291|         let badge = self.scope.with_app(|app| match self.tool {
  292|             Tool::Patch | Tool::ContentAwareMove => {
  293|                 state.lasso.outline_operation().map_or_else(|| at.and_then(|at| tool_feedback::patch_badge(app, at, press, cx.mods)), |op| op.badge())
  294|             }
  295|             _ => None,
  296|         });
```

**What they do.** Object Selection returns early with `object_selection_cursor`, so its badge comes from the
options bar only; the badge match below no longer names it.

**Why the fork could not take it as it stands.** The fork's badge arm is
`Tool::ObjectSelection | Tool::Sam3Select` — the fork added Sam3 to the same arm. Taking upstream's early
return without narrowing the arm leaves Object Selection handled twice.

**The fork's answer.** Keep the early return and the Sam3 arm, narrow the arm to `Tool::Sam3Select`
(`dd7241826`).

**The check.** `cargo nextest run -p photocraft-ui-egui object_selection_cursor` — three tests cover the
Precise Other Cursors and bar-badge cases.
### 8. `crates/ui-egui/src/lib.rs`, `app.rs`, `engine-core/src/cmd.rs` — new modules upstream registers

**The upstream lines.**

```rust
    9| mod clipboard;
   10| mod commands;
   11| pub(crate) use commands::{refusal_status, translated_refusal};
```

```rust
   30| #[cfg(test)]
   31| mod arrange_history_names_tests;
```

**What they do.** `app.rs` re-exports `refusal_status` and `translated_refusal` from `commands`, and
`cmd.rs` declares the new `arrange_history_names_tests` module.

**Why the fork could not take them as they stand.** No conflict: these lines are additive, and the fork's own
module lists sit in the same files. The merge placed them correctly; they appear in this document because
the files differ from both parents (the fork has its own `#[cfg(test)]` blocks around them).

**The fork's answer.** Keep both sides; no edit.

**The check.** `cargo check --workspace --all-targets` exits 0.
### 9. `crates/ui-egui/src/tools/tool_reset.rs` — the Eraser keeps its pressure toggles

**The upstream lines.**

```rust
   93|         // The Eraser's Reset Tool resets the tip but keeps Pressure for Size and Pressure for
   94|         // Opacity as they were (#17700).
   95|         let brush = &app.session.tools.brush;
   96|         let pressure = (tool == Tool::Eraser).then_some((brush.pressure_size, brush.pressure_opacity));
   97|         reset_session_brush(app);
   98|         if let Some((size, opacity)) = pressure {
   99|             app.session.tools.brush.pressure_size = size;
  100|             app.session.tools.brush.pressure_opacity = opacity;
  101|             app.session.tools.brush_changed();
  102|         }
```

**What they do.** `reset_tool` reads `pressure_size` / `pressure_opacity` for the Eraser, resets, writes them
back, and notifies with `brush_changed()` (#17700).

**Why the fork could not take them as they stand.** Additive again: the fork's `reset_tool` has its own
`brush_changed` call and a different surrounding order, so the merge produced a file equal to neither parent.

**The fork's answer.** Keep upstream's block and its test module registration.

**The check.** `cargo nextest run -p photocraft-ui-egui eraser_reset_keeps_pressure` — one test.
### 10. `.github/workflows/sonarcloud.yml` — a distinct group for `main`

**The upstream lines.**

```rust
   10|   contents: read
   11| 
   12| concurrency:
   13|   group: ${{ github.ref == 'refs/heads/main' && format('sonarcloud-main-{0}', github.sha) || format('sonarcloud-{0}', github.ref) }}
   14|   # A push to main is the run that publishes coverage; superseded runs there would never finish.
```

**What they do.** `main` runs get their own concurrency group keyed by the commit, so two pushes to `main`
do not cancel each other's analysis.

**Why the fork could not take them as they stand.** The fork's workflow had its own group line and a `permissions:`
block the merge kept; the combination is equal to neither parent.

**The fork's answer.** Keep upstream's expression.

**The check.** `git diff 3cd1ffbb7^2 HEAD -- .github/workflows/sonarcloud.yml` shows the group line only.

### 6a. Corrected by v1.4.9

Section 6 records the merge as it landed: the fork's own badge computation stayed, upstream's
`quick_selection_badge` had no caller, and the merge deleted it. That answer was wrong - it kept a fork copy
beside an upstream function that does the same job.

v1.4.9 (commit `f0583dfe2`) restores upstream's `quick_selection_badge` in `cursor_policy.rs` and calls it from
`brush_cursor.rs`. Upstream's own body returns `Subtract` for ⌥ only and keeps the plain ring for ⇧; the fork's
rule (the options bar's mode, #11837, so ⇧ shows + as well) is carried inside that one function. So the place and
the call shape are upstream's, the extra rule is the fork's, and there is one implementation. Measured: clippy 0,
the twelve `test(quick_selection)` trials pass, the workspace suite 16,725 passed / 0 failed / 96 skipped.

## What is not quoted

- Upstream's own test bodies and helper functions that the fork did not touch. They are upstream's work and
  live in `storytold`'s repositories; this document quotes only the lines that forced a fork decision.
- The `Cargo.lock` differences: the lock is generated, and its content is a list of resolved versions, not
  a decision.

## Provenance

```powershell
git -C D:\USERFILES\GitHub\craft-libs show f6aeb6b15:crates/nightly/src/validate.rs
git -C D:\USERFILES\GitHub\photocraft show 006b03388:crates/ui-egui/src/canvas/cursor_policy.rs
git -C D:\USERFILES\GitHub\photocraft diff 3cd1ffbb7^2 HEAD -- .github/workflows/sonarcloud.yml
```
