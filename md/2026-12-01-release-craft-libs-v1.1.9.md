## What this release is

`craft-libs` `v1.1.9` is upstream `storytold/craft-libs` main at its 2026-12-01 state, merged into this
fork's line, plus two commits of local work on the injected-input module.

- Range: `v1.1.8..v1.1.9` — **118 commits**, 72 non-merge and 46 merge, **130 files**, +6,374 / −1,034.
- Upstream side: **116 commits** taken in one merge commit, `2bd9ac3b01`, with **no conflicts**.
- Local side: `99535706842` (a module doc states the rule it implements, and a trial holds it).
- `git rev-list --count HEAD..upstream/main` prints **0** after the merge.

## The two commits that are this fork's own

### The module doc of `runtime::egui::injected` stated the wrong rule

`v1.1.8` changed what a withdrawal drops: a step that types into the focus (a key, text, a paste, an IME event)
leaves the lane, because what it would type into is another document. `retarget`'s doc and `Step::types` were
written to say so — but the module header, which is where a reader starts, still said the opposite:

    Keys, text and input-method steps go to the focus current when they run, as a user's next key does

That sentence is the rule `v1.1.8` replaced. It now reads:

    A withdrawal also drops the steps that type into the focus (a key, text, a paste, an input-method event),
    since what they would type into is another document's.

A module doc is the first thing a maintainer reads and the last thing a change updates. Leaving it contradicted
is how the next change reintroduces the old behaviour: the code says one thing and the header says the other, and
the header is easier to believe.

### A trial for a withdrawn step that types, whatever the kind

`Step::types` covers four event kinds. `v1.1.8` had a trial for the key case only, so a change that dropped
`Text`, `Paste` or `Ime` from the predicate would have passed.

`a_withdrawal_drops_text_and_input_method_steps_before_they_run` is table-driven over three cases: a text step,
an IME commit and an IME preedit. Each is queued, withdrawn **before any pass runs**, and then eight passes run.
Each case asserts three things: no text and no input-method event reached the input, the drop counts as
withdrawn (`take_injected_withdrawn`), and the lane ends idle (`injected_idle`).

The trial holds the rule rather than describing it. Measured: with the `drops` clause in `retarget` replaced by
`step.stale(tree)` alone, the trial fails on case 0 —

    assertion `left == right` failed: case 0: no text reached the input

and with the clause restored it passes. Both runs are recorded in the round's log; the arm/disarm step is the
whole of the evidence, and the file is restored byte-identically afterwards.

A fourth kind, `Paste`, cannot be reached through the injection API at all: `inject_text` produces `Event::Text`
and `inject_ime` an `Event::Ime`, and no injected step carries `Event::Paste`. The predicate keeps `Paste` because
a step could carry one through the integration's own path; no trial can queue one, and this note says so rather
than implying coverage.

## Upstream content, by area

The 116 upstream commits group by the area they touch. The counts are the non-merge subjects that name each area.

- **`ui-contract`, 11 commits** — tool windows float on tiling window managers and reopen within bounds; bounds
  hide a control behind a modal that egui alone would show; a dialog that opens over a modal is in the access tree
  in its first frame; edit methods compile once per value type; collection items whose keys hash the same get their
  own ids; the Space rule and the pointer default, as upstream settled them.
- **`craft-mesh-ops`, 10 commits** — BVH queries keep hits at extreme scales, compare ray hits in `f64`, skip
  triangles with no area, and keep barycentrics and area checks for far triangles; `auto_unwrap` measures padding
  at the requested resolution below 16; preview orb body tangents follow U on the deformed surface.
- **`craft-raster3d`, 6 commits** — the spot axis is normalised before the cone test; screen triangles are
  reserved only when the fan emits one; an overflowing fit radius is rejected; tiny up vectors stay perpendicular.
- **Form dialogs, 5 commits** — a caller's replacement keeps its own enablement; a form without OK disables its
  Accept extra while invalid; centred notices space their parts apart.
- **`canvas`, 2 commits** — an option makes a Cmd/Ctrl wheel scroll sideways; another keeps the pointer still for
  a wheel or pinch zoom over the pasteboard.
- **`color-ui`, 2 commits** — `SwatchPair` fits a column narrower than its wells and draws no wells in a room
  narrower than their edges.
- **Print, 4 commits** — the two print panes are bounded to the dialog width, the document print preview gets a
  proportional column, and both mirror for right-to-left interfaces.
- **Tables, About, Title row, Presets, icons, `craft-latex`, `ui-widgets`, `ui-patterns`, `ui-panels`** — one or
  two commits each, each named by its subject in the range.

The fork's own `Space` work, its access-tree ordering, and its printer retention all survive the merge: the
merge's own commit list carries them, and the twelve-crate trial set below runs them.

## The merge, as performed

1. `git fetch fork --refetch` — the checkout is a partial clone (`blob:none`), so a fork-only blob would otherwise
   stop the merge with `upload-pack: not our ref`.
2. `git merge --no-edit upstream/main` — `2bd9ac3b01`, no conflicts, authored `ussoewwin`.
3. `git rev-list --count HEAD..upstream/main` — **0**.
4. The fork's own trial set, then the whole workspace.

No file needed a hand resolution. That is measured, not assumed: `git diff --name-only --diff-filter=U` printed
nothing during the merge.

## Measurements

| command | result |
|---|---|
| `cargo nextest run --workspace --no-fail-fast` | **21,789 passed / 0 failed / 67 skipped**, 1,731.167 s |
| the twelve-crate fork set (fonts, font-store, audio, print, ui-contract, ui-panels, ui-widgets, pages, zip, video, webp, psd) | **3,902 passed / 0 failed** |
| `cargo nextest run -p craft-ui-contract -p craft-automation --features craft-automation/screen-testing` | **837 passed / 0 failed** |
| public declarations, `v1.1.7` / the fix's parent / the fix / `HEAD` | **41,636** at each, **0** differences between them |

The last row is this round's answer to "the public surface did not change". It is a mechanical extraction — every
line beginning `pub ` that declares an item, over `crates/*/src/**/*.rs`, trimmed and sorted — compared across
four revisions. It is not `cargo public-api`: that tool is not installed here and installing one is not this
note's business. What it does not do is compare multi-line signatures beyond their first line; the consumer's
build covers the rest, and both are stated so a reader knows which claim rests on which evidence.

The 67 skipped are skipped by their own attributes (a GPU, a display or a corpus the workspace does not carry).
They are not run here and this note does not claim them.

## Limits

- One machine, one run. The counts above are single runs on one Windows host; a trial that passes here can fail on
  a slower one if it depends on timing.
- The 67 attribute-skipped trials are not covered by any claim above.
- The public-surface comparison is textual, as described.

## Reproduction

    git -C craft-libs log --oneline v1.1.8..HEAD | wc -l                    # 118
    git -C craft-libs diff --shortstat v1.1.8 HEAD                          # 130 files, +6,374 / -1,034
    git -C craft-libs rev-list --count HEAD..upstream/main                  # 0
    cargo nextest run --workspace --no-fail-fast                            # 21,789 passed
    cargo nextest run -p craft-ui-contract -p craft-automation \
        --features craft-automation/screen-testing                          # 837 passed


## The predicate and the judgement, as they read

The rule is one closure inside `retarget`, and one predicate on `Step`:

```rust
/// Carries out a change of `viewport`'s input target before its pass `pass_nr`, which has the focus `focused`: the
/// requests the change makes stale ([`Step::stale`]) leave the lane, and the rest stays queued. A withdrawal
/// (`withdrawn`, the application's document or layout changed) also drops the steps that type into the focus: what
/// they would type into is another document's. A stale step handed to the input whose pass has not run leaves
/// `events` (the integration's preserved copy), what was held before it is held again, and the rest of its request
/// goes with it. Once a step's pass has run, the rest of that request still runs (a click's own release, when its
/// press opened a menu). Anything dropped counts as withdrawn; a node action dropped because its node is gone also
/// names the node ([`take_gone`]).
fn retarget(
    injected: &mut Injected,
    viewport: ViewportId,
    pass_nr: u64,
    focused: Option<Id>,
    tree: Option<&AccessTree>,
    withdrawn: bool,
    events: &mut Vec<Event>,
) {
    let Some(lane) = injected.lanes.get_mut(&viewport) else { return };
    let mut gone = None;
    let mut stale: Vec<u64> = Vec::new();
    let drops = |step: &Step| step.stale(tree) || (withdrawn && step.types());
```

```rust
```

`retarget` is the only place that decides what leaves the lane. It is called once per pass, with the lane's mark
already read into `withdrawn` — the hook clears the mark before the call, so a lane judged clean is not judged
again forever. `drops` is consulted on two paths: a flight whose pass has not run, and a queued step whose request
is not the running one. A step that already ran keeps the rest of its request, which is why a click whose press
opened a menu still gets its release.

`types` is written as four patterns rather than a slice of discriminants so the file says which kinds are in
scope. `Paste` is in the list although nothing can inject one; the note above says why.

## The trial, whole

```rust
/// A withdrawal drops a step that types whatever the kind: text, an input method's commit, its preedit. Each is
/// queued, withdrawn before any pass runs, and must never reach the input; each counts as withdrawn, and the lane
/// ends idle.
#[trial]
fn a_withdrawal_drops_text_and_input_method_steps_before_they_run() {
    for kind in 0..3 {
        let windows = Windows::new();
        let host = WindowHost::of(&windows.ctx);
        let text = Cell::new(String::new());
        let ime = Cell::new(0usize);
        let frame = || {
            windows.frame(vec![], vec![], |ui| {
                ui.ctx().input(|input| {
                    for event in &input.events {
                        match event {
                            egui::Event::Text(t) => text.set(format!("{}{t}", text.take())),
                            egui::Event::Ime(_) => ime.set(ime.get() + 1),
                            _ => {}
                        }
                    }
                });
            });
        };
        frame();
        match kind {
            0 => host.inject_text(ViewportId::ROOT, "abc"),
            1 => host.inject_ime(ViewportId::ROOT, egui::ImeEvent::Commit("abc".to_owned())),
            _ => host.inject_ime(ViewportId::ROOT, egui::ImeEvent::Preedit { text: "ab".to_owned(), active_range_chars: None }),
        }
        host.withdraw_injected(ViewportId::ROOT);
        for _ in 0..8 {
            frame();
        }
        assert_eq!(text.take(), "", "case {kind}: no text reached the input");
        assert_eq!(ime.get(), 0, "case {kind}: no input method event reached the input");
        assert!(host.take_injected_withdrawn(), "case {kind}: the dropped step counts as withdrawn");
        assert!(host.injected_idle(), "case {kind}: the lane is idle");
    }
}

#[trial]
fn non_finite_injected_points_queue_nothing_and_a_release_there_lets_go() {
    use craft_ui::runtime::windows::InjectedPointer;

    let windows = Windows::new();
    let host = WindowHost::of(&windows.ctx);
    let presses = Cell::new(0);
    let down = Cell::new(false);
    let frames = |count| {
        for _ in 0..count {
            windows.frame(vec![], vec![], |ui| {
                ui.ctx().input(|input| {
                    presses.set(presses.get() + u32::from(input.pointer.primary_pressed()));
                    down.set(input.pointer.primary_down());
                });
            });
        }
    };
    frames(1);
    let nan = Pos2::new(f32::NAN, 10.0);
    host.inject_click(ViewportId::ROOT, nan, PointerButton::Primary, 1, Mods::NONE, false);
    host.inject_move(ViewportId::ROOT, Pos2::new(f32::INFINITY, 0.0), Mods::NONE, 0.0);
    host.inject_wheel(ViewportId::ROOT, Pos2::new(20.0, 20.0), Vec2::new(0.0, f32::NAN), egui::MouseWheelUnit::Point, Mods::NONE);
    host.inject_pointer(ViewportId::ROOT, InjectedPointer::down(PointerButton::Primary, nan, Mods::NONE, None));
    frames(6);
    assert_eq!(presses.get(), 0, "no non-finite press reaches egui");
    assert!(!down.get(), "nothing is held");

    host.inject_click(ViewportId::ROOT, Pos2::new(40.0, 40.0), PointerButton::Primary, 1, Mods::NONE, true);
    frames(4);
    assert!(down.get(), "the finite press is held");
    host.inject_pointer(ViewportId::ROOT, InjectedPointer::up(nan, Mods::NONE));
    frames(4);
    assert!(!down.get(), "a release at a non-finite point lets the button go");
    assert_eq!(presses.get(), 1);
}```

Three cases in one trial rather than three trials: the loop keeps the four assertions adjacent to the queueing
that provokes them, and a future kind added to `types` is one more arm rather than a file.

## The 130 files, by directory

| directory | files |
|---|---|
| `crates/ui-contract` | 65 |
| `crates/ui-patterns` | 12 |
| `crates/raster3d` | 10 |
| `crates/ui-canvas` | 7 |
| `crates/latex` | 5 |
| `crates/ui-widgets` | 5 |
| `crates/mesh-ops` | 5 |
| `crates/ui-panels` | 5 |
| `crates/imaging` | 3 |
| `crates/print` | 2 |
| `crates/color-ui` | 2 |
| `crates/pages` | 2 |
| `crates/window` | 1 |
| `Cargo.lock` | 1 |

Two thirds of the change is the contract crate, which is what a framework release looks like: the widgets above it
inherit the behaviour and carry only the files whose own drawing changed.

## Each subject, and what it changes

Thirty of the 72 non-merge commits name one behaviour each. They are listed here because a reader deciding whether
to take this release reads subjects, not diffs, and a subject line alone does not say what moved.

**The contract compiles once per value type.** Five commits remove per-component and per-container monomorphisation
from `text::run`, the body step, the edit methods, the gesture gate and the scrub/apply/settle steps. Each one keeps
the public signature and moves the body into a non-generic function over `CxCore`. The measurable consequence is
build time and code size, not behaviour; the trials that exercise those paths are the same ones as before.

**Hosted dialogs keep their ids.** Three commits make a hosted dialog's auto ids independent of the dialogs shown
before it, and keep its ids when the dialog under it closes. The failure they remove is a dialog that changes its
identity when a sibling closes, which a caller sees as a lost focus or a scroll jump.

**Bounds and the access tree.** `bounds of a transformed body follows the layer it sits on` and `bounds hides a
control behind a modal egui alone shows` both touch `runtime/egui/access.rs`: the first only through a doc line,
the second by hiding a control each pass (`hide_behind_modal` in `frame.rs`). A dialog that opens over a modal is
in the access tree in its first frame — one more pass of ordering, not a new structure.

**The pointer's Space, and the canvas's.** `Space is the pointer default, as upstream made it` and `a stop that
names Space keeps the hold, the default answers on the press` settle what a pointer control does on Space and what
a stop that asks for the hold does. The canvas keeps Space where it needs it. These are the commits the fork's own
behaviour rides on, and they survive the merge intact.

**The mesh and rasteriser ceilings.** Eight commits raise or correct limits: BVH hits past the `f32` range, slab
rounding at extreme scales, non-finite input rejected with lengths and indices checked, `Mesh::validate` rejecting
non-finite normals/UVs/tangents/colors, perspective extents divided by w, orthographic depth overflow rejected,
and cameras fitted to bounds and scenes. Each is a case that used to answer wrongly at an edge; none changes the
common path.

**The PDF and print surfaces.** Six commits keep gapless raster pages joined at fractional display scales, let the
discrete page scrollbar navigate the full document and pan within spreads, bound the print panes to the dialog
width, and mirror both print panes for right-to-left interfaces.

**The rest** — the Vibrance and Levels icons, the New Document dialog's layout, the Form dialogs' Accept extras, the
`SwatchPair` widths, and the formatting commits — are named by their subjects in the range and touch one file each.

## What this release does not change

- The public API: no `pub` declaration differs from `v1.1.7` (41,636 lines compared, 0 differences).
- The fork's Space work, its access-tree ordering and its printer retention: present in the merged tree, and
  exercised by the twelve-crate set above.
- The injected-input pipeline's structure: the merge added no field, no queue and no pass. One closure and one
  predicate, both described above.
