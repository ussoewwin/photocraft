# Merge documentation: the seventh round, 2026-11-29

Two repositories, one round: `craft-libs` took `upstream/main` `07a8c471e` (307 commits over
`19c98d6f5`, merged as `38cd9c4d7`), and `photocraft` took `upstream/main` `e0b1d8ff5` (85 commits over
`4e0f32ad0`, merged as `ba409bd7f`) on top of the framework pin `38cd9c4d7`.

## Scope

- `craft-libs`: the merge, and the repair `54f86174b` that removed the unused import the merge left in the
  units cell and opened the changelog at `v1.1.4`.
- `photocraft`: the pin bump to `38cd9c4d7` (`88dee52c4`), the merge, and the repair `020468674` that follows
  two upstream rule changes (documents 02 and 05).

## The isolation test

A file in a merge is the fork's own answer when its merged content differs from **both** parents:

```powershell
git -C <repo> diff --name-only <merge>^1 <merge>          # the paths the merge changed
git -C <repo> show <merge>^1:<path>                       # the fork, before the merge
git -C <repo> show <merge>^2:<path>                       # upstream
git -C <repo> show <merge>:<path>                         # what the merge produced
```

Measured this round, with the comparison done on the blobs themselves:

- craft-libs: 260 files changed by the merge; **14** differ from both parents.
- photocraft: 75 files changed; **6** differ from both parents.

The lists are in documents 01 and 02, each file with its role, the diff verbatim, one item per hunk, and the
check that catches a revert.

## Numbers

| | craft-libs | photocraft |
|---|---|---|
| upstream range | 307 commits (161 non-merge) | 85 commits (55 non-merge) |
| lines the merge brought in | +12,742 / -1,274 over 260 files | +3,877 / -110 over 75 files |
| conflicts | 2 files, 3 hunks | 0 files |
| merge | `38cd9c4d7` | `ba409bd7f` |
| repair | `54f86174b` | `020468674` |
| check | no error, 5 m 33 s | no error, 8 m 26 s |
| suite | **20,797 passed / 0 failed / 67 skipped** (1,240 s) | **16,387 passed / 0 failed / 97 skipped** (1,920 s) |
| gates | fmt, clippy, design-lint 28/28 | ci lint 9/9, parity 0, panic hunt 0, test-corpus 1,239 / 746 / 670 |

Two figures in the first cut of these documents were not measured and are corrected here: the merge line
counts (craft-libs was written as 310 files / +12,961 / -4,518, photocraft as 276 files / +4,196 / -139,929),
the isolation count for craft-libs (written as 17), and the craft-libs repair's sha (written as `c1c3809c2`,
an object that is not an ancestor of this history; the commit is `54f86174b`).

## The documents

- `01-craft-libs.md` - the craft-libs merge: every file that differs from both parents, with its code.
- `02-photocraft.md` - the pin bump, the merge, and the repair, with the code of each answer.
- `03-upstream-inventory.md` - the upstream commits this round took, by subject.
- `04-upstream-code.md` - the upstream lines that forced each answer, with path and line.
- `05-the-two-regressions.md` - the two trials that went red and the measurement that named each cause.
