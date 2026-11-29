# Merge documentation: the seventh round, 2026-11-29

Two repositories, one round: `craft-libs` took `upstream/main` `07a8c471e` (307 commits over
`19c98d6f5`, merged as `38cd9c4d7`), and `photocraft` took `upstream/main` `e0b1d8ff5` (85 commits over
`4e0f32ad0`, merged as `ba409bd7f`) on top of the framework pin `38cd9c4d7`.

## Scope

- `craft-libs`: the merge, and the repair `c1c3809c2` that moved the units cell's click count onto
  upstream's `cx.core.memory.shown::<T>()` shape and put the changelog's `Unreleased` block above the
  fork's releases.
- `photocraft`: the pin bump to `38cd9c4d7`, the merge, and the repair `020468674` that follows two
  upstream rule changes (documents 02 and 05).

## The isolation test

A file in a merge is the fork's own answer when its merged content differs from **both** parents:
`git show <merge>^1:<path>`, `git show <merge>^2:<path>` and `git show <merge>:<path>` compared by blob
hash. Measured this round:

- craft-libs: 260 files touched by the merge; **17** differ from both parents.
- photocraft: 75 files touched; **6** differ from both parents.

The lists are in documents 01 and 02 with what each answer is.

## Numbers

| | craft-libs | photocraft |
|---|---|---|
| upstream range | 307 commits (161 non-merge) | 85 commits (55 non-merge) |
| lines | +12,961 / -4,518 over 310 files | +4,196 / -139,929 over 276 files |
| conflicts | 2 files, 3 hunks | 0 files |
| merge | `38cd9c4d7` | `ba409bd7f` |
| repair | `c1c3809c2` | `020468674` |
| check | no error, 5 m 33 s | no error, 8 m 26 s |
| suite | **20,797 passed / 0 failed / 67 skipped** | **16,387 passed / 0 failed / 97 skipped** (1,920 s) |
| gates | fmt, clippy, design-lint 28/28 | ci lint 9/9, parity 0, panic hunt 0, test-corpus 1,239 / 746 / 670 |

## The documents

- `01-craft-libs.md` - the merge, the two conflicts, the repair, and the files the merge answered.
- `02-photocraft.md` - the pin bump, the merge, and the two repairs with the upstream rule each follows.
- `03-upstream-inventory.md` - the upstream commits this round took, by subject.
- `04-upstream-code.md` - the upstream lines that forced each answer, with path and line.
- `05-the-two-regressions.md` - the two trials that went red and the measurement that named each cause.
