# Upstream inventory and verification, 2026-11-30 merge

## What this document is

The two upstream ranges this merge carries, every **change** commit in them, the numbers the verification
produced, and what the verification does not prove.

Upstream's own code is **not** reproduced here. 196 commits would be a copy of `storytold`'s
repositories; the commits are listed, and upstream's lines are quoted only where they meet the fork
(`2026-11-30-merge-code-04-upstream-code.md`).

## The two ranges

| repository | range | commits | change commits (listed below) | upstream's own diff |
|---|---|---|---|---|
| craft-libs | `582a88f06..f6aeb6b15` | 61 | 45 | 82 files, 3903 insertions(+), 380 deletions(-) |
| photocraft | `71bc74229..006b03388` | 135 | 76 | 91 files, 3246 insertions(+), 1131 deletions(-) |

"Change commits" is `git log --oneline --no-merges`: the list below holds the change commits **only**; the
remaining 16 + 59 commits are merges and are not listed.

## craft-libs: the 45 change commits

```
1b4dcb4af image-codecs: make JPEG 2000 decode an opt-in jp2 feature
4dcf4fc13 image-codecs: fix the jp2 review findings
2176367fd docs(image-codecs): JPEG 2000 keeps its ICC profile
3e3a40993 refactor(image-codecs): move format sniffers into format.rs
102f7c620 feat(image-codecs): let builds leave out codecs they never use
b2f0fb9ff fix(image-codecs): refuse left-out formats in source-data checks
0749deb68 stencilcraft-document: optional line width, isometric grid, text wrap width and underline, and an image's original pixels
63e3d0201 stencilcraft-document: check the widths of a Combine's or Flatten's kept members too
b21362576 stencilcraft-document: pattern fills (FillPattern on ShapeProduction)
6decfedf0 stencilcraft-document: gradient fills (FillGradient)
dce944f3d stencilcraft-document: rustfmt
62cb3207e ui-contract: a dialog in its own window moves by its title row where the platform answers the hit test (photocraft#17952)
c13f5fcdc ui-panels: alerts and prompts move by their title row (photocraft#17952)
5338833d1 ui-shell: format the dialog window move test
cd1ab777b ui-contract: a cover from another component's parts is clipped to where each part shows
6ae6d03cf ui-contract: a cover from another component's parts spans each part's grown hit area
1cfe12fa7 Keep SVG raster validation from enabling unused codecs
152a6c4f6 Forward optional codec features through the craft facade
71be5ae9f Zoom tool: a zoom rectangle shows its size beside the pointer
463af6d25 Check Spelling: Enter is Done, also from Change To
878bb81fd Name the test's start-view type for clippy
b50522dc4 Respect missing decoders during source inspection and guard PNM tests
a7e8339a7 fix(ui-contract): retain copied memory on the destination lifetime (#4282)
f8f6ec9a2 craft-nightly: the parent-traversal test keeps its `..` on Windows (#4309)
f62849990 fix(nightly): require platform storage boundary resolution (#4297)
efc8d34f0 Inspect: a hit area's original bounds before minimum-size expansion (#3793)
b3575af02 Compress browser locale provider data losslessly
91c074966 Reuse the browser metadata Brotli decoder version
dd491ec0b Cache shared collation provider initialization
c025ea203 svg: an Image element in the scene writer, its href escaped like every attribute (#3594)
d8ffee4e7 file-import: placed images in PDF output (OutputScene/PdfPage images) (#3655)
4947296a9 silhouette-studio: read each object's fill colour (#3668)
918053fea file-import: render_pdf_page, a PDF page as a picture (#3676)
f0220f9f4 dxf: expand block inserts (scale, rotation, arrays, nesting) when importing paths (#3853)
9c022d3cd design-lint: clear the layer/import and props/hand-setter findings on main
379a2b30e Make TIFF pixel codecs optional while retaining metadata readers
d3dbcca7c Keep the generated TIFF selector in facade order
31f92f097 Exercise enabled large-image codecs in minimal builds
a9151cb51 Preserve bounded TIFF metadata probing without pixel support
eec1a82b5 Exercise metadata-only TIFF bounds in every feature configuration
505f457c6 file-import: supply the empty image list in the PDF render test (#4346)
1778ff15c file-import: filled paths in SVG and PDF output (OutputPath::fill_rgb) (#3659)
c4d0e6278 silhouette-studio: .studio3 and .studio (V2) writers; read line colours as RGB (#3745)
f8ee72279 silhouette-studio: read which group each object belongs to (#3671)
f9371995b silhouette-studio: read text objects (characters, font, size, origin) (#3673)
```

## photocraft: the {pc_chg} change commits

```
a864f9f71 test(ui): reproduce Perspective Crop session key ownership (#11807)
d708d2113 test(ui): feed released modifiers in one input batch (#11807)
20d753f4e test(ui): use pinned RawInput modifier events (#11807)
3a03426a7 fix(ui): preserve pending Perspective Crop keyboard ownership (#11807)
0227c4f6c fix(ui): a Perspective Crop drag from the pasteboard starts at the canvas edge (#11803)
dfcc11c99 PR #11859: show the snapped Perspective Crop start while dragging
fdf6cd32a test(ui): preserve a real redo branch before Perspective Crop (#11807)
14e4067fc Add Stroke Emboss to the Bevel & Emboss style menu
4e373adf8 New Document: Background Contents comes before an Advanced Options section holding Color Profile (#14035)
2a9b9d62b New Document: the colour profile check runs while Advanced Options is collapsed (#14035)
e0c39121e New Document tests: the built-in profiles come from craft_cms since #14220
10459db31 Grey Global Light in a document whose only layer is the Background (#14681)
6704595fa Global Light review fixes (#14681)
107c6b9a6 Simplify the Global Light check (#14681)
8893d1274 Layers: Layer from Background makes a hidden Background visible (#14822)
c33f75f6f Layer from Background: an action's step keeps a hidden Background hidden
2e2035393 Adapt to main: the snap tests pass the modifiers Perspective Crop's pointer takes now
51682d91b Warp Cylinder: the bottom handle sets the lower depth only, corners keep the depth in pixels, wrap 0.9, square handles (#12513)
3c7469ce0 Cylinder corner: say that pixel depth holds up to the half axis, with a test
dd94f26ab Pencil: the Smoothing Options gear after the Smoothing field (#11963)
29f6e2a6d Pencil: the brush Angle field after the Smoothing gear (#11964)
c7a84f5c1 Pencil: Opacity, Smoothing and Angle typed out of range show the Closest value inserted alert (#11965)
eaf500149 Pencil Smoothing keeps a typed decimal; the gear-placement test finds the field (CodeRabbit on options_bar.rs:311 and pencil_smoothing_options_tests.rs:47)
a5a9c90bf Edit › Presets: only Preset Manager… and Migrate Presets; Export/Import stays for automation (#14625)
e971a0e41 Perspective Crop: route the quick-pick gesture before the crop handler (#13054)
544629f07 Object Selection: no + / − badge for Shift, Alt or Shift+Alt; crosshair with a dotted rectangle (#12865)
d7ccc1962 Object Selection cursor: Caps Lock keeps the plain crosshair, dots with visible gaps (CodeRabbit on cursors.rs:232 and :249)
15c4dd85f docs/scorecard.md regenerated with cargo xtask scorecard (CI on #14922)
963cb71d1 Keyboard Shortcuts: a pressed key is a pending edit with Accept, Enter commits, Escape reverts (#14310)
17e4aa3ca Keyboard Shortcuts: an Undo button for the last committed key change, then Redo (#14314)
1b451dc83 Keyboard Shortcuts pending edit: consume the key by its key, no half-moved conflicts, actions drop the pending key (CodeRabbit on shortcuts.rs:353, :640 and :706)
af6a50b28 Keyboard Shortcuts Undo: a conflict accepted after Enter is one change, switching main/further key ends it, OK settles a pending key (CodeRabbit on shortcuts.rs:721, :784 and :799)
93cea8f19 Keyboard Shortcuts pending edit: a refused key leaves no conflict; discarding a pending key drops its conflict (CodeRabbit on shortcuts.rs:441, :566)
6916990bf Keyboard Shortcuts: the pending key wins on OK; a refused key records no undo change (CodeRabbit on dialogs.rs:359 and shortcuts.rs:564)
e66b93dc9 Keyboard Shortcuts: a pending key equal to the saved override still takes the key on OK (CodeRabbit on dialogs.rs:374 and shortcuts.rs:388)
bec50777a Keyboard Shortcuts pending edit: the Czech conflict test reads the new "if accepted" message
9808fc40f Keyboard Shortcuts pending edit: the Czech conflict test accepts the pending key before reading the override
1e681f270 cargo fmt after rebasing #14838 onto main (module order)
1a4ab120d Keyboard Shortcuts: OK with a pending further key the command cannot take says so in the status bar (CodeRabbit review on #14838)
23db6e5e0 Keyboard Shortcuts: the OK-at-capacity test fills the command with plain letter keys, valid on every platform (CI on #14838)
1d84bcb9a Keyboard Shortcuts: the OK-at-capacity test says why the dialog stayed open when it does (CI on #14838)
da93abf8d Keyboard Shortcuts: the OK-at-capacity test uses a tall window so OK stays in view with eight further keys (CI on #14838)
cae8e5ba2 Keyboard Shortcuts: the OK-at-capacity test calls the dialog's confirm, so it no longer depends on where OK sits in the window (CI on #14838)
da14628a0 Global Light: show the Background-only reason in the interface language (#14807)
87570f64d Global Light: show only the translated reason in the run status (#14807)
21da2fda7 Global Light: drop the engine's "not available" wrapper before the reason in every status (#14807)
81b823e59 Test that a Stroke Emboss bevel is a Style menu choice (#13413)
a48d4fc2d Pin craft-libs at storytold/craft-libs#4160's merge commit f1b53230
41c40917c Layer Style test and Preferences label for the craft-libs pin (#13476)
3e3394fde Leave the craft-libs pin to #17914
4b0a6cbd0 Paper list test scrolls up as well as down to reach a row
5ed12cbb2 Name Layer Arrange history steps after their commands
682b11136 Brush on a Grayscale document's mask paints the foreground's grey from the document's grey profile (#17644)
ede14208a Shift+[ / ] leave a sampled brush tip unchanged (#17635)
fc61bdeae fix(ui): name the targeted channel in the document tab title (#17711)
0cfb216b8 fix(ui): keep the Background's tab title on the mode name (#17711)
2b84752bd History Brush: Indexed and Bitmap documents refuse a source of another colour mode (#17841)
2386258ae Character panel: anti-aliasing select at the bottom (#17958)
5094030f8 Merge Layers keeps the top layer's identity so the History Brush matches it (#17802)
223951088 Name Quick Mask indication changes in History
24738d4dd Perspective Crop: snap the drag start through the framework (#11803)
8c8065be6 Eraser: Shift+drag locks to horizontal or vertical only (#17668)
b4657ddf8 Brush Settings: Brush Pose Pressure takes 1 to 100 % (#17629)
92c80bd05 Eraser: Reset Tool keeps the pressure toggles (#17700)
61da85d1f Keyboard Shortcuts: one Undo button that steps the last key change and turns into Redo (#14314)
f7c9cfd47 Paint Bucket: Shift plus a number key sets its Opacity (#17743)
2f497ebf1 New Layer: the Opacity field's arrow opens a 0-100 % slider (#17373)
ad717ad97 Use fixed coordinate precision in the Info panel
74eb03f09 Brush: alert when an adjustment layer's content is targeted instead of painting its mask (#17640)
e7e745462 Cylinder warp test: the wrap drag steps from the start's wrap, not a fixed 0.85
2ed3a2159 ci(sonarcloud): give each main commit its own concurrency group (#17997)
8bee9779b Paint Bucket: fill on release, at the press point (#17744)
caba8fe3b Options bar: the paint bar's Opacity and Flow comment says their 1-100 range (CodeRabbit on paint.rs:320)
461acded4 Object Selection cursor: say that the options bar's badge wins over precise cursors, and test it (CodeRabbit on cursor_policy.rs:80)
77eccdff0 Enable automated scheduled nightly builds and Stage 2 signer dispatch (#17423)
006b03388 feat(nightly): wire craft-nightly for self-isolated direct nightly launches (#17942)
```

## The verification, as measured

| step | command | result |
|---|---|---|
| craft-libs check | `cargo check --workspace --all-targets --keep-going` | exit 0, 483 s |
| craft-libs fmt | `cargo fmt --all -- --check` | clean |
| craft-libs clippy | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| craft-libs design lint | `cargo nextest run -p craft-design-lint` | 28 run, 28 passed |
| craft-libs suite | `cargo nextest run --workspace --no-fail-fast --test-threads 4` | 21,162 run, 21,162 passed, 0 failed, 61 skipped, 1,085 s |
| photocraft check | `cargo check --workspace --all-targets --keep-going` | exit 0, 403 s (first run, before the repairs) and 0 errors after them |
| photocraft gates | `cargo xtask ci lint` | all 9 steps passed (fmt, egui-fork, clippy, layers, panel-commands, test-binaries, scorecard, wasm, i18n) |
| photocraft parity | `cargo xtask parity` | exit 0 |
| photocraft panic hunt | `cargo test -p photocraft-engine --test panic_hunt -- --ignored` | exit 0, 1 passed |
| photocraft suite | `cargo nextest run --workspace --no-fail-fast --test-threads 4` | 16,725 run, 16,725 passed, 0 failed, 96 skipped, 1,548 s (one GPU trial passed on its second attempt, `canvas::gpu_canvas::edge_gpu_tests::the_picture_covers_exactly_the_documents_rect_on`) |

### The linker failure the run hit, and what it was

The first `cargo xtask parity` after the merge failed in `enum-map-derive`:

```
error: linking with `link.exe` failed: exit code: 1181
LINK : fatal error LNK1181: cannot open 'dbghelp.lib'
```

`C:\Program Files (x86)\Windows Kits\10\Lib\10.0.28000.0\um\x64` has no `dbghelp.lib`; `10.0.26100.0`
has it. The fix was environment only: `LIB` and `INCLUDE` pointed at `10.0.26100.0` plus MSVC
`14.52.37025`. No file in either repository changed for it.

```powershell
$sdk='C:\Program Files (x86)\Windows Kits\10'
$msvc='C:\Program Files\Microsoft Visual Studio\18\Community\VC\Tools\MSVC\14.52.37025'
$env:LIB = "$msvc\lib\x64;$sdk\Lib\10.0.26100.0\um\x64;$sdk\Lib\10.0.26100.0\ucrt\x64"
$env:INCLUDE = "$msvc\include;$sdk\Include\10.0.26100.0\um;$sdk\Include\10.0.26100.0\ucrt;$sdk\Include\10.0.26100.0\shared"
```

## The merge audit: nothing upstream added was dropped

A merge can silently lose an upstream addition when the fork's file and upstream's file touch nearby text.
The audit that catches it: for every file upstream changed in the range, every line upstream **added**
must appear in the merged tree, unless upstream only moved it (a line that also appears in the removed set).

Measured after the repairs:

| repository | files upstream changed | files where a new upstream line is absent |
|---|---|---|
| craft-libs | 81 | 1 (`Cargo.toml`, the 43 pin lines: the fork pins its own revision by design) |
| photocraft | 91 | 0 |

The same audit run before the repairs found the entries that became the repair commit:
`crates/ui-egui/src/canvas/paint_tool.rs` was missing `state.bucket = None;` from `cancel`, and
`crates/ui-egui/src/canvas/cursor_policy.rs` was missing upstream's `CursorBadge` import while carrying
upstream's new function.

```powershell
# the audit, per file
git -C <repo> diff -U0 <range-start> upstream/main -- <path>
# then compare every '+' line with the merged file, minus the lines that also appear as '-'
```

### The v1.4.9 follow-up

| step | command | result |
|---|---|---|
| clippy | `cargo clippy -p photocraft-ui-egui --all-targets -- -D warnings` | exit 0 |
| the badge's trials | `cargo nextest run -p photocraft-ui-egui -E 'test(quick_selection)' --test-threads 4` | 12 run, 12 passed, 5,242 skipped |
| workspace suite | `cargo nextest run --workspace --no-fail-fast --test-threads 4` | 16,725 passed, 0 failed, 96 skipped, 2,223 s |
| gates | `cargo xtask ci lint` | all 9 steps passed |
| the upstream-line audit, after the change | 91 files upstream changed | 1 file (`Cargo.toml`, the 43 pins); the fork's own changes lost: 0 of 212 |

The registered release bodies: `release-notes-v1.1.6.md` (14,427 B) in `craft-libs\target\`,
`release-notes-v1.4.8.md` (20,669 B) and `release-notes-v1.4.9.md` (4,724 B) in `photocraft\target\`.

### The v1.4.9 body repaired (the next round, as the rule requires)

The v1.4.9 body went out with one blank line missing: the empty line before `## The code the release
carries` was lost when the notes file was rebuilt line by line, so the heading met the bullet above it.
The readback compared the body with that file and agreed - both carried the same defect - so the readback
could not catch it; only looking at the page did.

The repair is a later round's work, as the published-body rule requires: `gh release edit v1.4.9
--notes-file <notes>` with the blank line restored. Measured after it: body 4,630 characters, equal to the
notes file, `draft=false`, `prerelease=false`, the tag still `b371abfb7` naming `2af088752`.

The skill records the lesson under `Known failure signatures`: a body edited line by line loses the blank
lines between blocks, so the notes file is fixed with whole-file replacements before it is published.

## What this does not prove

- The suites prove the tree compiles and its tests pass on this machine (Windows, MSVC 14.52, Rust as
  pinned by the toolchain file). They do not prove the Linux or macOS paths, and this range touches
  `#[cfg(unix)]` code in `craft-nightly`.
- The tests that exist are the tests that exist: a behaviour with no test is not covered, and a green suite
  says nothing about it.
- The count of files differing from both parents is a text measure (`<merge>^1`, `<merge>^2`, `<merge>`).
  A file whose merge result equals the fork's copy by coincidence is not counted, and a file the fork never
  touched cannot appear.
- No GPU, printing or scanner device was exercised: the GPU and print tests skip without hardware, and the
  suite counts them as skipped (61 in craft-libs, see the table).
- The release notes are generated from the same commits but are not verified against the code line by line.

## Provenance

```powershell
git -C D:\USERFILES\GitHub\craft-libs rev-list --count 582a88f06..f6aeb6b15
git -C D:\USERFILES\GitHub\craft-libs rev-list --count --no-merges 582a88f06..f6aeb6b15
git -C D:\USERFILES\GitHub\photocraft rev-list --count 71bc74229..006b03388
git -C D:\USERFILES\GitHub\photocraft rev-list --count --no-merges 71bc74229..006b03388
```
