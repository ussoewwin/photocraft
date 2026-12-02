# 2026-12-02 fix round: index

This round changed two repositories. No upstream merge was performed. craft-libs received a window-layer fix in three commits; photocraft moved its craft-libs pin to that revision and rebuilt the release.

## Scope and isolation

- craft-libs commits (`v1.1.9..HEAD`):
8063582ffe Changelog: v1.2.0
8a6e380dff Restore OS-resize press release for undecorated windows
054b01a31f Gate window-driven releases on the OS button report
3e3cfa39cd Fix drags ended by a button the OS never reported down
- photocraft commits (`v1.5.2..HEAD`):
0195938d1 Changelog: v1.5.3
319a9b1ff Update craft-libs to 8a6e380dff
24cb9697d Update craft-libs to 054b01a31f
e08ccc611 md: v1.5.2's notes without the defect paragraph
da5c5900f md: craft-libs v1.1.9's notes as rewritten, without the limits section
72cf0cbb1 md: v1.5.2's notes as rewritten, without the limits section
645af8467 md: the release notes of v1.5.2 and craft-libs v1.1.9, as published
- The fork's twelve craft crates were run as one command: 3,902 passed, 0 failed.
- craft-libs full workspace: 21,789 passed, 0 failed, 67 skipped.
- photocraft workspace: 17,007 passed, 0 failed, 103 skipped; the UI package: 5,409 passed, 0 failed, 11 skipped.

## How to re-derive each claim

- `2 files changed, 23 insertions(+), 2 deletions(-)`
- `5 files changed, 637 insertions(+), 139 deletions(-)`
- `git -C <repo> diff <tag>..HEAD -- <path>`
- `git -C <repo> log --oneline <tag>..HEAD`

Documents 01 and 02 carry the diffs verbatim. Document 03 lists the commits and the measured suites. Document 04 quotes the upstream lines the change answers.

## Documents

- [01: craft-libs code](2026-12-02-fix-code-01-craft-libs-code.md)
- [02: photocraft code](2026-12-02-fix-code-02-photocraft-code.md)
- [03: upstream inventory and verification](2026-12-02-fix-code-03-upstream-inventory.md)
- [04: upstream code behind the change](2026-12-02-fix-code-04-upstream-code.md)
