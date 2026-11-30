# The 2026-11-30 merge: index

This set is the record of one round: two upstream repositories merged into this fork, the fork's answers where
the two sides met, the upstream inventory with its measured verification, and the upstream lines that forced
each answer.

## Scope

| repository | upstream range | commits (change commits) | merge commit | repair commit | files the merge touched | files differing from both parents |
|---|---|---|---|---|---|---|
| craft-libs | `582a88f06..f6aeb6b15` | 61 (45) | `a50d1e53d` | `36ec57161` | 81 | 3 |
| photocraft | `71bc74229..006b03388` | 135 (76) | `3cd1ffbb7` | `dd7241826` | 91 | 10 |

Upstream's own code is **not** reproduced: 196 commits would be a copy of `storytold`'s repositories. The
commits are listed in full in document 03, and upstream is quoted only where it meets the fork, in document 04.

## Follow-up release: v1.4.9 (the same day)

The merge's release v1.4.8 carried the fork's own Quick Selection badge alongside upstream's
`quick_selection_badge`. The duplicate was removed afterwards, in commit `f0583dfe2`, and released as
**v1.4.9** (tag object `b371abfb7` on `2af088752`, body 4,707 characters,
https://github.com/ussoewwin/photocraft/releases/tag/v1.4.9).

| measured | value |
|---|---|
| clippy (`photocraft-ui-egui`, `-D warnings`) | exit 0 |
| `test(quick_selection)` | 12 run, 12 passed, 5,242 skipped |
| workspace suite | 16,725 run, 16,725 passed, 0 failed, 96 skipped (2,223 s) |
| `cargo xtask ci lint` | all 9 steps passed |
| release binaries | `photocraft.exe` 326,372,864 B; `photocraft-cli.exe` 137,140,736 B; both start |

Document 02 records the two files this release touched, under `The v1.4.9 follow-up`.

## The documents

| # | document | what it holds |
|---|---|---|
| 01 | [craft-libs, the fork's code](2026-11-30-merge-code-01-craft-libs.md) | the three files that differ from both parents, and the repair |
| 02 | [PhotoCraft, the fork's code](2026-11-30-merge-code-02-photocraft.md) | the ten such files, and the repair |
| 03 | [upstream inventory and verification](2026-11-30-merge-code-03-upstream-inventory.md) | every change commit of both ranges, the measured suite numbers, and what is not proven |
| 04 | [the upstream lines behind each change](2026-11-30-merge-code-04-upstream-code.md) | for each adaptation, the upstream lines quoted with path and line, what they do, and why the fork answered as it did |

## The isolation test

A file in a merge is the fork's own work when its merged content differs from **both** parents. That test,
run over every file the merge touched, is the only definition used here:

```powershell
git -C <repo> show <merge>^1:<path>   # the fork before the merge
git -C <repo> show <merge>^2:<path>   # upstream
git -C <repo> show <merge>:<path>     # what the merge produced
```

Measured: craft-libs 81 touched -> 3 differ; photocraft 91 touched -> 10 differ. Two of those thirteen are
`Cargo.lock`, which regenerates, and one (`Cargo.toml` in photocraft) is the fork's 41 pins.

## The merge audit

Every line upstream added in its range must appear in the merged tree, unless it is a move or the fork
replaces it on purpose. Measured after the repairs: craft-libs one file (`Cargo.toml`, 43 pin lines),
photocraft zero. Before the repairs the same audit named the two lines that became
`dd7241826`.

## How to re-derive each claim

```powershell
# the commits and their counts
git -C D:\USERFILES\GitHub\craft-libs rev-list --count 582a88f06..f6aeb6b15          # 61
git -C D:\USERFILES\GitHub\craft-libs rev-list --count --no-merges 582a88f06..f6aeb6b15  # 45
git -C D:\USERFILES\GitHub\photocraft rev-list --count 71bc74229..006b03388           # 135
git -C D:\USERFILES\GitHub\photocraft rev-list --count --no-merges 71bc74229..006b03388  # 76

# the merge size, which is the only place a size is taken from
git -C D:\USERFILES\GitHub\craft-libs diff --shortstat a50d1e53d^1 a50d1e53d
git -C D:\USERFILES\GitHub\photocraft diff --shortstat 3cd1ffbb7^1 3cd1ffbb7

# the files this set documents
git -C D:\USERFILES\GitHub\craft-libs diff --name-only a50d1e53d^1 a50d1e53d
git -C D:\USERFILES\GitHub\photocraft diff --name-only 3cd1ffbb7^1 3cd1ffbb7

# the gates
cd D:\USERFILES\GitHub\craft-libs ; cargo nextest run --workspace --no-fail-fast --test-threads 4
cd D:\USERFILES\GitHub\photocraft ; cargo xtask ci lint ; cargo xtask parity
```

## Sizes

| # | file | bytes | lines |
|---|---|---|---|
| 01 | `2026-11-30-merge-code-01-craft-libs.md` | 20,157 B | 416 lines |
| 02 | `2026-11-30-merge-code-02-photocraft.md` | 31,635 B | 646 lines |
| 03 | `2026-11-30-merge-code-03-upstream-inventory.md` | 18,483 B | 261 lines |
| 04 | `2026-11-30-merge-code-04-upstream-code.md` | 20,422 B | 386 lines |

Sizes are measured at generation time with `Get-Item <file> | Select-Object Length` and
`(Get-Content <file> | Measure-Object).Count`.
