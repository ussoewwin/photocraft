# Upstream inventory and verification (2026-12-09 round)

Every change commit of both ranges, the measured suite numbers, and what is not proven.

## Ranges

| repository | range | commits | of which non-merge, listed below |
|---|---|---|---|
| craft-libs | `cf4fca5ab9..933fb49765` | 334 | 199 |
| photocraft | `52b01cffbb..8f357d710d` | 1244 | 684 |

Upstream's own code is not reproduced whole: that would be a copy of `storytold`'s
repositories. The lists below are the change commits; merges are excluded, so this is
"of which N are listed here", never "every commit".

## craft-libs change commits

```text
12650c16d6 font-manager: a host sets the Fonts panel's Source and Show filters and reads each source's counts (#7111)
f5226a3ecb ui-contract: OpenType features on DocRun (#7064)
5bfb95d3ae cfb: tests check how many names a write compares, not the time it takes
21804e1e7e LabelColumn: a label above its control stacks in a row's unbounded counting room (#7056)
45829ffe15 audio: tests check the work the WAV readers do, not the time they take
a3034e1730 tablet: the Wayland pointer mapper sends only state changes, keeps each tool's placing move, and starts each visit fresh
f5cb8bb246 draw: TransformFields can show lengths with the host's decimals
263c800aaa proof: offer the plain spelling first for a Gujarati nukta word
1d012ea19a overlay: the dialog Escape rules of a field look through a focusless popup too
20a2dff8c6 timeline: leading blank rows give the room a row spacing makes them; take numbers fit narrow columns
3019d5f7e4 overlay: a focusless popup shown without an opener passes Escape to the layer that showed it
9bb6163334 docx: save-cost tests count lookups, not the time they take
b48d63ba81 Part 10: with Sort = Name, grid cards under `recent_type_badges` now sor
a06886d691 text: the same-frame key-end trial checks the session's end
5903685edb ui-contract: a settled view's replay registers its wheel takers in the layers its run drew them in
82c324a573 timeline: take numbers paint after their thumbnail leaves; a pinned thumbnail drags from where it stands
34fc6f75d1 text: a key that ends a field session outranks a chord's commit in the same frame
40e88278ff I made part 24 only. In `crates/tablet/src/lib.rs`, the crate-doc link t
99e1038dd7 All nine parts are made. `cargo fmt --check` passes, clippy with `-D war
648357a54e Part 1: Rule::offset rounds to max(9, decimals_for_step(step*scale)) cap
b3b2dbe70c I made parts 14–19 only. Part 21 is not made, because the push check ref
cfd6226b9e ui: faced sliders and the curve graph keep left to right under right-to-left
41d1007516 craft-flow, craft-html: count trimming work instead of timing it
76700b29b4 timeline: ScriptView row spacing, candle width and distance, pinned setups
f0a427653a craft-dwg: the AC1032 variable dictionary test checks the variables and their values
aabeb32d6d CHANGELOG: declare the API changes of #5715 and their migration
b0b962d8b3 craft-imaging: restore the associated CurveRules::can_delete and delete
fab5e74aca craft-automation: restore At::resolve beside resolve_with_nodes
a6c63c190e craft-timeline: restore zoom_about and four-argument snap_time beside the new forms
9f5384ac64 Part 5: `TabletMonitor::install` in craft-appkit now documents that noth
bf148459cf Format the blank-outline test as rustfmt does
3dae9edef5 theme: format the merged import list
5591e96c05 Brush cursor: an outline with no ring of two points shows the dot
fb7438c567 Fix outside-click dismissal for document and nested menus (#5425)
456b4ea29d color-ui: the well-order test checks the reported clicks
aaadb268ec proof: leave out the trimmed typed word from Gujarati nukta suggestions
3700a66d7e Brush cursor: an outline with no rings keeps the dot; the soft-tip test checks the ring as drawn
36204c03e1 craft-html: the reference-run test counts bytes read instead of timing
4ca3341739 Brush cursor: a tip readable on screen keeps its outline though its Normal ring is small
44e844be0d craft-dwg: table-style xdata limits, split long strings and skip R2000 checks
cd7fc8a155 color-ui: a FillStroke Color panel draws the edited well in front
201529b78e docx: the attribute-cap test checks the cap, not the time it takes
8ca61fe17c Select: a held wheel's new gesture start still commits a run left open
2c7453b065 craft-update: verify catalog signatures with ed25519-dalek 3 (RUSTSEC-2026-0620)
0b84ccbc91 Select: the docs say the wheel holds while the list is open, and the test sets its own free wheel scope
b90a77c64e asr: trim breath edges from pause-bordering words (#6737)
a839bb3e27 ui-shell: StartScreen can list recent files in Name, Type, Recent and Size columns and badge a card's extension (photocraft#19553)
e944dff842 ui-contract: text pointers are black in the monochrome look, and the I-beam marks the baseline
8c186e3550 draw: StrokeCells keeps the width's decimals only where the caller asks
81572cb30f ui-widgets: an arrow step can keep the value's decimals; the shape bar's length cells use it
2a467470e3 ui: a caption after a lead takes the column only where the column holds both
b1084b3eb6 Crop: the CropBar doc gives the ratio fields' new 1 to 300,000 range
55b0379ed2 Part 1: I added to the docs that a descending sort reverses the whole it
ac8c0d6765 ui: a column caption reads the group's column as the label step does
2bd0b6f4bd All three parts are made in crates/ui-panels/src/rails/flyout.rs. Format
cd685a2ae9 ui: the inline-column colon test's env closure returns unit
6db69e7850 I fixed the Windows Ink listener's lifetime in craft-win32's pointer_hoo
c51d2809d2 font-catalog: validate the file version after indexing
0207565933 List rows: the name rect covers only the name's line; member rows record the label press
b5e7898abf ui: a column caption measures the colon it is placed with; a hidden one skips the column
9322a2f6cf font-catalog: keep held bytes tied to the indexed file version
aa909eea06 ui: name the label step helper apart from the access tree's labelled_by
2a4906c125 ui: linked fields' gutter layout puts the link before the captions
8063b9112b font-catalog: a load stats a face's file once and uses held bytes only for the indexed version
b8b572b84a The design-lint test `mapped_crates_have_no_findings` failed with `props
cd880d01d9 ui-contract: a window with no reported position opens at its saved size once
3e01f1e075 ui: a caption joins the label column only where its cell has room
e5b9d0be9d Collections: document that an item with no name rect renames across the whole column
68e07ab019 Collections: text-only rename on a rename column is opt-in (rename_on_name_only), on for the Layers panel
30828cb797 List rows: a double click on a rename column renames only on the name (photocraft#21727)
f55c4dc11b ui: linked fields' captions join the group's label column (photocraft#20808)
83644c057a draw: the brush Size field refuses a length in another unit
dcc2591fe0 Brush Size field: report a refused entry only on Enter
6d19b4a384 Brush Size field: refuse a too-long number start instead of cutting it
af881fdc6b Brush Size field: bound the leading-number fallback; English test locale
4c2c8cc116 Brush Size field: read a typed number's start with the pixel reader
3f749ee531 Brushes panel Size row: track curve, range and invalid-entry reports
9f9c737a92 ui-contract: a window with no scale of its own is recorded on the monitor under it at any zoom
d74d6bd993 proof: preserve Gujarati suggestions after filtering the typed word
721402eb09 font-catalog: loading a face whose file is now a FIFO does not wait
e62cbd08de font-catalog: open font files without waiting on a FIFO, and keep each add_file call in place
df35c6fb40 ui-contract: a job that ends without a result also lets go of the context
8bf7eeeb49 font-catalog: keep each add_file call and the face limit when an added file is read again
0b786468b6 font-catalog: fonts linked from a named folder stay listed
b17961292b font-catalog: font lists leave out system fonts the platform does not list as available
6c98e4d4d8 color-ui: Color panel recent colors wrap in small cells instead of widening the panel
020a53226e font-catalog: read an added file again within the limits it was added with
fd1b635392 color-ui: GradientEditor without fields opens its color popover only with color_popover
86bb74f07a ui-contract: a pending job that ends after its slot was read still gets its pass
a0e3527047 LUT picker: test that a click on Load 3D LUT… asks for the file
998c77b5b7 LUT picker: a click on Load 3D LUT… asks for the file
1da3218311 font-catalog: track files added with add_file, and app folders by path
88479ab0fd Docking: Close Tab Group in a collapsed icon's menu counts the group's hidden panels
2e553ed992 docs: a fitted thumbnail's frame hugs the picture, not its square fit box
5481885af8 Geometry: the visible-faces test checks that a parallel box at (30, 105, 0) draws three faces
2155f08c20 layers: Opacity and Fill show whole percents, and a double-click selects the whole value
5f65af1de1 proof: keep forbidden Gujarati nukta spellings wrong in every form
8b022d7ebb menu: the Keyboard Shortcuts page shares its height, so the Delete Set question sits above the footer
6768c139a2 Rerun CI
9a6df43ebd The reader no longer sends `DndAsk` or `AllResize` to a cursor-shape dev
49d1914b7c browse: let the sorted entries' key type be inferred (clippy type_complexity)
1119ea2658 browse: BinModel::sort_value, so a column whose text is no number sorts by its value
8788f1ecce Typing: a draft kept as typed on Tab is still selected
e24a575a2e theme: app-section checks measure a translucent fill over the panel, as the contrast pass does
a73aa981e8 theme: PhotoCraft's themes pin overlay.cursor white, so tool pointers are white again
04000a2242 win32: load shcore from the system directory; the monitor test skips without shcore
ad625cb692 Fix review findings: fitted thumbnail scale, drag ghost size, number steps under a draft
71dff0f469 win32: GetDeviceCaps takes the capability index as i32
c1cf38edcf Zoom field: a Tab or a held press keeps an entry outside the range as typed
1396a207db I fixed the two Wayland mapper bugs in `crates/tablet/src/wayland/pointe
5ff1920385 win32: Windows 7 falls back to the system DPI of the window's device context
b3b1977f0a window: the taskbar clamp also takes the DPI through craft-win32
5918ae6525 win32: the Windows 8.1 DPI fallback reads the window's own monitor
0f977602f4 window: look up GetDpiForWindow at run time, so an exe loads on Windows 8.1
1c26cee204 I made the narrow fix on #6780 at head 245cd1b473c15b8dfbfa2d27df06f7432
9ca7c8d875 ui-contract: background queues and the tab strip stop keeping a dropped context alive
a1ee8de8a4 layers-panel: the wheel applies a typed draft only where the field opts in
a2866e80d2 tablet: Xwayland's virtual mouse beside a pen event no longer ends the pen
6730684d7d Fix review findings on the Layers panel batch
f9b2594490 Zoom field: an entry outside the range waits for the commit when it clamps
7fcc8d6295 tablet: read a master's copy of a pen's raw X event once; re-export the Wayland cursor types
38276798c9 tablet: an edge-based Wayland pointer reader and tablet cursor control
245cd1b473 craft: expose craft-tablet's wintab feature as tablet-wintab (facade table regenerated)
a97ad01492 font-catalog: a font file saved again in place is a change
54e4083e4d Geometry: the visible-faces test checks that a parallel box at (30, 35, 0) draws three faces
7ab5aff6a6 tablet: move PhotoCraft's macOS, Windows Ink and WinTab readers into craft-tablet
c40b6feb1b Geometry: a 3D box turned past 90 degrees draws only its visible faces
1c3ea3aade Docking: a collapsed icon's menu follows the host's Close row and the group's close rule
85f1d47b9d ui-widgets: the unlinked chain glyph reads its showing from a Stateful look
533d0981c2 theme: token dumps of main's new themes carry the thumbnail fit sizes
de3417bfb2 ui-widgets: a number field keeps Left and Right from a fallback collection
b1e1450017 Dock: a zero claim lifts no sibling maximum; a revealed dock with no room is skipped
384aa90822 Docking: a right click on a collapsed panel icon opens the panel's menu (vectorcraft#11165)
6b0abfbe6e ui-widgets: Left and Right move a number field's caret and leave its value
99e22e3c41 proof: accept Gujarati words written with the nukta
2d06129d1e Use a font query that narrows the keyboard preview to one result
45a2a3b8bd Restore the font family when Escape ends keyboard preview
b204f7517a ui-contract: a clicked caret only for focus a press brings; Tab with a held button selects as by key
7feb7c5620 ui-contract: a disabled component without a reason takes a press and keeps the focus where it was
169a2ffd8d Reveal: queue the popups of an edge a request hid also on a frozen pass
5f91faf889 Reveal: judge popup ownership by the edges the last pass showed
5eac24bade Layers panel: tell a right-click on a group's disclosure arrow from one on the row
b1d698b913 Narrow-claim test: keep the layouts and rules alive for the frames
69c39e14e9 Revealed dock: resting minimum for narrow claims; close popups on every hide
3b19ae3d89 Carry release modifiers in Layers footer drops
4a8770c672 Revealed dock drop test: name the release point type
731457d7ed Revealed dock: resolve drops against its own spots only
00d3b2f797 Layers rows: background_percent_hover_only and ListRow::thumb_fit as props, frame placeholder by grey value; caret helpers out of the text adapter's run (design-lint, clippy)
5a28e27f0d Layers: Opacity and Fill fields cycle with Tab, keep a clicked caret; a scrubbing field's click arrival places its caret
6b661b1328 Use a valid fixed slider scale for single-size brushes
ee0cad8635 Type bar: the wheel leaves the clicked font style alone
d7fc003ad2 ui-widgets: PanelRow::Shortcut, a panel menu command row with the caller's key text (photocraft#18479)
16d8ed1fe4 craft-layers: split the frame cell and No Thumbnails glyph out of layer_row
b34d9a03ff craft-layers: No Thumbnails rows keep a kind glyph, a brush for pixel layers (photocraft#20345)
e887648178 Layers panel: an empty square box in a hidden layer's eye cell, a filled lock for Lock All (photocraft#20350, #20351)
f02b4ba2ee AppShell: without the bottom dock, the lower half of a short room floats the options bar
30954e4d54 Layers panel: eye menu Hide/Show entries, colour squares in the colour menus (photocraft#18489, #17359)
fe91ba7aab AppShell: a host can keep the bottom band from docking the options bar
178761c503 layers: a frame row's shape cell carries the frame badge; an empty content cell is plain white
1a61a8d190 craft-layers: a film-strip ThumbBadge for video layers
b6fbcc49df Layers panel: thumbnail checker 255/204 and a thin line round the targeted layer (photocraft#20346, #20347)
ddbfa2279e list rows: a fitted thumbnail sits on whole points; the clip shift is half the box, rounded down
af1bdbc222 Layers panel: fitted thumbnails, Small by default (photocraft#20343, #20344)
2130c03607 layers: the tree may retitle the row menu's label colour submenu (photocraft#17355)
5c85453de9 Fix the design lint, clippy and thumbnail test findings of the ported commits
17db616674 Accept panel drops on revealed dock layers
be7bf8a53d Draw transient dock controls in a modeless layer
e739da1c1d Use the resting dock footprint for live edge reveals
847015dd35 Separate dock reveal width from the split layout claim
6f1dce83ef Honor routed whole-wheel messages on rows that cannot pan vertically
21404722e9 Keep distinct line-wheel messages when turning fitted page spreads
f1d1da16f5 Anchor overflow wheel movement at the first displayed tab
3f9de19193 Allow bounded document preview width
ea7cd7cf99 Browse overflowing document tabs with the wheel without changing selection
58ebbd7d69 Allow centred editable text fields
f5072e439a Draw mapped Latin accents in unembedded Arial and Times CID fonts
879948f050 Keep Layers percentage tooltip reusable during field layout
34a2f451af Keep disabled Background percentages out of focus
a52c22b963 Crop bar test: pin the kept ratio to the range ends
bf9a96b2d9 Crop: the ratio fields take 1 to 300000 and report a clamped value (photocraft#19769)
83d30a2f4a Step Layers number fields from a pending draft
3e6f50b20f Crop bar: W and H take 0.003 to 1000 inches in the field's unit (photocraft#19770)
ba9113c681 Use the generated typed-number commit setter
b6d3d394c3 fix(layers): defer typed opacity and fill until commit
c745561eff Keep the caret on a Brush opacity or flow click
1c970528ca Exercise keyboard Escape with a movable font preview lead
7c7f54a3ab Discard an unconfirmed Library font query on Escape
7694c7dfaa Allow a custom title for a tool rail button
dedc37dd6e Hide unavailable Size values from slider accessibility
45ae005d15 Allow Brushes panels to disable and clear unavailable Size rows
61f2de56f0 craft-dwg: dimension styles in a DWG before 2007 get the default jog angle
bbe97a08a7 craft-dwg: custom table cell styles survive a DWG save
2baee54110 craft-dwg: write AcDbVariableDictionary for AC1032 output too
969f1ccd0b craft-dwg: give multileader styles their ACAD_MLEADERVER xdata before 2010 DWG
0b2f3278dd craft-dwg: give table style rows a text style handle before writing DWG
6ba703b44a Expose the layer effects badge as a context menu target
f3c7438ae5 ui-contract: saved_geometry clamps to the window's minimum in the store's units
2c66e67f9d List row: an unlinked chain shows only while its slot is hovered
3c5ac33b9c ui-contract: a saved window keeps its size and place at every interface size, and is recorded on Wayland
```

## PhotoCraft change commits

```text
8f357d710d fix: adapt the layer thumbnail default and the edge-reveal dock test to craft-libs
7e91323e26 Part 6: `ui_set` in `control/dispatch.rs` now checks `toolPresetPicker:
3bcfe09ae9 I made both parts. All three tip-cell tests and the 27 `brush_cursor::`
ede0844f0f I made parts 1, 3 and 4. fmt --check and clippy -D warnings on photocraf
ae3a126eea Tool preset picker: a double click applies once; tests for it and the closed flag
fca4bade07 fix(cursor): a round Pencil cell with non-square pixels outlines its ellipse (#21130)
e4f8d50cd3 I undid the part 5 edit, so `tool_presets.rs` is back to its original te
ef2a3ead9a fix(cursor): a turned view outlines the Pencil's turned tip cell (#21130)
7c743ac2e5 chore: bump version to 0.24.4
753bba7220 A recorded Artboard from Layers step now keeps its `background` and `col
83f4f115e5 Brush Opacity: key the remembered widget with Id::unique (clippy)
6bd09641c0 Info temporary Move hint test: grow the Info group before reading line positions
60958848fd Brush: Enter in the Opacity field the canvas Enter focused gives the keyboard back (#17611)
2f4d93bf17 Layers: a same-pass select and row double click from the Background opens Layer Style (#21727)
cb9c438651 Liquify test: poll the background jobs while waiting for them
40090dfaf2 Pin craft-libs at storytold/craft-libs#7026's new head (bf148459cf)
0f13379719 Pin craft-libs at storytold/craft-libs#7026's new head (5591e96c05)
b4cf3a168d ci: state the Windows rolling entry's measured size and save time
16da36a89e Document the measured grid levels as min(k * (256 / (n - 1)), 255) (#18836)
34bfc7d9e4 Art History Brush: drop the duplicate shared-helper import (#18505)
2031dcd10d Art History Brush: 16-bit alert only in the cases #18505 measured
89778c8d58 Art History Brush: a click shows the 16-bit alert in layered 16-bit documents (#18505)
1e6fa46be7 Art History Brush: keep masked-group admission and format (#18505)
49ba10ab9e Art History Brush: 16-bit alert outranks Lock All, hidden and group (#18505)
d65ed49519 Gradient 32-bit: Lock Transparent Pixels keeps a finite hidden colour over a transparent backdrop (#18661)
2fdab4f26f fix(gradient): a transparent backdrop takes the 32-bit blend's source colour (#18661)
4e8e082a7a fix(gradient): keep 32-bit RGB blend results outside 0..1 (#18661)
e25c848717 Pin craft-libs at storytold/craft-libs#7026's new head (3700a66d7e)
d4204f4c85 Move the craft-libs pin to main's (9f220ce338f5)
c15d2a7495 Move the craft-libs pin to main's (9f220ce338f5)
e1beb0d4e4 Move the craft-libs pin to main's (9f220ce338f5)
d356d33337 Move the craft-libs pin to main's (9f220ce338f5)
fee087b4d6 Move the craft-libs pin to main's (9f220ce338f5)
c70cba66b9 Move the craft-libs pin to main's (9f220ce338f5)
157da1118d build: turn on winapi's sysinfoapi in photocraft-raster
8f125a736f Brush cursor: classify a small tip by its size on screen; Pencil small tip takes the backdrop tone
46ce095f03 Part 1: the head already reads `0.125` as 0 px in a comma region, a test
e0db5a0405 Integration: the Load Selection band tests start from an installed session (#12292)
683bc72c94 Liquify: a held OK waits for the background apply job
f276cec948 Pin craft-libs at its main head 9f220ce3 (has craft-libs#6451) and egui at c4550042, the rev it expects
963635b73d Brushes panel: Size row curve, greying and alerts (#17651, #17652, #17656)
246591a8a7 compose: decode the Temperature/Tint triplets with as_chunks (clippy) (#18836)
39006f7595 Vibrance: render Temperature and Tint from the measured response (#18836)
0baec82f46 Feather: a lone zero before a period in a comma region gives 0 px, as on main
59a5239ff7 Integration: the reduced-picture test compares inside the edge effects (#5561)
f46c81d69f Pin craft-libs at 91dc09a8, the merge of storytold/craft-libs#6847 on main, and egui at c4550042, the egui rev that commit expects
39db69355d Pin craft-libs at 0f07a23b (storytold/craft-libs#6885 merged on main) and egui at c4550042, the egui rev that commit expects
fdcc8fe680 Integration: name a planned copy's work as a trait (#12300)
1b6dbd2d1f Exercise analysis menu selection in bucket mode regression
7f7453f337 fix(transform): detect smart object bar from layer content across stored warps
529972b52d Integration: regenerate the scorecard for P95 and P119 (#20104, #10126)
798c550917 Integration: the copy job test reads the large clip's width before copying again (#12300)
0ef7cd21c3 Integration: Load Selection jobs finish without the beep (#12292)
0f5f4ac519 Integration: small copies inline, nothing reads the older clip, no copy beep (#12300)
74d53c5766 Integration: adjustment layers drag live; a nesting drop redraws its damage (#13001)
d33fa2f4f2 docs: RUSTC_WRAPPER overrides the config; sccache 0.20 reads basedirs at server start
9fb52a5b7e Integration: keep the CPU prefix cache within Memory Usage and off unreadable scratch tiles (#10126)
42184e9699 Integration: a frame's mask stays on its reduced outline in the first picture (#5561)
5004c643a6 fix(artboard): opt Preset out of remembering and apply pre-pass preset
de43d1a40d Integration: DocTextures::new is test-only after the strict retry (#12792)
ef4047339c Integration: build the #8566 port on main's imports and LayerTree (#8566)
7e3403a28c Integration: count the reduced picture as landed, guard its upload (#5561)
5e8e53b6fd docs: SCCACHE_BASEDIRS shares the compile cache across worktrees
5b4a8ce4a3 Integration: port Load Selection as a job onto main's load_selection (#12292)
dbe4ff0a7f Integration: bump the prefix cache generation on clear, perf id P119 (#10126)
fabd9a221c Integration: refuse the replacing stroke in the stack-above cache (#8566)
add198a029 Integration: clamp the 32-bit knockout opacity correction (#16964)
9cf5bbdfd7 Integration: test the copy job's OS clipboard mirror and the lift's blank-tile skip (#12300)
5626e0669c Integration: free a kept large background set before a GPU refusal lowers the budget (#12792)
11f5c99209 Integration: cap History at the stored Memory Usage percent (#11585)
f0f786ee8a Fix two ui-egui tests the craft-libs pin broke
27d3c83de9 Remove tool: Generative AI mode button in the options bar (Off by default)
6c05c86133 docs: install sccache with the wrapper off; quoting that works in every shell
896e5525dd Pin craft-libs at storytold/craft-libs#5518's fix commit (b5e7898abf)
a426b61a0e Preserve Close All parameters and complete bucket selection routing
cdd869bc21 Revert the craft-libs pin to 310cfd4
3fe881697d Control protocol: the release applies a started scrub's offset too (#20823)
08566ef84e Pin craft-libs at storytold/craft-libs#5518's new head (aa909eea06)
8cfff718dc docs: faster local builds (compile cache, sccache 0.20+ on Windows, rust-lld, --timings)
cba4d2c3f6 Properties: W and H start in the Canvas control column (#20808)
d9f6ba500b Agent link tests: retry a failed link start (#21400)
e671d2fbec Mixer Brush: Alt+click on a transparent area empties the brush load
a10148ac84 Feather: the other decimal mark groups between digits of any script
1952d14b38 Tests: follow the craft-libs pin's Tab reveal strips in the Shift+Tab dock test
18f0c5c997 Move the craft-libs pin to fc87585 (craft-libs main)
c7113ff37d Docking: Shift+Tab hiding the toolbar leaves the start edge reveal strip free
cae526eb40 Sharpen tool: clamp alpha after Strength, not before
64807fbf6e Pin craft-libs at ba91e45e; autosave tick takes web_time::Instant
38c740f774 Control protocol: a Zoom scrub takes at least two moves (#20823)
a3ca7f47b5 Re-pin craft-libs at the Layers double-click fix rebuilt on main's pin f8b0606 (#21727)
aa3e2d8397 The failing check was gate / lint. After merging with main, the `NamedPa
2fe0d48f4c Move on main: main's over-the-limit drag test allows the drag's snapshot, whenever it arrives
e6af779c37 Retain stored Paint Bucket modes on hidden Backgrounds
91033141af Follow craft-libs 545d2f7 in ui-egui: edge strip, scrub start, swatch line, Info hint (#20823)
6d2a3705c1 Pin craft-libs at its main head 0f07a23b (#21994)
44f20e69a7 RAW Develop refinement: a develop replaced while it mixes coverage stops between rows (#21754)
19b92e73ef Pin craft-libs at storytold/craft-libs#5845's merge commit 6fba23da96; tests follow craft-libs main
3c4599ee7f Tests: take #21538's updates for craft-libs main's zoom and cursor changes
344f3bc680 Shift+Tab frees the left edge strip when it hides the toolbar's column
407a5082a2 Pin craft-libs at 545d2f7b, the merge commit of storytold/craft-libs#6947
57eba09e02 Preferences upkeep: take the autosave timer's web_time::Instant
0f50d0fec3 Tests: follow craft-libs main's zoom and lasso changes that the pin brings
3fd76145d8 Autosave tick takes web_time::Instant, as craft-libs' timer now does
9537b9b6df Tests: follow the craft-libs pin's Scrubby Zoom, zoom floor and temporary Move changes
9995c4ace1 Qualify resumed bucket closes against the live origin document
fcf284e921 Pin craft-libs back at 77a951f, #5845's head on craft-libs main
d008a9fce6 Prefs: hand the autosave timer its web_time Instant
23e0a9d4ab Apply Image: Scale and Offset only for Add and Subtract, Opacity in percent, greyed Preserve Transparency
96e36cb8a2 Shift+Tab frees the left edge reveal strip, nudge test at the 0.1 % zoom floor (craft-libs pin)
5a50c94343 Pin craft-libs at 50419497 and egui at c4550042
30deb63a15 Tests: take the pin's Ctrl Move cursor, scrub start and 0.1 % floor
61f8c5fc40 Pin craft-libs at storytold/craft-libs#6935's merge commit 3831038e
c3be004f57 Preferences tick: use web_time::Instant, as craft-libs' autosave timer now does
2f93e557cd Preserve bucket close origin and route explicit action and Shapes changes
f2e8f362de Autosave tick: use web_time's Instant, as craft-libs' autosave timer now does (#20823)
c5895bce0c Pin craft-libs at storytold/craft-libs#6874's head (3e158b28): main merged into the Space fix
c2fb2df562 Pin craft-libs at fc875855, the merge commit of storytold/craft-libs#6472
19a8bf5e8c Pin craft-libs at storytold/craft-libs#6542's merge commit ed92878ac9
b6b83b542f Pin craft-libs at 545d2f7b6, the craft-libs main merge carrying #6876
038dea69b8 Pin craft-libs at storytold/craft-libs#5845's merge commit 6fba23da96
eb2032bfb4 Art History Brush: test that a tap's length follows pressure too (#18333)
ab1c2847a6 Update Cargo.lock for craft-libs 0304c2294a
911f35fab1 Pin craft-libs at the main merge of craft-libs#6916 (#20823)
dc4729faf5 Preferences tick: use web_time::Instant, the autosave timer's type at the craft-libs pin
7cc9e88afd Pin craft-libs at the batch branch e66443e9f
c3878d4a93 Pin craft-libs at 035e83a067 (storytold/craft-libs#6177 merged with main)
49d3cb7f1f Art History Brush: a lighter pen press paints smaller dabs (#18333)
153a189914 Blur Gallery: show the selected pin's geometry after a selection in the panel (#16348)
bc57c1e666 Edit: centre a same-document Paste on the active selection too (#21540)
131ecf73eb test(ui): open a document before toggling rulers in restart persistence test
78abdfe730 Docs: type.caret at index 0 takes the first character's baseline shift
43a6216c56 Docs: type.caret leaves out a bare caret's pending baseline shift
4e6c4f3afd Blur Gallery: check the carried drag test by its behaviour (#16348)
2585d70bfb Blur Gallery: test that a click on the canvas adds a pin (#21263)
fadc020c66 Type: reach LayerHost from the bare-caret test through type_tool::host
d8122689f8 Pattern Stamp bar: Pressure for Opacity, Airbrush, brush Angle, Pressure for Size (#12878)
d544d3ebfc Pin craft-libs at storytold/craft-libs#6874's head (4c33d65f): a Space repeat belongs to the latest press of its key
31f0aedf38 Keyboard shortcuts: pin craft-libs at the tool-row Shift fix (#20823)
da2e7dadca Sponge: Angle field and Pressure for Size toggle on the options bar (#13026)
85fee3b613 Keyboard shortcuts: .kys import reads AZERTY punctuation keys (#20823)
0087d744e1 Info: no click-the-image hint while the system colour dialog is up
3e2a8d7c01 Pin craft-libs at storytold/craft-libs#6874's head (b8a2c3ce): a canvas Space claims only the repeats after it
8aa497ad01 Reject inline-only options for stored warp splits
fc94c8cd1c RAW Develop refinement: a re-tone for replaced settings stops between bands and keeps nothing (#21754)
ed40a9ae8a Layer Style: its Color Picker samples the image (#21597)
1e2ec08eeb Pin craft-libs at storytold/craft-libs#6874's head (715e4171): a same-frame Space repeat follows the press
f4b0fffbe3 RAW Develop: a job cancelled for newer settings while its frame is converted publishes nothing (#21754)
95260d3509 Pin craft-libs at storytold/craft-libs#6874's head (b3a7a9aa): unheld Space repeats stay with the focused control
48c5debb71 Artboard from Layers: a Preset menu that fills the size (#14575)
ed14422e75 Pin craft-libs at the head of storytold/craft-libs#6876 (comment fix) (#21754)
b5a5d4c1ff Free Transform: a smart object bar has no skew fields or Interpolation menu (#17883)
96dbde33d2 View: Rulers, Flip, Pattern Preview, Extras and Pixel Aspect Ratio need a document (#19551)
087dd1fd6b Space Hand tests: send the typed space with the press; pin craft-libs#6874's text fix
10fa598b8c Pin craft-libs at 13ae5452: an empty paste reads as a paste with no text
dfa8c83acc RAW Develop: coalesce slider steps and stop stale preview develops (#21754)
b629dc31c1 Type: show the pending baseline shift at a bare caret
9fc87717a6 Pin craft-libs at storytold/craft-libs#6860's new head
c5ebfe9f5d RAW Develop: move the craft-libs pin to storytold/craft-libs#6873's head (#21755)
3218f182c6 Paste: Ctrl+V pastes files copied in Explorer (#21741)
30245f9af2 Canvas: Space's temporary Hand from panel focus and with its menu (#21595)
3881b2593c Brush: show the stroke's string only on the active document's tiles (#21276)
f611d40a31 RAW Develop: the GPU guided filter clamps a rounding-negative variance (#21755)
58e56e3fb9 WIP: RAW Develop: coalesce slider steps and stop stale preview develops (#21754)
9d522c8db2 RAW Develop: pin craft-libs with proxy radii that follow the pixel scale (#21755)
7bf22224bd Pin craft-libs at storytold/craft-libs#6860's head
536b88ee1e Cursors: black and white painted pointers, Object Selection crosshair shows (#21093, #21267)
3d0df0e365 Pin craft-libs at storytold/craft-libs#6808's head ec5ef9163e
cab87b0f84 Pin craft-libs at b7bb60eb, the merge of craft-libs#6005 (Pen crosshair)
d1fb0eddab Pin craft-libs at the batch branch e66443e9f
afedfbfcbb Pin craft-libs at b032d21, the main merge of craft-libs#6094
84e95852cf Pin craft-libs at be2bfb2e, the merge of storytold/craft-libs#5483
769b033cb0 Pin craft-libs at 89a37036: main's pin 5a1966b6 plus craft-libs#6493's change
9c2df9f553 deps: move the craft-libs pin to craft-libs#6847's new head (#21461)
02565c9a3c WIP: Cursors: black and white painted pointers, Object Selection crosshair (#21093)
c6808f8ac0 fix(cursor): the Pencil's hidden pointer shows its tip cell outline (#21130)
a452993770 Pin craft-libs at a8697048fd (craft-libs#6177 head)
6034b1d9a0 Pin craft-libs at storytold/craft-libs#6808's new head (eade8c3554)
681eeb71f6 fix(retouch): the Clone Stamp's no-source alert names the desktop's Alt grab (#21421)
312c8fffad Pin craft-libs at the batch branch e66443e9f
cc602c0c69 Pin craft-libs at storytold/craft-libs#6728's head 17f9f9f (#21727)
ced45fe86f Pin craft-libs at 5909fc4: main's pin 5a1966b plus craft-libs#6464
0b0910603c deps: pin craft-libs at the Windows 8.1 DPI fix (#21461)
008e8b2d01 Pin craft-libs at 25f4b4d0 again (storytold/craft-libs#6644)
e4722bc095 Revert the zoom pointer test change: #21538 carries it
dce80c28e4 Selection cursor test: set the mode through set_selection_mode
2c87c949ff fix(retouch): a refused clone source point says why instead of "Clone source set" (#21421)
23af9b3155 Pin craft-libs at storytold/craft-libs#6728's head 655ea43 (#21727)
2503efdd9e Sharpen tool: with Protect Detail off, each dab is a 3x3 step scaled by Strength
c69e2bb19d Pin craft-libs at storytold/craft-libs#6728's head 7c9ce05 (#21727)
154ffb3ef6 Polygonal Lasso close cursor test: Ctrl with no outline hands over to Move
68dcc3ac09 Tests: follow craft-libs main's zoom and lasso changes that the pin brings
4bd5ea78d3 Tests: take #21538's expectations for the zoom craft-libs commits the new pin brings
f5aa8cb40d Tests: take #21512's expectations for the craft-libs commits the new pin brings
1a5e465662 Polygonal Lasso close cursor test: Ctrl without an outline shows the Move cursor
5fc4f41021 Polygonal Lasso close cursor test: Ctrl with no outline shows the Move cursor
2bff228b5e Feather: a space before the percent sign stays refused as on main
1ae937209f Polygonal Lasso close cursor test: Ctrl with no outline shows the Move tool's cursor
db7f6aa1c8 Zoom pointer test: start the scrub before the drag
26950cd348 Polygonal Lasso: Ctrl with no outline shows the Move tool's cursor at the new craft-libs pin
df0cc473fe Liquify: test that Enter in the workspace applies the warp (#16664)
d91f2199b6 Feather: read the edit-start key with Ui::scope_id
0b5d01a4ba Feather: drop spaces before grouping and keep the edit's starting value
11e16fe8b5 Pin craft-libs at the batch branch e66443e9f
1d428a948d Tests: follow the craft-libs behaviour the new pin brings in
a68ff79841 Check a live Type style in the Indexed antialias test
39fc6a2cc9 Pin craft-libs at 08477c9419 (storytold/craft-libs#6739)
16a5fdb729 Pin craft-libs at 9c5795f, the merge of craft-libs#6012
fffc6f98fc Pin craft-libs at 36ef75e, the merge of storytold/craft-libs#6133 on main
848ed7b0de Polygonal Lasso close cursor test: Ctrl hands the pointer to the Move tool at the new pin
f48b708201 Pin craft-libs at c4fb5fe902, the main merge of storytold/craft-libs#6436
c6e886fb33 Pin craft-libs at b032d21, the main merge of craft-libs#6094
7e9acb3841 Pin craft-libs at 0f4292e8, where #6100 merged on craft-libs main
0ede2c344e Pin craft-libs at storytold/craft-libs#6702's head
7d2663ab3a Pin craft-libs at storytold/craft-libs#6701's head
1e9c5c03fc Pin craft-libs at d08a4796, the merge of storytold/craft-libs#6015
cecbf9a925 Pin craft-libs at storytold/craft-libs#5879's head b1e14500 (review fixes)
08b5074db6 Pin craft-libs at storytold/craft-libs#5879's head 2ddeba49a4 (main merged in)
f7f0646b19 Move the craft-libs pin to the head of craft-libs#6542
55da9c81d7 Pin craft-libs at storytold/craft-libs#6177's head (6fb8a0c, main merged in)
da96352d94 Pan on the CPU canvas: read only the strip a pan shows (#21699)
7f8cdcf43e Free Transform drag: build the options bar once per frame (#21698)
a3a129e34c Polygonal Lasso close cursor test: Ctrl with no outline shows the Move tool's cursor (craft-libs main, #19882)
97f7947e6b Polygonal Lasso tests: the behaviour craft-libs main brings with the pin
a7b33f07f0 Polygonal Lasso close cursor test: Ctrl with no outline shows the Move tool's cursor (#19882)
bb8ad6bd0f Polygonal Lasso test: a plain click inside the selection deselects (craft-libs main, #18116)
2627f572bd Pin craft-libs at storytold/craft-libs#5845's new head 77a951f (craft-libs main merged in)
36a7fa9501 Move the craft-libs pin to the head of craft-libs#6542
4660740716 Pin craft-libs at storytold/craft-libs#6107's head 6f54365
4afd70ceaf Pin craft-libs at storytold/craft-libs#6177's head (a9b0894, main merged in)
1aa41e4a7d Pin craft-libs at 6a519b93, the head of storytold/craft-libs#6472
15f3f4820c Brushes search tests start from a collapsed group; pin craft-libs#6493 head
73cba83a01 Pin craft-libs at storytold/craft-libs#6676: menu marks and icons share one slot
47da1e9ad5 Pin craft-libs at f4c52c79 (craft-libs#5879 head after merging main)
712db1de13 Pin craft-libs at the freehand-over-close cursor fix (craft-libs#6190)
ac85105321 Refuse the Quick Mask-greyed Select items from ui.menu.invoke
eba022faa3 Pin craft-libs at storytold/craft-libs#6643 head (click outside a Scale box applies it)
fcaf32c9ff Brushes search tests: open every group in the fixture
a4bfe03381 Scrubby Zoom: start the ui.pointer scrub test's drag with the 12-point move
fb55d8b915 Selection Ctrl test: with a polygon outline open, Cmd shows the lasso's close cursor (#20370)
898a21a984 Pin craft-libs at 79b2bece, the head of storytold/craft-libs#6472
5f0385453e Restore the workspace version 0.24.2 the main merge dropped
b9106c372d Type: the caret and editing marks follow baseline-shifted text (#21625)
36e288809d ui-egui: floating window Fit/Fill builds its view target with the scroll bars and screen scale
e6cfade83b Polygonal Lasso test: a plain click inside the selection deselects (#18116)
7c42251db0 Pin craft-libs at the batch branch babded5ca
6e086d485b Pin craft-libs at storytold/craft-libs#6102's new head
e0e5f113cd Edit › Transform › Scale only scales: no turning from outside the box (#21650)
f1eb2e33a9 Pin craft-libs at the batch branch b165bdec3
e13b351f4b Canvas test driver: a ui.pointer wait gets the frames it rests
1919bd6695 Pen: the anchor lands under the pointer's nib (#21238)
77f08a0647 Move the egui patches to 6efc3174, the fork rev the pinned craft-libs requires
1a98743681 Pin craft-libs at the batch branch d8b9756d3
a59171134d Batch branch: Zoom hold tests rest 2 s for the measured hold curve
9c81127ba5 Pin craft-libs at storytold/craft-libs#6190's head (main merged in again)
1e6d98eb69 Pin craft-libs at storytold/craft-libs#6102's new head
12bd3c3983 Panels: F5 under a lock treats Brush Settings as a flyout only in a column of icons (#17659)
824a110c57 Pin craft-libs at storytold/craft-libs#6522's silent key filter (84969a73df)
ec97a11c23 Pin craft-libs at storytold/craft-libs#6522's IME deletion fix (1bbdeea921)
3dd44b7412 Brush Settings: fill the group's room; F5 under a lock closes only the flyout (#17659)
82aed145c3 Pin craft-libs at the batch branch 1dbfba56c
0f4083e48d Pin craft-libs at storytold/craft-libs#6522's IME fix (0f28f5bee0)
fbac9f6d21 Pin craft-libs at the batch branch e7702f0b1
569e8a92b6 Pin craft-libs at storytold/craft-libs#6522's wheel fix (fbac3acfeb)
f90566855b Zoom: the preset drop tests expect a point of a view set by hand
1e6c2a5b5f Zoom: preset drop and Selection Brush tests no longer lean on the old fit zoom
c26683ca8f Pin craft-libs at the batch branch 8d6b8cbf1
7add9f143f Narrow the native gradient overlay and custom stroke test documents
363f8f5cf9 Panels: a panel opened during the dock pass takes its icon column's flyout (#17659)
251194650f docs(support): Open a screenshot from the clipboard
47ef667508 Move the craft-libs pin to storytold/craft-libs#6491's head
c738d18575 Center ordinary Paste on the full selection before clamping
a5cd667cf7 Brushes: a Brush Settings button right of the Size field (#17659)
a992b4ae2d Brush resize: a diameter-only step keeps the exact level
9fcb10f4f6 Brush: options bar holds back out-of-range keystrokes, filters typed letters, and Enter focuses Opacity (#17612, #17610, #17611)
e33dd504a1 Pin craft-libs at the batch branch 35351f5f7
c2453b6edd Zoom: the scroll-bar Overscroll tests centre a fitting document in the part the bars leave
8699be6328 Move the craft-libs pin to storytold/craft-libs#6491's head
4a9641adbc Delay-load test: Windows.Data.Pdf.dll may be in neither import table
e2b7520397 Brushes panel rename tests: double click on the painted name
1329c5ff36 Windows.Data.Pdf.dll is no import at all with winprint.rs#28
25ca32db93 Delay-load test: windows.data.pdf.dll is no longer linked at all
ec04889f57 WIP: Brush options bar: live apply, typing filter and Enter focus (#17612)
e005b912b6 Pin craft-libs at the batch branch 6f21cf79f
5de7dc9d82 Brush resize tests: release through the testing helper (clippy)
c78dc62b0d Pin craft-libs back at daa91e06, #6100 on photocraft main's craft-libs rev
56819eaa40 Brushes panel: show matching group headers in search (#17657)
334ac5ed6d Pin craft-libs#6434 at dfcd466 (merges with craft-libs main, no main in)
b78076a50e Zoom: tests that assumed the exact first fit or a fit centred on the whole canvas
2d2a2a0ee8 Pin craft-libs at storytold/craft-libs#6133's head a77e298
0dcf0eb549 Move the egui fork pin to 6efc317, the rev craft-libs 257df21 builds against
ceefdb29e9 Pin craft-libs at storytold/craft-libs#6102's new head, back on the photocraft pin
5d9f10b7d7 Pin craft-libs at f6fab73, the head of storytold/craft-libs#6100 after its main merge
746f553617 Brush: per-movement HUD drag axes and sampled-tip opacity (#17614, #17617)
609579a465 Pin craft-libs at storytold/craft-libs#6190's head (main merged in)
6b7ca8d650 Move the egui fork patches to 6efc317, the revision craft-libs 5276bc3 expects
f578e16e63 Pin craft-libs#6434 at 3cac3d4 (main merged in)
9b0d32039c Pin craft-libs at storytold/craft-libs#6133's head 1864392
2464e2a2f5 Pin craft-libs at storytold/craft-libs#6177's head (257df21, main merged in)
0f682611b4 Brushes panel: pin craft-libs at the head of #6385
e40af6b139 Zoom tool: a zoom step eases in and Alt release ends it (#18683, #18685)
152abd07f2 Patch egui at 6efc317, the storytold/egui revision craft-libs main uses
21e2c38827 Pin craft-libs at craft-libs#6107's head 8e284dc (merged craft-libs main)
723b22f4fd Pin craft-libs at storytold/craft-libs#6102's head after its main merge
b0db0a5ee8 Move the craft-libs pin to storytold/craft-libs#6464's head 5276bc3
f8c22a209d Pin craft-libs at the batch branch f6d7add1d
fd5c5afba4 Center ordinary raster Paste on the active selection
49f4bb807f Zoom: a document that opens in a floating window keeps the exact first fit
d4cf3fa289 Pin craft-libs at storytold/craft-libs#5879's new head (d80d623)
34e90eef32 Pin craft-libs at the batch branch f22f692d8
f21fe4535b Move the craft-libs pin to craft-libs#6464's head (minimum toggle review fixes)
f5d0e12c64 Pin craft-libs at storytold/craft-libs#6450's head (b3399345e3)
fe03c3fd84 Momentary Zoom test: start the scrub before the move it measures
e52a045597 Move the craft-libs pin to the zoom alert commit fix (craft-libs#6436)
b7b0ac7304 Pin craft-libs#6434 at 340e538 (RectZoom non-exhaustive)
3fea34ca60 Move the craft-libs pin to the review fixes of storytold/craft-libs#6463
0318b875ab Zoom: the scroll bars measure the part they leave; pin craft-libs at #6450's head (4bfd213)
c85c5e25e4 Move the craft-libs pin to the focus-loss alert fix (craft-libs#6436)
304e7e0807 Pin craft-libs at the batch branch e13b73325
41dd500e26 Windows delay-load test: windows.data.pdf.dll may be no import at all (#20758)
9970259038 Pin craft-libs at storytold/craft-libs#6402's new head (819a4d71ee)
a8b8e5f201 Status bar zoom field: turn on the colon ratio there only (craft-libs#6436)
d544733541 Zoom tool: zoom-out click at the minimum steps up, the next returns (#17923)
13c96c3074 Pin craft-libs at storytold/craft-libs#6450's head (209a860a1e)
ba743a3098 Pin craft-libs#6434: a Shift rectangle onto the pasteboard keeps the fit
81da4e1733 Pin craft-libs at storytold/craft-libs#6402's new head (b5cd767cb2)
299c1f50b7 Move the craft-libs pin to the zoom field review fixes (craft-libs#6436)
714bf0b1f3 Zoom tool: Scrubby Zoom starts 12 points out and counts from there (#18681, #17967)
7b75f75678 Zoom: tests use the canvas test harness, Actions replay test fits with the 11 px margin
ff514e3d0e Pin craft-libs#6434 rebased onto the pinned craft-libs rev
bec934a298 Status bar zoom field: pin craft-libs with a:b ratios and the range alert (#16780, #16784)
a08ce56dfc Pin craft-libs at storytold/craft-libs#6402 cut from the pinned fa00c191 (60615bb9f9)
7bbc0e7686 Pin craft-libs at the batch branch 3d5a934e3
d7470678f9 Zoom tool: Shift held at the release fills the view (#17922)
7978e0dc23 Brushes panel: pin craft-libs at the review fixes of #6385, drop unused imports
f03f30cdd3 Pin craft-libs at storytold/craft-libs#6402's new head (510bae920a)
fc5cc0496b Pin craft-libs at the batch branch 110c0b9aa
331bb7e023 Batch branch: egui patches at craft::egui_fork::REV of the craft-libs pin 8d375fadf (#20758)
10590f0c25 Zoom: least zoom between 0.1 % and 50 %, Fit on Screen margin in screen pixels inside the scroll bars, open on the zoom stop below the fit (#17925, #17924, #17927)
81bc73eaf0 Pin craft-libs at storytold/craft-libs#6402's new head (bfb310f42d)
234bfa2a87 WIP: Zoom: minimum zoom limits, fit margin and opening zoom (#17925)
2c294ea104 Brush options bar: the Angle field and its alerts (#11811, #17613)
653dfbc063 Brushes panel: Delete key leaves presets alone, double-click renames in place (#17650, #17655)
034c5643f1 Pin craft-libs at the batch branch 8d375fadf
079387ff08 WIP: Brush options bar: the Angle field and its alerts (#11811, #17613)
d470e84506 Pin craft-libs at the batch branch 35913ee25
61b83f5201 Pin craft-libs at the batch branch f352f2011
2a4d6d59a2 Pin craft-libs at the batch branch cf942dc89
dc53b65966 Print One Copy uses the current document tab title
faceb4187f Pin craft-libs at the batch branch 61b96038d
05ee850439 Pin craft-libs at the batch branch ff70b8454
4c9bc6ef89 Pin craft-libs at the batch branch 3eaba375b
942d853a28 Pin craft-libs at the batch branch 56231f656
cfbfe80d57 Pin craft-libs at the batch branch 662cf43bb
630a8c1ccd Pin craft-libs at storytold/craft-libs#5879's new head (54ebbb9: the PR on craft-libs fa00c19, same egui fork as main)
d061d563e0 Pin craft-libs at the batch branch 74230c618
cc3dd5a5d9 Pin craft-libs at storytold/craft-libs#5361 head 8dcbd5596a
774eba5468 Pin craft-libs at the batch branch 62ac56cea
67c808659e Pin craft-libs at the batch branch 9623c85aa
45daa03543 Check the Move start-position guide between layer centers
519a2760f9 Pin craft-libs at the batch branch 908133d39
bf9e7b447a Find and Replace Text: focus in a field's edit menu is no Tab out of the window (#18268, #20758)
91fe85256b Batch branch: egui patches at craft::egui_fork::REV of the craft-libs pin 10fcbebf2 (#20758)
cef47ce67f Pin craft-libs at the batch branch 10fcbebf2
67ea3db432 Batch branch: Cargo.lock windows crates as on main; Change keeps its locked-layer error (#20758)
c77942869e Polygonal Lasso: the Lasso's glyph while Alt draws a freehand segment (#20371)
935d055a10 test: assert the Polygonal Lasso keeps its own cursor under ⌘ with an outline open
5a2e4ed7ca Selection Ctrl cursor tests: the Polygonal Lasso too, and its open outline keeps the lasso cursor (#20372)
28351e699b Pin craft-libs at the Layer Style fix on top of the current pin
2d716fd95c Move the craft-libs pin to storytold/craft-libs#6177's new head
a4329520d0 Give the deferred transform fixture a valid font atlas
4ee318d46d Magnetic Lasso: centre mark on the Caps Lock circle, four dots at Width 1 (#19898)
47eeb83e0d Limit the rotation guide comment to cropped Straighten
73c9f9ff54 Eyedropper batch: take the window colour where the drag's scroll lands
98ed24621f Pin craft-libs at #6100 rebuilt on the current pin; egui back to main's rev
32bc77233b Keep the requested transform mode when a large preview opens
1b1b7ca511 Pin craft-libs at the batch branch a769927c4
1255a81118 32-bit Pencil: gate the measured round radius on the requested roundness (#17758)
a6626a7dec Move the craft-libs pin to the close-square rotation fix (#19895)
718c5949fe Describe how arbitrary rotation aligns pixels and guides
567070e28e Move the egui patch to the fork commit the new craft-libs pin expects
5d834aa90f Cargo.lock: keep gpu-allocator on windows 0.62.2
c1c788ade9 Test: a filled outline is not a ring (#21276)
2bd8f2df40 Pin craft-libs at the batch branch 566b37467
1adb990f44 Pin craft-libs at #6100's doc fix; note the Magnetic Lasso in the test's module doc
f543d64c75 Move the craft-libs pin to the head of storytold/craft-libs#6102
a607ac35bd Pin craft-libs at storytold/craft-libs#6095: Layer Style dialog keeps one size (#21339)
c4107ef12a Pin craft-libs at the Magnetic Lasso close-cursor fix (#19895)
bc18c45006 Eyedropper batch: answer CodeRabbit's review
38b2237ef9 Pin craft-libs at 36626ab (craft-libs#6012 head); match the ring outline in the test (#21276)
dfbcf97d5f Selection cursors: star badge for the precise Intersect cursor (#19885)
14bfb93737 Selection Ctrl cursor tests: the scissors inside the selection, not only not the Move cursor
b57045992a Pin craft-libs at the batch branch 05074f99f
74263b9c75 Pin craft-libs at #6100's review fixes and egui at the fork rev it checks
5fc8435032 Pin craft-libs at storytold/craft-libs#5361 head b55ba43606
5ada74c39f Magnetic Lasso: pin craft-libs at the inside-selection cursor fix; a press inside still starts an outline (#19894)
3ff4896d36 Batch branch: egui patches at craft::egui_fork::REV of the craft-libs pin 7758146ce (#20758)
1fa9b88729 Pin craft-libs at the batch branch 568002deb
6665ac6b63 Selection tools: Ctrl outside the selection shows the Move tool's cursor (#19882)
2b20e0e9fe Lasso: plain black arrow while dragging the selection outline (#19884)
264b1fb52b WIP: Layer Style dialog keeps one size across pages (#21339)
05b0b4ae09 Pin craft-libs at the batch branch 7758146ce
9787206013 Cursors: Caps Lock gives the Pen the crosshair and the Eyedropper its target (#16821)
0d6dd8ddb6 Pin craft-libs at the batch branch 9491923aa
91b0214d4e Screen mode: Shift+Tab that hides the toolbar with its left column frees the left edge strip too
4394cc5f51 Brush: ring the brush end with the pulled string's reach while painting (#21276)
e0f7bc2038 Find and Replace Text: second round of batch review fixes (#20758)
5613cba067 Screen mode: pin craft-libs at db994d828 (the overlay dock's hold takes drags too)
51640f6014 WIP: Brush: show the pulled string's circle while painting (#21276)
76345e394e Batch branch: egui patches at craft::egui_fork::REV of the craft-libs pin (#20758)
cc0f316266 Screen mode: a press on a revealed dock's empty body stays off the canvas
b49ac5c100 Keep main's eraser build-up profile in the merged dab path
c640e11f07 Find and Replace Text: batch review fixes (#20758)
4da506fe2c Pin craft-libs at the batch branch aa202524b
edd42ef0cd Close failed Free Transform previews when Apply is refused
94e4153578 Seed the Paths panel scroll fixture with saved paths
59df57e45f Use real Gradient Overlay colours in the colour mode fixture
9ceacc5bcf Reject unknown Duplicate Action options before copying
19046f90b1 Screen mode: rustfmt the Shift+Tab test's toolbar check
f4ce2c9782 Pin craft-libs at the batch branch 15f6316f3
e95fa9c59b Pin craft-libs at the batch branch 7ff34ad06
c36b6c987d Pin craft-libs at storytold/craft-libs#5879's head
1777d20021 Screen mode: pin craft-libs at the change alone, toolbar check in the Shift+Tab tests
e4e0295a1b Use an installed checkerboard in the Pattern Overlay regression
2534108db1 Pin craft-libs at storytold/craft-libs#5879's head
249ff17681 Reject unknown Gradient Overlay options before editing
cb5d680d17 Reject unknown Pattern Overlay options before editing
e66c638224 Explain the multiple-layer Content-Aware Scale shortcut refusal
c537d2bf62 Pin craft-libs at storytold/craft-libs#5879's head
3fc692847f Screen mode: Shift+Tab in Full Screen, revealed panels over the canvas below the bars, 10 px edge zone (#16842, #16847, #19875)
b8525d6383 Reject unknown Drop Shadow options before editing
4aa540ecce Find and Replace Text: the window searches its selected layers; the cursor stays in its document
667d2210fd Pin craft-libs#5777 head (popup close waits for its panel)
b8111cd5f6 Use supported Bevel colors in color-mode tests
37df3fcd2d Pin craft-libs at storytold/craft-libs#5879's head
c5e9e12be0 Show Auto-Show Hidden Panels in Preferences now that it is read; scorecard; pin craft-libs#5777 head
5e4991cd6b craft-libs pin to storytold/craft-libs#5509 at b6b737e5
dc67f13e05 Build the Apply Image fixture with core raster edits
99895166d3 Screen mode reveal test: measure the canvas while the dock is revealed
f489b7c46e Reject unknown Bevel and Emboss parameters
e1f6ae52bb Validate Apply Image automation parameters
cae0952872 Validate HDR Toning automation parameters
785f2ea8b0 Validate Transform Selection automation parameters
d05bfb2509 craft-libs pin to storytold/craft-libs#5509 at ba4a4bb5
f7b7e22a2f Screen mode: revealed panels cover the canvas instead of moving it (#19876)
115ef66af8 Validate Selective Color automation parameters
27b7e463d0 Find and Replace Text: 255-character fields, texts and checkboxes kept after a restart (#18269, #18271)
362abd4529 Screen mode: the edge reveal follows the reference application (#19877, #19874, #16843, #19878)
05009bdbb6 Validate Set Path automation parameters
750dffb076 Keep legacy Replace Color dialog metadata compatible
38a1dd4534 Validate Inner Glow command parameters
d06fe56317 Find and Replace Text: keep the three Don't show again settings after a restart (#18264)
048acbce47 Validate Replace Color automation parameters
d864b90762 Find and Replace Text: end-of-search message, its stored Don't show again (#14665, #18264)
4453ec0d81 fix(edit): cap Find/Replace Text fields at 255 characters (#18269)
ded3429298 Validate Outer Glow command parameters
ae13cb9498 WIP: Find and Replace Text: end-of-search message and its Don't show again (#14665, #18264)
b42fd22f09 Localize tool rail titles and tooltips
9e511a5fd2 Validate Shadows/Highlights command parameters
3a6101af43 Find and Replace Text: a match inside the user's type edit can be changed (#14670)
e5c38e6480 Validate Color Overlay layer-style parameters
5da9a2cc3b Find and Replace Text: name the layer param; test the match positions (#14670)
4421143d4e Validate Satin layer style parameters
13403aeca9 Validate Style Preset Apply parameters
8c474fb141 Reject unknown Interpret Footage parameters
a8cec3e44d Find and Replace Text: Tab wraps inside the window, buttons answer Enter and Space, a match's session ends without a state
ff129290f6 Find and Replace Text: search from the caret in type edit mode (#14670)
30ac137ced Eyedropper: Ctrl+drag on a colour sampler moves the sampler (#11749)
ffec41a193 Validate fixed-mode Path to Selection parameters
1e2033d792 Validate Make Shape from Path parameters
8baf9252d1 WIP: Find and Replace Text: search from the caret in type edit mode (#14670)
1dd60b20eb Sample the pasteboard during a Color Picker drag (#21010)
c39c8f8c88 Reuse the rendered filter preview in regression comparisons
948881fed4 Key Layer Style previews by document and layer
8c31883001 Use a smaller document in the idle options bar test
4655a3994d Brush Settings: F5 hides it again; Open Settings pick shows, never toggles off (#17659)
181e9de809 Clarify short accessible labels in PR checks
3c3c471618 Validate Gradient Fill gestures per command
347400bc8b Reuse canvas fixtures across painting cursor checks
91d6e7958c Smart guides overlap tests: keep every measured point inside the 100 % view
77b826a55e Find and Replace Text: one history state per window session, Cancel takes the session back (#14667, #18263)
85c3664bb4 ci: re-run checks (flaky runner / stale run)
4457b7f275 Control protocol: document ui.click {label} for a picker row (#16796)
2245a31790 Options bar: a click on the tool icon opens the tool preset picker (#16796)
7fbb1dd376 Smart guides: Ctrl-hover lines to an overlapping layer run through the selection's centre (#19834)
5aaaecdd49 Find and Replace Text: Enter steps to the next layer, full Tab order, title-bar X (#18261, #18267, #18270)
3de69f146a Show retained filter warnings after Embed Linked
281cb0aceb WIP: Find and Replace Text: Enter, Tab order and title-bar X (#18261, #18267, #18270)
f27e899466 Info panel: key the hint line's memory by Ui::scope_id
04852ba1b6 WIP: Find and Replace Text: one history state per window session, Cancel rolls it back (#14667, #18263)
34c522f856 Find and Replace Text: test that the window's Ignore Accents checkbox reaches the command
fd8b25d1b3 Exercise Quick Mask reset through the engine command
e367a49f68 Find and Replace Text: the window's fields carry the edit menu of #18268
09916e675a Keep Quick Mask color reset independent of the target
57f3ab76c1 Find and Replace Text: the Ignore Accents tests build their session with crate::session()
2f37a0ac4f Keep nonfinite paint feather handling explicit
804cb5e95c Keep selection feather calibration out of paint coverage
6d3d840607 Validate Split Warp command parameters
ff511c7010 Eyedropper inactive-document tests: real press order and the Ctrl key
88840fa7c3 Find and Replace Text: sort the find_replace imports after the engine-core port
9a5efd2d4d Right-click menu tests: Paste asks the platform for the clipboard; an empty Undo leaves the document alone
d26330f1e3 Image Processor test: check the read error by our own message, not the XML library's wording
f2014c02f1 Cargo.lock: move only the craft-libs rev, keep the other packages as on the batch branch
d1483561b6 WIP: Vibrance: Temperature and Tint (#18836)
0111e449ff Keep Free Transform preview failures out of the canvas
85a3da0b58 Eyedropper ring test: the pasteboard now picks its colour (#11755)
6600c2ecb3 Info hint tests: read the hint's label node, not the live region's copy
1a13903d9c Find and Replace Text: the window sends only the parameters the command knows
07152df435 Dialog text fields: the right-click menu follows the clicked field (#18268)
f5e22a5a2e Pin craft-libs at the find-replace-text batch branch (#18268)
bbdf904703 Validate Border Selection command parameters
9bb4b167f1 nextest: run only the three agent link tests alone on Windows CI (#19563)
8264b52131 Eyedropper tests: rustfmt import order
a3e905d949 Reject unknown document activation parameters
914d4eb2e1 Eyedropper: sample the window outside the image area, scroll one step per move past its edge (#11755, #17713)
e467b92ba9 Reject unknown Merge Visible parameters before merging
dcf1d772e9 Validate History Brush source selection parameters
5cfb22d2a8 Info panel: Eyedropper, temporary Move and Alt eyedropper hints (#17728, #17729, #17730)
c36f09853f Info panel: read the Gradient hint's announcements pass by pass
38a6a34b59 Deliver modifier changes as events in the Info trial
fa64ea1868 Show Gradient tool hints in the Info panel
1618d7f15c Use existing glyphs in the Layers footer creation menu
30f1a93f3e WIP: Eyedropper: sample outside the document, drag auto-scroll (#11755, #17713)
4da4bceec9 WIP: Text fields: the right-click menu follows the clicked field (#18268)
fb654faa1e Find and Replace Text: the no-type menu test expects the modeless window
7f4d8e494a Eyedropper: test that 32-bit documents pick the stored linear value (#11754)
e5c23df288 Drop the agent-link test group: Windows CI already runs these tests alone (#20447)
37f7dd6dba Agent link tests run alone so PowerShell finishes its token file (#20447)
0f0d9abad7 Eyedropper: sampling ring stays without a sample and gets its measured look (#17714, #17715, #17716)
b497883c5a fix(paint): share small-pencil dab axes with reference oracle (#17758)
d10b930cc1 Keep inactive Eyedropper host and release routes intact
a3e6035f40 Keep the locked windows versions when moving the craft-libs pin
6350cebf0b Keep single-canvas Eyedropper activation below actual size
f874ac5987 Sample inactive documents with the Eyedropper
53d1a2d000 Eyedropper: Sample menu reads "no Adjustments" in lower case (#11753)
a3b62dd4d9 Enforce the measured first Move drag frame budget
1bd6a55c7c Marquee Feather: the other decimal mark gives 0 px, 50% gives 50 px, no alert
6d0fa8a25e style(compose): drop unused closure parameter in TempTint stage
6738b5e2e0 Cover preview handoff across edits, cancel, and Warp
8bb57e6aec Use the host worker for session-owned preview snapshots
b449c4c908 Free Transform: keep the Move grip active while preparing its preview
971b414423 feat(vibrance): temperature and tint sliders, rendering and PSD keys
8b5ae4c0da Disable anti-alias choices while editing Indexed Color text
60e45b73cd test: Magnetic Lasso close cursor in a 7x7 square and with Ctrl (#19895)
2fc9e7d4c1 test: Magnetic Lasso cursors over a selection (#19894)
4dbb337112 Restore saved Find and Replace selection on document switches
cc6b734ff0 ci: restart the checks
033db15d2e Reject unknown File Info parameters
4149d935bd Only seed the Clouds commands in the channel fixture
839ba76a3a Validate Equalize adjustment parameters
891999a761 Fix rustfmt import order and F5 assertion wrapping.
3c54b5becd Match F5 hide to iconic Brush Settings flyout semantics.
9a3079e021 Assert iconic Brushes start and OpenSettings after showing Brushes.
dfe9d3cf76 Reuse shared background tiles when applying Curves
9b959a3072 Keep Brush Settings closed at launch in the Brushes tab group.
26ed2b0c19 Brush Settings tabs with Brushes in the default workspace.
e53072ea2f Find and Replace Text: keep the remembered match to the document it was found in
8734a3c2ca fix: commit displayed bucket mode on spring release
feecd1a0a6 Keep the dialog title override local to Artboard from Layers
beb6dbd1eb Match the New Artboard from Layers dialog fields
9dcc3fd68c fix: Pencil size 2-3 tips are always a full square (#17758)
755ad4e976 Cover bucket mask targets and keep option helpers before tests
4840a62b71 Keep stored bucket Clear and Behind while Background shows Normal
e973053e48 gpu tests: give the gradient base the field main added to Fill::Gradient
286aee324f scorecard: name the 32-bit unfeathered hiding vector mask among the cases that render on the CPU
f6d7df9a46 gpu: keep an unfeathered hiding vector mask on the CPU in a 32-bit document
e5703fd4a7 gpu: knock out wherever a 32-bit shape's alpha is positive, however small
50966e3b93 ci: restart upstream checks
e44755ce9f Remove the unused GPU setup Role import
2c3ce60434 Fix the GPU stroke-shape borrow in the PR preview
19edfcf721 Quick Mask greys Select > Color Range, Focus Area, Subject and Sky (#17794)
a3770ad994 gpu: preserve HDR clipping coverage at gradient and mask boundaries
bd3cf321ed gpu tests: plan the dividing shapeless blends in their own test
8f6e8ae393 scorecard: name the four blend modes that keep Transparency Shapes Layer off on the CPU
20787f4ecb gpu tests: give the clipped grouped-effects child opaque pixels so the grouping shows
f32bf4581d scorecard: name the half-float mask case among those that render on the CPU
a8b011029e gpu tests: grouped interior effects on a clipped layer, and a pattern overlay among them
52917f8aac gpu: list the half-float cases that still render on the CPU
260e42e1f8 scorecard: say which Advanced Blending cases still render on the CPU
75b797512b gpu: composite Blend Interior Effects as Group on the GPU
8b41949ae7 compose, gpu: mix a hiding mask only within the layer's reach
fe0fd65b8c gpu: test hiding-mask coverage before it is stored
ed968d153d gpu: lay out fills under a hiding mask in the frame the CPU uses
8844781660 gpu: keep the backdrop exactly where a hiding mask hides everything
4a9449681f gpu: upload masks that hide effects at full precision
5b72f0da01 gpu: key a layer's mask subsets by role, not by bits in its id
ea050703f0 gpu: composite Layer / Vector Mask Hides Effects on the GPU
4c76aadb51 gpu tests: make the near-transparent 32-bit layer case fail when its alpha is lost or raised
9f5b7ce71b gpu tests: require whole tiles from both conversions in the 32-bit coverage texel test
8ee09310ad gpu: keep shapeless Color Burn, Color Dodge and Vivid Light on the CPU with half-float accumulation
aa046953da gpu: keep shapeless Color Burn, Color Dodge and Vivid Light on the CPU at 16/32 bits, as Hard Mix
a3c8651ee8 compose: name the half-float mask case among those that render on the CPU
4692d288d2 gpu tests: render the shapeless Color Dodge group case once per opacity and Fill
304e153908 gpu: keep shapeless Hard Mix on the CPU with half-float accumulation
be20d0d0ca gpu: keep Hard Mix with Transparency Shapes Layer off on the CPU at 16/32 bits
47f1be2e7b gpu tests: individually blended clipped layers with Transparency Shapes Layer off match the CPU
0466481edf gpu: composite Transparency Shapes Layer off on the GPU
414cd78878 gpu: carry a clip base's coverage, opacity included, at both ends through half floats
3cc593db42 gpu: keep layer alpha at plain half precision and read a 32-bit clip base's coverage at full precision
12d63971c6 Preserve Find and Replace warning state through a search
404ee41915 Status bar: an out-of-range zoom applies the nearest end and alerts
48cec2a31a gpu: keep near-full clip base coverage partial through half floats
a572ff3506 gpu: keep individually clipped HDR values at full coverage, and fills occluding without clipped layers
f94bf58726 gpu: composite Blend Clipped Layers as Group off on the GPU
fa8afa9ff9 gpu: keep a split shape's fill apart from its full content in the resident cache
1a10d2414b gpu: keep pixels outside a partial-opacity knockout shape unclamped
9512d79323 Brush cursor: pin craft-libs to storytold/craft-libs#3275's change, show small tips at their size
4e6e7040e3 Close: hand the command's snapshots of a closed document to the release thread
3023f57c41 Close tests: ask the core session how many documents are still being released
31ed8d6a5a Move tests: colour settings through ColorExt, as main's tests do
eb3ad52221 ci: keep the Windows workspace crates in the cache
251b33c997 Install the engine command registry in the relocated test fixtures
a7b791cda3 Use the window submit intent for the default Find and Replace warning answer
7cc517a964 Route Find and Replace Escape through the window input
d61ea63b11 tests: keep the CPU-only canvas fixtures on the CPU now that knockout runs on the GPU
01b6e101fa gpu tests: knockout parity against the CPU compositor
58f6541951 gpu: composite Advanced Blending knockout on the GPU
010a18121d compose: expose the knockout scope and gate helpers to the GPU planner
126bf9ce89 Restore the Blur Gallery canvas pins (#16348)
2d16596bf8 Find and Replace Text: every replacement is one "Find Replace" history state (#14667)
9f18ade739 Find and Replace Text: Whole Word Only skips an ignored accent mark before the match
76078b8140 Find and Replace Text: Ignore Accents matches a letter with or without its accents (#14663)
e14a5d799e Eyedropper: a click on the pasteboard takes the pasteboard colour
ea5793dcc0 Move tests: the helpers return the boxed app, as main's tests do
91e4b3007f Move: a drag snapshot isn't clipped by the artboard holding the layers
0c258289a4 Move: lay a proxied drag snapshot on the proxy's grid, where the layers are
c1b9586e02 Reduced first picture: power-of-two GPU tiles, effect pattern tiles shrink, a continued redraw keeps its landed picture (#5561 review)
3e5142e2ef Reduced first picture: a stale fill cache is dropped, not matched by the scaled fill (#5561 review)
d1d4e338dc Reduced first picture: pattern fill tiles and shape feathers shrink with the pixels (#5561 review)
120c070379 Reduced first picture: a finished block's mip rebuild no longer eats into its pending neighbours' (#5561 review)
ba404d5c5b Reduced first picture: shape paths and stroke widths shrink with the pixels (#5561 review)
4c520f8604 Large document: a zoomed-out background redraw shows a reduced picture first (part of #5106)
f44f0578c3 Move: make a costly drag's snapshot from a scaled-down proxy of the layers
89795b353a Preserve outside Find and warning preferences during search
2a7897e33b Authorize Find and Replace control edits and clear stale matches
c9735dae9b Wrap layer warning text within the dialog
6545b39498 Verify warning keyboard dismissal and default Skip
1177683d6b Initialize fonts before drawing the dialog in the harness
ca99cadabf Skip hidden type layers and prompt before continuing
ab489b1d53 Cover Find and Replace keyboard focus
cb41d46210 Add modeless Find and Replace Text dialog
3e9fdc7e43 gpu: batch tile uploads when a large document composites
7ee037ebab GPU canvas: bind only the passes that draw in a page cell
74ae3fdf3e Move: log whether a costly drag shows a snapshot or an outline
589e17a0c5 Brush cursor: a tip under 3 pt shows inside a crosshair that leaves it clear (#13602)
56f8b28b74 Move: free the oldest display's snapshot texture explicitly
774798a54b Move: hide the layers once the snapshot's picture has arrived
c344ce8f8c Move: convert the drag snapshot for each display; snapshot tests on native only
126f8b4939 Move tests: clear the texture updates the straight-alpha test read
632185b667 Move: draw other views' overlays in a function of their own
2b3b70e5da Move: snapshot in every view, one render at a time, outline on the web and in Pattern Preview, display-converted straight alpha
21bb519528 Move: show the drag snapshot without waiting for input, cut it at the canvas, and redraw an overshooting preview on release
adc0e74a7e Move: drag a snapshot of costly layers and redraw only where they land
ac1f62b62f Close: count a document out only after its fallback release; count release threads directly
c592c5b9e8 Close: free closed documents on one release thread
759b61bfb0 Close: count a document being freed out with a drop guard
f5d25466e0 Canvas residency: allow the large-canvas overshoot only on a card with known memory; test mixed background sets
8cb5b13a1d Keep a large background tab's canvas when a small tab needs room
fa6dc4727a Close: release the scratch pool once the closed document is freed
65081a0b52 Float Selection: report a scratch read failure as one, not as lack of memory
3c12fe97ee Close documents off the UI thread
47f26ea78a Float Selection: fail the float when a piece tile can't be read back
97c0ab1cda Float Selection: allocate the shared solid outline tile fallibly
8037bb0dc4 Float Selection: build the moving outline per tile in parallel
089884b7c0 Copy: mirror every copy to the system clipboard while Export Clipboard is on
48ae24f8d9 Copy: say the 64 MP limit is PhotoCraft's; clear the notice when Paste imports; test the wording
1ff2ff4a63 Copy: clear the kept-in-PhotoCraft notice on every new copy; don't promise what Paste uses
71b60d4478 Copy: clear the kept-in-PhotoCraft notice when a newer copy reaches the system clipboard
7b330a6b25 Copy: one kept-in-PhotoCraft notice, shown at once; compare the default pixel as bytes
c250f6e20e Load Selection: stop on cancel, full path for non-GRAY8 selections, Extras only on the shown canvas
6ddf2b4a2e Copy: stop on cancel, one clipboard conversion at a time, say when a copy stays in PhotoCraft
beaea9406a Load Selection: match the full-canvas path off the canvas edge; reveal Extras only on the shown document
a61a298bc9 Copy as a background job; mirror large clips off the UI thread
ca824fb70f Load Selection as a background job; read a layer's transparency from its tiles
62c6faa8ad Review (#11585): literal expected History budgets with boundary cases, a test of the public path, and docs for the unknown-memory fallback
1a559019a0 Review (#11585): saturate the stored-preference expectation too
fb1b7da3f5 Review (#11585): History budget tests saturate their expectations on 32-bit targets
2b9f6a46f3 History stays within the machine's memory: Memory Usage capped at 70 % of it (#5106)
bbeb32f30d test(compose): the prefix cache drops what a mask, an effect or the global light changed
c5fc2eed40 style: rustfmt the prefix cache change
12d6ba9e10 perf(compose): CPU prefix cache for redraws over the GPU budget, P78 563 -> 10 ms (#6533)
88a6aeabd2 test(gpu): the cached stack above matches over a translucent backdrop too (CodeRabbit)
dd3b9cbeb4 fix(gpu): a smaller composite-cache allowance drops the cached stack above (CodeRabbit)
678493aa85 fix(gpu): lower-stack captures leave room for the cached stack above (CodeRabbit)
99a48a68a1 perf(gpu): cache the stack above a repeatedly edited layer, P60/P61 ~12 ms
```

## Measured suites (merged trees)

craft-libs (`933fb49765`):

- `cargo nextest run -p craft-design-lint`: 29 passed, 0 skipped (58–105 s).
- fork pack (14 crates, 6,094 tests): 6,011 passed, 2 skipped (498–538 s).
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo nextest run --workspace --no-fail-fast`: 27,866 passed, 78 skipped (3,185–3,227 s).

PhotoCraft (`8f357d710d`):

- `cargo xtask gates` (fmt, check, clippy, layers, panel-commands, wasm, parity, ci lint): 9/9 exit 0.
- targeted pack: engine-core all + 250 UI trials passed.
- `cargo nextest run --workspace`: 21,701 passed, 102 skipped, 0 failed.
- `panic_hunt`: 8 passed.
- `cargo xtask test-corpus`: 785 + 703 + … all ok.
- release build: `photocraft.exe` 336,185,856 B (SHA-256 `FF2AD201BBD1E24F…`),
  `photocraft-cli.exe` 144,605,184 B (`D26B9B3865F8993C…`), CLI reports `0.24.4 (dev build, 8f357d710)`,
  15 s GUI smoke printed `WINDOW: PhotoCraft`.

## What is not proven

- The suites were run on this Windows machine only; macOS, Linux and wasm were not executed in this round.
- `cargo xtask wasm` proves the wasm *build*, not wasm runtime behaviour.
- GPU parity was checked by the existing GPU suite, not re-measured on other adapters.
- The PSD corpus covers the pinned sample set; `PHOTOCRAFT_FULL_SWEEP=1` was not run.
- No test proves that every fork line in craft-libs is exercised; the audit proves none was dropped.
