# Merge round 2026-12-09 — index

Scope: the round that merged `upstream/main` into both repositories and produced craft-libs
v1.2.6 and PhotoCraft v1.6.0.

## Merge commits and their parents

| repository | merge commit | first parent | second parent (upstream) | behind at merge |
|---|---|---|---|---|
| craft-libs | `933fb497652d5c7179068aad786a7d3671c353d2` | `cf4fca5ab9` | `ac14ba1ba4` | 333 |
| photocraft | `35409e3102` | `52b01cffbb` | `da0bdc938d` | 1,227 |
| photocraft follow-up | `7ca5180788` | `35409e3102` | `8aabe217ae` | 14 |
| photocraft repair | `8f357d710d` | `7ca5180788` | — | — |

The follow-up merge exists because upstream advanced by 14 commits between the first merge and the
pin refresh. The repair commit adapts three test expectations to craft-libs' new defaults
(document 02).

## Isolation test

The fork's work is kept and upstream's work is adopted. Three mechanical checks:

- The §3.8 audit (merge-base tree comparison) reports `dropped_upstream = 0`, `lost_fork = 0` for
  both merges.
- Seven fork markers are present (`check_photocraft_fork_markers`).
- The suites in document 03 pass on the merged trees.

## How to re-derive each claim

```sh
git -C craft-libs log -1 --format='%H %p' 933fb49765
git log -1 --format='%H %p' 35409e3102
git log -1 --format='%H %p' 7ca5180788

git -C craft-libs diff --shortstat 933fb49765^1 933fb49765
git diff --shortstat 35409e3102^1 35409e3102

grep -c 'ussoewwin/craft-libs' Cargo.toml
```

## Documents

| # | document | content |
|---|---|---|
| 00 | this file | scope, merge commits, isolation test, how to re-derive |
| 01 | [craft-libs: fork code](2026-12-09-merge-code-01-craftlibs.md) | kept resolutions and repairs in craft-libs |
| 02 | [PhotoCraft: fork code](2026-12-09-merge-code-02-photocraft.md) | every kept conflict resolution and repair in PhotoCraft |
| 03 | [upstream inventory and verification](2026-12-09-merge-code-03-inventory.md) | the change commits of both ranges, the measured suites, what is not proven |
| 04 | [upstream code behind each change](2026-12-09-merge-code-04-upstream.md) | the upstream lines that forced each adaptation |

Upstream's code is not reproduced whole. Document 03 lists every change commit; document 04 quotes
upstream only where it intersects the fork.
