# Merge documentation: the sixth round, 2026-11-29

Two repositories, one round: `craft-libs` took `upstream/main` `1abc877a4` (1384 commits over `c7c5e27ae`'s first parent `075cfdc29`, merged as `c7c5e27ae`) and
`photocraft` took `upstream/main` `84263cf4c` (100 commits over `c30e3d397`, merged as `cef38949b`).
A repair commit follows the craft-libs merge: `c3216f029`.

## Scope

- `craft-libs`: the merge, then the repair that removed the duplicated colour types, moved `color-ui`'s
  memory access onto the runtime and kept the print listing's checked form beside upstream's `Clock`.
- `photocraft`: the merge; the framework pin `af4e8181e` arrives with it and its code compiles unchanged.

## The isolation test

A file in a merge is the fork's own answer when its merged content differs from **both** parents:

`git show <merge>^1:<path>`, `git show <merge>^2:<path>` and `git show <merge>:<path>` compared by
blob hash. Measured this round:

- craft-libs: 548 files touched by the merge; **10** differ from both parents.
- photocraft: 117 files touched; **12** differ from both parents, listed in document 02.

Files the fork changed **after** the merge are answers too: craft-libs 3 (`c3216f029`), listed after the merge files in document 01.

## Documents

- [01](2026-11-29-merge-code-01-craft-libs.md) - 13 file sections, each with its role, the diff
  verbatim, one item per hunk and the check that catches a revert.
- [02](2026-11-29-merge-code-02-photocraft.md) - 12 file sections: the files the merge keeps that differ from both
  parents, each with the same four parts.
- [03](2026-11-29-merge-code-03-upstream-inventory.md) - 2 ranges with every non-merge commit listed
  (568 of 1384, 56 of 100), the measured numbers, and what they do not prove.
- [04](2026-11-29-merge-code-04-upstream-code.md) - 3 upstream sites that forced an answer, each
  quoted with its path and line.

## How to re-derive each claim

```text
git -C craft-libs rev-list --count 075cfdc29..1abc877a4            # 1384
git -C craft-libs rev-list --count --no-merges 075cfdc29..1abc877a4 # 568
git -C photocraft rev-list --count c30e3d397..84263cf4c            # 100
git -C photocraft rev-list --count --no-merges c30e3d397..84263cf4c # 56
git -C <repo> diff c7c5e27ae^2 c7c5e27ae -- <path>                  # the diffs below
```

## What is not proven here

- Upstream's own code is not reproduced whole: the ranges above would be a copy of `storytold`'s
  repositories. Document 03 lists every non-merge commit and counts the merges; document 04 quotes
  upstream only where it intersects the fork.
- The suites ran on the working trees the two merge commits record; a run is evidence for the tree it
  ran on, not for later commits.
