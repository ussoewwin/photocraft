# 2026-12-05 v1.5.6 `craft-libs` Sync

Upstream `craft-libs` moved on while the fork was being verified, so this round starts from the
fork's `adcd6b76c1` and merges the current upstream `d056a1a1f9` again.

## Merge

| Item | Value |
|---|---|
| Fork base | `adcd6b76c1e65872f0e8d67035d3e801f3c3039b` |
| Upstream tip | `d056a1a1f9` |
| Upstream commits merged | 21 |
| Merge result | `bd781e62f8169adc246e1435bd191f60b6f0de2f` |
| Shortstat | 17 files changed, 616 insertions(+), 88 deletions(-) |
| Conflicts | 0 (clean merge) |
| Mechanical two-sided audit | `dropped_upstream=0`, `lost_fork=0` |
| Behind upstream | 0 |

The merge tool (`craft_libs_merge`) also invalidated the four `craft-libs` entries in
`round-ledger.json`, so the suites below were run again from scratch rather than reused.

## Fetching the new revision

`cargo` could not fetch `bd781e62f8` over the network (`spurious network error ... code=Eof (-20)`),
so the revision was injected into cargo's own git database from the local clone before the build:

```
git -C %LOCALAPPDATA%\.cargo\git\db\craft-libs-e64fef143d78bbd2 fetch D:\USERFILES\GitHub\craft-libs main
```

That is what made `cargo metadata` and the whole workspace build possible again.

## Suite Results

| Suite | Result | Time |
|---|---|---|
| `craftlibs_design_lint` | `28 passed`, 0 failed | `47.27s` |
| `craftlibs_fork_tests` | `4836 passed`, 0 failed | `551.82s` |
| `craftlibs_clippy` | exit 0, `129 passed` | `96.63s` |
| `craftlibs_workspace_tests` | `22860 passed (5 slow), 63 skipped`, 0 failed | `1770.98s` |
| Job total | exit 0 | `2467.49s` |

## Consequence for `photocraft`

All 44 `craft-libs` references in `photocraft/Cargo.toml` were moved to
`ussoewwin/craft-libs` at `bd781e62f8`, and `Cargo.lock` was regenerated
(`97 ussoewwin/craft-libs` package entries). The two `storytold/craft-libs` entries that remain in
the lock (`craft-ipp`, `craft-pcraft-format` at `69c746e9`) are the sibling references inside
`craft-libs` itself and cannot be repointed from this repository.
