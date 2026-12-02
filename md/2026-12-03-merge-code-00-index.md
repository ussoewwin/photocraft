# The 2026-12-03 merge: index

This set records the 2026-12-03 integrated upstream synchronization: `storytold/craft-libs` (`be415e6985..77ade517ec`) and `storytold/photocraft` (`3ad08ee9c..3c0f99d02`) merged into the fork, every fork-specific capability preserved, every post-merge lint/clippy/CMYK adaptation documented, and every verification suite measured green prior to the release build and cleanup.

## Scope

| repository | upstream range | commits (change commits) | merge commit | repair / adaptation commits | files the merge touched | files differing from both parents |
|---|---|---|---|---|---|---|
| craft-libs | `be415e6985..77ade517ec` | 444 (283) | `7befdcb26f` | `466d69537f` | 319 (`+26,321 / -1,532`) | 15 |
| photocraft | `3ad08ee9c..3c0f99d02` | 526 (308) | `b000083fa` | `29a94b6df`, `2f770c0c5`, `cc326bd91` | 373 (`+20,477 / -1,552`) | 27 |

Upstream's own code is not reproduced in full; all 283 + 308 change commits are listed in document 03 and quoted where upstream lines required a fork or test adaptation in document 04.

## Releases

| repository | tag | tag object | tagged commit / code HEAD | body | page |
|---|---|---|---|---|---|
| craft-libs | `v1.2.1` | `b469463bd1` | `7476e472bb` (`466d69537f` code) | 14,744 chars | https://github.com/ussoewwin/craft-libs/releases/tag/v1.2.1 |
| photocraft | `v1.5.4` | tagged after this commit | `cc326bd91` (code) | see release | https://github.com/ussoewwin/photocraft/releases/tag/v1.5.4 |

`craft-libs` `v1.2.1` release body was read back via the GitHub Releases API (`gh release view v1.2.1 -R ussoewwin/craft-libs --json body`) and matched byte-for-byte (`14,744 chars`).

## Measured

| measured | craft-libs (`466d69537f`) | photocraft (`cc326bd91`) |
|---|---|---|
| check / gates | `cargo fmt --check` exit 0 | `photocraft_gates` all 9 steps passed (`1,589.26s`) |
| clippy | `cargo clippy --workspace --all-targets -- -D warnings` exit 0 (`17.2s`) | `cargo clippy --workspace --all-targets -- -D warnings` exit 0 |
| design-lint / fork pack | `craft-design-lint` **28 passed / 0 failed** (`104.04s`); 14 fork crates + `craft-pages`: **4,632 + 129 passed / 0 failed** (`468.27s`) | targeted suite (`29a94b6df`): **3,752 + 136 passed / 0 failed** (`1,575.28s`) |
| workspace suite | **22,340 passed (7 slow) / 0 failed / 62 skipped** (`2,124.57s`) | **17,631 passed (5 slow) / 0 failed / 103 skipped** (`2,396.19s`) |
| panic_hunt / test-corpus | — | `panic_hunt` **8 passed / 0 failed** (`46.28s`); `test-corpus` **2,986 passed / 0 failed / 21 ignored** (`2,779.15s`) |
| binaries | library-only repository | `photocraft.exe` `312,531,968 B` (`3D6C3BD2B9DD8678`), `photocraft-cli.exe` `140,388,352 B` (`FAA43E2A46D7C063`), `photocraft-cli 0.23.1 (dev build, cc326bd91)`, 15s GUI smoke `EXITED: 0` |
| cleanup (§7) | `25.02 GB -> 0.0 GB` | `71.83 GB -> 0.74 GB`, D: `291.38 GB -> 369.67 GB` (`+78.29 GB`), 4/4 backups match, 0 leftovers |

## The documents

| # | document | what it holds |
|---|---|---|
| 01 | [craft-libs, the fork's code](2026-12-03-merge-code-01-craft-libs.md) | conflict `input.rs`, repair `466d69537f`, all 15 kept files, 4-statement hunks |
| 02 | [PhotoCraft, the fork's code](2026-12-03-merge-code-02-photocraft.md) | conflicts `Cargo.toml`/`Cargo.lock`/`fonts.rs`, repairs `29a94b6df`/`2f770c0c5`/`cc326bd91`, all 27 kept files, 4-statement hunks |
| 03 | [upstream inventory and verification](2026-12-03-merge-code-03-upstream-inventory.md) | 283 craft-libs + 308 photocraft change commits, verification counts, scope limits |
| 04 | [upstream code behind each change](2026-12-03-merge-code-04-upstream-code.md) | exact upstream lines with path and line number behind each conflict and adaptation |

## Product verification hashes (post-cleanup)

| file | size (bytes) | sha256 prefix | backup match |
|---|---|---|---|
| `photocraft.exe` | 312,531,968 | `3D6C3BD2B9DD8678` | equal |
| `photocraft.pdb` | 22,843,392 | `FCBC243E200BDE99` | equal |
| `photocraft-cli.exe` | 140,388,352 | `FAA43E2A46D7C063` | equal |
| `photocraft_cli.pdb` | 11,374,592 | `9FFD0AE9C8C10D61` | equal |
