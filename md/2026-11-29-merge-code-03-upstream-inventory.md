# 03 - the upstream commits this round took

## craft-libs: `19c98d6f5..07a8c471e`, 307 commits (161 non-merge)

The subjects below are the non-merge commits, newest first, as `git log --no-merges --oneline` gives them.
The count is the measurement; the selection below is every tenth subject, so the shape is visible without
repeating the whole list.

```
787a7a0f9 fix(ui): keep rail scrolling above the footer in short windows
5624c0668 exr: test that multiView keeps its declared order, right view first
eab6f0c9d Wheel: an armed control is disarmed by any leave within the pass
8b337596d Shortcut chips go back to one keycap per key; the add button still follows the chips of every row
26bd112e3 part_layout trials: drop an unused import and an explicit deref (clippy)
9990ecb98 docs: regenerate contract-api.md
1ac076647 menu tests: the wider-pane trial records why neither dialog stacks the pane's columns
6c46de123 test(mpegts): read across large PES boundaries
e7fd8f4da Cover accepted small box dimensions
c370647bb contract-api.md: regenerate with the gallery's default features (a --no-default-features build drops MeasureCx::in_row from the catalog)
c9f6810cc fix(ical): reject whitespace inside the date in when::parse
cecd0b9ca ui-panels: the tool rail replays its grid with tips set and reads each tool's command once
063b7295e ui: a wrapping spread row on one line keeps to its container's wrap width
7892ab131 ui-contract: a disabled text part also disables its owner's node for routed requests
e7aef774b ui-contract: preserve TrueType hinting in embedded Inter subsets (#3261)
c58f543f1 image-codecs: zero TIFF buffers in pieces of at least 1 MiB
073ab1fab font-manager: the footer test checks the whole glyph grid ends above the footer
```

## photocraft: `4e0f32ad0..e0b1d8ff5`, 85 commits (55 non-merge)

```
268e39222 New Document: Don't Color Manage in the Color Profile list (#14032)
b2006754b Photomerge: reach the snapshots through DocState's accessors on main
1f2daa59b Contact Sheet II: keep the size unrounded when Units changes
dd027048b Contact Sheet II: Width and Height refuse values out of their bounds from automation
21dc3a704 Contact Sheet II: open with the values of the last OK
d8f55f092 Contact Sheet II Load…: take the file's units before its size
759f088de fix(engine): expose a command's job-conflict reason (#13886)
3efe4a26b Apply hosted formatting for the brush regression
1cbd6afd3 fix(engine-core): Ungroup Layers selects every former child, topmost active
f02415a24 feat(ui): layout icons on the first ten Window > Arrange entries (#16889)
7e907e44d Frame tool: draw the "#" sides caption and keep "Sides" as its name (#13922)
```

## The two rule changes this fork had to answer

| upstream commit | what it changed | what the fork did |
|---|---|---|
| craft-libs `8c807a9a0` | a control in a row inside a labelled field paints its own label (`contract/label/step.rs`, `named_directly`) | the memory row's trial now expects the two words twice (document 02) |
| craft-libs `c0461c346` | a popover pads by `POPOVER_PAD`, so one menu row fewer fits | `reveal` looks before each wheel, winds to the top, then steps down one line (document 02) |
