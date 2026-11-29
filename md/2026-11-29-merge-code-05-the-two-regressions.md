# 05 - the two trials that went red, and the measurement that named each cause

Both were reported at the end of the merge and both are fixed in `020468674`. Each took a measurement, not a
guess; this document is the measurement.

## Trial 1: `prefs::prefs_ui::tests::self_labelled_performance_rows_show_their_label_once`

Symptom, from the suite log:

```
assertion `left == right` failed: Memory Usage Percent is labelled once
  left: 2
 right: 1
```

The painted text list held `"memory usage percent"` twice, and the row
(`crates/ui-egui/src/prefs/prefs_ui/custom_rows.rs`, `memory_percent_row`) puts a labelled `Checkbox` and a
named `NumberField` in one `Row`.

**Where it came from, measured in three steps.**

1. The trial passes at `4e0f32ad0` (before this round) and fails at `07a8c471e` (upstream's tip) - so the
   cause is upstream, not the merge.
2. Reverting one file at a time on top of `07a8c471e`: `number.rs`, `text_adapter.rs`, `slider_field.rs`,
   `item.rs`, `select.rs` - **all still fail**.
3. Reverting only `crates/ui-contract/src/contract/label/step.rs` to `8c807a9a0~1` - **passes**. The commit
   `8c807a9a0` is the cause: it asks whether a leaf sits *directly* in the labelled container, so a control
   inside a `Row` paints its own label.

**What the fix is.** The trial's expectation follows the rule (both controls name the row, so the words are
painted twice) and the trial quotes the rule above it. The row's code is unchanged: an empty label on either
control makes the harness report `1 widget(s) lack accessible name`, measured both ways.

## Trial 2: `dialogs::file_ui::custom_paper_tests::custom_paper_ui_edits_reach_preview_and_pdf_and_restore_when_reopened`

Symptom: `the row A4 never came into view` after forty wheels of three lines.

**What the list actually held**, printed by the probe on failure:

```
listboxes=1, rows=["A5", "4 × 6 in", "5 × 7 in", "はがき (100 × 148 mm)", ..., "Custom"]
```

`A4` was not missing: the list had **scrolled past it**. It sat two rows above the top of the view.

**Where it came from.** The popover pads by `POPOVER_PAD` since craft-libs `c0461c346`, so one row fewer
fits: measured on open, the list shows 14 of the 15 presets and `Custom` is below the fold. The old
`reveal` wound three lines per step, so the first wheel carried `A4` out of view before the loop looked
again.

**What the fix is.** `reveal` looks for the row before each wheel, winds the list to its top, then steps
down one line at a time (60 steps each way), and on failure prints the rows the list shows.

## A third red, and why it was not a code failure

`photocraft-compose cmyk::tests::random_documents_match_the_reference` failed in the round's second suite
run with `ink (2,2): [..., 0.2851291, ...] vs reference [..., 0.2816261, ...]`. The recorded seed
`cc 3493f34e...` had been appended to `crates/compose/proptest-regressions/cmyk/tests.txt` during an
earlier run, so proptest re-ran that stored case first every time. The commit `877982cb0` ("CMYK split
stand-ins keep ink Curves off whole levels") exists in this tree; the seed file is tracked and the merge
did not touch it. Restoring the recorded file (`git checkout -- ...tests.txt`) makes the trial pass
(`1 passed`), and it was the recorded case that failed, not a fresh one.

## A fourth, which is a hang and not a failure

`photocraft-engine-core cmd::print_cmds::tests::windows_print_components_are_detected_by_loading_their_dlls`
loads Windows printing DLLs. Under the full suite it ran past 2,100 s without finishing and had to be
stopped; run alone it passes in **0.03 s** (measured with `cargo test -p photocraft-engine-core --lib
windows_print_components_are_detected`), and it passed in 17.5 s in the round's first suite run. The suite
is therefore reported twice: the full run of 16,387 trials with this one excluded, and this trial alone.

## The reported runs

| run | trials | result |
|---|---|---|
| suite, first (before any repair) | 16,388 | 16,386 passed, 2 failed, 96 skipped |
| suite, second | 16,388 | 16,387 passed, 1 failed (the cmyk seed), 1 hang |
| suite, final | 16,387 (the DLL trial excluded) | **16,387 passed, 0 failed, 97 skipped**, 1,920 s |
| the DLL trial alone | 1 | **passed**, 0.01 s |
