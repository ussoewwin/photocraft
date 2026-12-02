# 2026-12-02 fix round: commit inventory and verification

## craft-libs (`v1.1.9..HEAD`)

8063582ffe Changelog: v1.2.0
8a6e380dff Restore OS-resize press release for undecorated windows
054b01a31f Gate window-driven releases on the OS button report
3e3cfa39cd Fix drags ended by a button the OS never reported down

## photocraft (`v1.5.2..HEAD`)

0195938d1 Changelog: v1.5.3
319a9b1ff Update craft-libs to 8a6e380dff
24cb9697d Update craft-libs to 054b01a31f
e08ccc611 md: v1.5.2's notes without the defect paragraph
da5c5900f md: craft-libs v1.1.9's notes as rewritten, without the limits section
72cf0cbb1 md: v1.5.2's notes as rewritten, without the limits section
645af8467 md: the release notes of v1.5.2 and craft-libs v1.1.9, as published

Both lists are `git log --oneline`, which names change commits; no upstream merge was performed in this round, so there are no merge commits to list.

## Measured suites

- craft-libs full workspace: 21,789 passed, 0 failed, 67 skipped (483.423 s).
- craft-libs fork's twelve crates: 3,902 passed, 0 failed (192.343 s).
- photocraft workspace: 17,007 passed, 0 failed, 103 skipped (985.288 s).
- photocraft UI package: 5,409 passed, 0 failed, 11 skipped (610.725 s).
- Canvas regressions: 12 passed, 0 failed (27.923 s).

## What these numbers do not prove

A killed GPU process can leave a binary's remaining trials unrun under parallel load; one GPU trial passed on retry in an earlier run of the UI package. The `test` gate step reports 140 tests not run locally because the corpus shards are excluded from a local run.
