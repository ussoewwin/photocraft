# The 2026-12-01 merge: index

This set is the record of one round: two upstream repositories merged into this fork, the fork's answers where
the two sides met, the upstream inventory with its measured verification, and the upstream lines that forced
each answer.

## Scope

| repository | upstream range | commits (change commits) | merge commit | repair commits | files the merge touched | files differing from both parents |
|---|---|---|---|---|---|---|
| craft-libs | `f6aeb6b15..a83c3b4e3` | 663 (429) | `32c35f395` | `dbed81e9c`, `20393d2d02c`, `b814b3be02a`, `21e9fd81fc2`, `f3f4b0039ce` | 719 | 18 |
| photocraft | `006b03388..1553cd3c9` | 315 (160) | `9c4bb7238` | `90e06b1af`, `2e67ae4c1`, `52b8efe05`, `3f3999dcc`, `66bcecde0`, `24ad630be`, `5beff9a5d`, `6c094408c`, `fc9736112` | 237 | 21 |

Upstream's own code is **not** reproduced: 978 commits would be a copy of `storytold`'s repositories. The
commits are listed in full in document 03, and upstream is quoted only where it meets the fork, in document 04.

## Releases

| repository | tag | tag object | tag commit | body | page |
|---|---|---|---|---|---|
| craft-libs | `v1.1.7` | `7f5a45e62da` | `e4973ded6d5` | 1,237 B | https://github.com/ussoewwin/craft-libs/releases/tag/v1.1.7 |
| photocraft | `v1.5.0` | `a0d8cccaf` | `bb3b0d184` | 2,177 B | https://github.com/ussoewwin/photocraft/releases/tag/v1.5.0 |

Both bodies were read back from the published release and compared with the local note: identical.

The first cut of this round was numbered `v1.4.10` in error: the release after v1.4.9 is v1.5.0. That tag
and its release were withdrawn on the same day, and the round was re-cut as `v1.5.0` on the same commit
content plus the changelog wording.

| measured | craft-libs | photocraft |
|---|---|---|
| check | `cargo check --workspace --all-targets` exit 0 (7m05s) | `cargo check` exit 0 (2m37s) |
| lints | `clippy --workspace --all-targets -D warnings` exit 0; `fmt --all -- --check` clean; `craft-design-lint` 28/28 | `cargo xtask ci lint` all 9 steps passed |
| workspace suite | 21,690 passed / 0 failed / 67 skipped (1,070.168 s) | 17,025 passed / 1 failed / 96 skipped |
| binaries | library-only repository | `photocraft.exe` 341,177,856 B (window "PhotoCraft"); `photocraft-cli.exe` 137,383,936 B, reports `0.23.1 (dev build, fc9736112)` |

The one failing trial is named and explained in document 03 under `The one failing trial`.

## The documents

| # | document | what it holds |
|---|---|---|
| 01 | [craft-libs, the fork's code](2026-12-01-merge-code-01-craft-libs.md) | the files that differ from both parents, and the repairs |
| 02 | [PhotoCraft, the fork's code](2026-12-01-merge-code-02-photocraft.md) | the same for the application, and the two trials the merge rewrote |
| 03 | [upstream inventory and verification](2026-12-01-merge-code-03-upstream-inventory.md) | both ranges commit by commit, the measured suite numbers, the audit, and what is not proven |
| 04 | [the upstream lines behind each change](2026-12-01-merge-code-04-upstream-code.md) | for each adaptation, the upstream lines with path and line, what they do, and why the fork answered as it did |

## The isolation test

A file in a merge is the fork's own work when its merged content differs from **both** parents. That test,
run over every file the merge touched:

```powershell
git -C <repo> show <merge>^1:<path>   # the fork before the merge
git -C <repo> show <merge>^2:<path>   # upstream
git -C <repo> show <merge>:<path>     # what the merge produced
```

Measured: craft-libs 719 touched -> 18 differ; photocraft 237 touched -> 21 differ. `Cargo.lock` is one of
each, and it regenerates; `Cargo.toml` in photocraft carries the fork's 42 framework pins.

## The merge audit

Every line upstream added in its range must appear in the merged tree, unless it is a move or the fork
replaces it on purpose. Measured over the files upstream changed: craft-libs 11 files hold fewer upstream
lines than upstream does, photocraft 15, and every one of them is a file the fork changed in the same range
(documents 01 and 02 name them). `Cargo.toml` accounts for 42 of photocraft's lines: the framework pins.

## How to re-derive each claim

```powershell
# the commits and their counts
git -C D:\USERFILES\GitHub\craft-libs rev-list --count f6aeb6b15..a83c3b4e3           # 663
git -C D:\USERFILES\GitHub\craft-libs rev-list --count --no-merges f6aeb6b15..a83c3b4e3  # 429
git -C D:\USERFILES\GitHub\photocraft rev-list --count 006b03388..1553cd3c9           # 315
git -C D:\USERFILES\GitHub\photocraft rev-list --count --no-merges 006b03388..1553cd3c9  # 160

# the merge's size
git -C D:\USERFILES\GitHub\craft-libs diff --shortstat 3ca4aacc2 32c35f395
git -C D:\USERFILES\GitHub\photocraft diff --shortstat da2bed0c6 9c4bb7238

# the binaries and their hashes
Get-FileHash D:\USERFILES\GitHub\photocraft\target\release\photocraft.exe -Algorithm SHA256
```

The products' hashes after cleanup: `photocraft.exe` `C03688615803C069`, `photocraft.pdb` `5D30B69E73E9CD2F`,
`photocraft-cli.exe` `F6B7EA1713D8736C`, `photocraft_cli.pdb` `B9C986D6D98978A8`; all four equal the backup
taken before the cleanup.

## Follow-up release: v1.5.1 and craft-libs v1.1.8 (the same day)

The round's first cut left one trial red: `lifecycle_tests::queued_input_is_withdrawn_only_when_the_active_
document_changes`. The cause was upstream's, not the fork's: `injected::withdraw` marked the lane, and
`retarget` cleared the mark before judging it, so a lane whose only waiting step was a key counted as nothing
stale. No reply reached the `AfterInput` waiter and the key stayed in flight. `1a5af8fc097` makes the
withdrawal drop the steps that type into the focus (`Step::types`); a focus move still leaves a key in the
input, and a label-addressed click still survives a withdrawal.

| measured | craft-libs | photocraft |
|---|---|---|
| the fix | `1a5af8fc097` (3 files, +59 / -28) | pin `1a5af8fc097` in 42 `Cargo.toml` lines and 192 lock entries |
| suites | ui-contract + automation **836 passed / 0 failed** | workspace suite **17,038 passed / 0 failed / 96 skipped** (1,519.445 s) |
| release | `v1.1.8`, tag object `d8ab284facf` on `36796837ad8`, body 1,487 B | `v1.5.1`, tag object `6a5fcd839` on `ff9e1e416`, body 1,015 B |

Both bodies were read back from the published release and compared with the local note: identical, draft false.
