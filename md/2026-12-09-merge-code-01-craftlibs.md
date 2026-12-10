# craft-libs: fork code kept in the 2026-12-09 merge

Merge: `933fb497652d5c7179068aad786a7d3671c353d2` (parents `cf4fca5ab9` + `ac14ba1ba4`),
333 upstream commits, 420 files changed, `+15,502 / −1,239`.

## Kept conflict resolutions

**None.** Git resolved every file automatically; the §3.8 audit reports `dropped_upstream = 0` and
`lost_fork = 0`.

Measured, not assumed:

```sh
git -C craft-libs merge-base 933fb49765^1 933fb49765^2
# tree blobs compared for base, first parent, upstream and HEAD:
#   dropped: base != upstream and first parent == HEAD (file exists)
#   lost:    base != first parent and base == HEAD (file exists)
# both lists are empty.
```

The fork's craft-libs additions survive: the `ui-contract` Space activation
(`space_releases`, `batch.space_release_pending`), the font-manager Japanese kana sample and
private-use filter, `Select`'s `.with_space_activation()`, and the audio/atomic/print test
adaptations. Their files were either untouched upstream in this range or merged with both sides'
lines kept.

## Repairs

**None.** No post-merge repair commit was needed in craft-libs: the merged tree passed
`cargo clippy --workspace --all-targets -- -D warnings` and the four suites on the first run
(document 03).

## What this document does not claim

It does not claim that every fork line in craft-libs is covered by a test. It claims that no fork
line was dropped by this merge (the audit) and that the suites in document 03 pass on the merged
tree.
