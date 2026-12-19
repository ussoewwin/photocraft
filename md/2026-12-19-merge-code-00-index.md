# 2026-12-19 Upstream Merge Code Index (`v1.7.0` / craft-libs `v1.3.5`)

- **PhotoCraft merge this round:** `fc115fd3f8` — upstream `3257bf2425` (`778 files changed, 44237 insertions(+), 8743 deletions(-)`), keeping the fork's code across 66 dual-modified files.
- **Post-merge commits after `fc115fd3f8`:**
  - `fdb08e94cb` pins: sync craft-libs to fd5a6023af after the upstream 3257bf2425 merge (egui 327a96f9)
  - `17762a4833` photocraft: adapt the fork to craft-libs fd5a6023af theme APIs (accent fill, ThemeMenu::of, AppearanceGroup, scoped suite selection)
  - `0dad2e5d5d` docs: regenerate parity-checklist and scorecard after the upstream 3257bf2425 merge
  - `0a120773b2` prefs tests: follow the new AppearanceGroup and ThemeMenu::items layout
  - `bcc879b2e4` prefs test: the theme star test follows the AppearanceGroup list (ArtCraft row, Add/Remove from Favorites)
  - `1424b66bec` menus tests: follow the new ThemeMenu (Light Theme submenu, checked mode radio in Debug)
- **Pinned `craft-libs` revision:** `fd5a6023afd4835b2f5f21682fe72f13279af4a8` (fork main: upstream `0cc3e870ad..5e48e120e9` merged at `06181ffab4`, repairs `854854132a`, `d8ec622597`, `dc99d9fba8`, `2967e6ec5d`, `46820a1b6c`, `b9185b57ab`, `fd5a6023af`).
- **Pinned `egui` / `winit`:** `327a96f97134fe6b677b902a02534d4583043c4c` / `60d49bec0ab21a0f085dd0f89587771d42fdeda4`
- **Upstream scale:** photocraft `faff58fc1d..3257bf2425` = 1,325 commits (794 non-merge); craft-libs `0cc3e870ad..5e48e120e9` = 1,197 commits (887 non-merge).
- **Fork features kept:** `layer.copyToDocument` `cut` / `cut_source` / `prior_src` snapshot rollback, `paint.bucket` `closeGaps`, `LamaCleaner` and `Sam3Select` tools, `JAPANESE_FONT_SAMPLE`, the fork `README.md` (own logo, 74 tools), the Blend mode Select minimum width, the hidden-layer deselect call, and the craft-libs fork rules (Kana sample, Japanese/CJK classification, the withdrawal rule `Step::types()`, the Space release rule `space_release_pending`).

## Documents in This Set

1. [01 — craft-libs pin & cross-repo changes](2026-12-19-merge-code-01-craft-libs.md)
2. [02 — PhotoCraft conflict resolutions & post-merge adaptations](2026-12-19-merge-code-02-photocraft.md)
3. [03 — Upstream range & verification inventory](2026-12-19-merge-code-03-upstream-inventory.md)
4. [04 — Upstream code behind each resolution](2026-12-19-merge-code-04-upstream-code.md)
