# Upstream inventory and verification

Both ranges, every commit, and every measurement taken on this round. The commits are listed in full
because the claim "nothing upstream added was lost" has to be checkable, commit by commit.

## craft-libs

`f6aeb6b15..a83c3b4e3`: 663 commits, 429 of them non-merge, merged as `32c35f395`.

| commit | date | subject |
|---|---|---|
| `5168e85e085` | 2026-11-14 | craft-pdf: Document::decoding_view is public |
| `799e53c5936` | 2026-11-20 | hayro-interpret: a soft mask set outside a form draws that form |
| `b7b02ef2cdd` | 2026-11-20 | hayro-interpret: American spelling in the self-draw test helper's comment |
| `601fd975e5c` | 2026-11-25 | Text fields: an input method's delete-surrounding edits apply |
| `187da17ba0a` | 2026-11-25 | ui-panels: a footer bar too narrow for its buttons or actions continues them on a new line inside it |
| `d66428fdccf` | 2026-11-25 | ui-panels: a footer bar's leading controls narrow before its end group wraps |
| `41d4c716184` | 2026-11-25 | Merge origin/next |
| `2b89315d225` | 2026-11-24 | Text fields: a click in the room around the text places the caret |
| `42fc12526f1` | 2026-11-25 | Text fields: the click-back steps after egui's text edit move into their own function |
| `892a55b3eea` | 2026-11-25 | SurroundingUnit: a character range wider than the text around the caret covers what there is |
| `860096cf461` | 2026-11-25 | Merge remote-tracking branch 'origin/next' into rv-3529 |
| `8f5fc1137d5` | 2026-11-25 | ui-panels: a footer bar's two action groups wrap onto their own lines and a focused member keeps the focus |
| `4b700f2cd3e` | 2026-11-25 | Merge next into fix/footer-bar-wraps |
| `df0cbae093e` | 2026-11-25 | Merge remote-tracking branch 'origin/main' into rv-3529 |
| `be4474df6f4` | 2026-11-25 | Text fields: a delete before marked text moves the caret it leaves behind |
| `c3e57a3c264` | 2026-11-25 | ui-panels: a footer bar decides in the same pass whether its end group wraps |
| `ea5afcf3785` | 2026-11-25 | Merge next into fix/footer-bar-wraps |
| `c8a6cd3691c` | 2026-11-25 | Merge main into fix/hayro-softmask-self-draw |
| `d9ad04273a1` | 2026-11-25 | Merge main into fix/hayro-softmask-self-draw |
| `65b8f28b220` | 2026-11-26 | Merge craft-libs main dc2cb42b15 into the branch |
| `bd108a0fda0` | 2026-11-26 | Merge craft-libs main dc2cb42b15 into the branch |
| `e04db345243` | 2026-11-26 | craft-mesh-ops: tangents stay finite and split vertices with different frames |
| `d35db7a6e53` | 2026-11-26 | Contract stubs: craft-host craft-theme craft-behavior craft-settings craft-svg craft-platform craft-web-host |
| `66c1d877f01` | 2026-11-26 | Contract stubs: stages 2-5 (craft-ui-contract; craft-ui-widgets craft-ui-panels; craft-ui-shell craft-ui-canvas craft-ui-patterns; craft-color-ui craft-draw craft-timeline craft-browse craft-menu craft-automation) |
| `5db1d1f2f27` | 2026-11-26 | Contract stubs: craft-text craft-pages craft-review craft |
| `481412bed71` | 2026-11-26 | Merge next into fix/footer-bar-wraps |
| `34ccb43213e` | 2026-11-26 | ui-panels: place footer groups below leading controls when needed |
| `048c43f800d` | 2026-11-26 | Contract stubs: stage refresh-fw () |
| `f9366867f91` | 2026-11-26 | Merge craft-libs main (lint fix #3634); merge only, no code changes |
| `cdfd6b8b532` | 2026-11-26 | Merge craft-libs main (lint fix #3634); merge only, no code changes |
| `6246aef736e` | 2026-11-26 | Contract stubs: stage p4-fw () |
| `0787e223c2c` | 2026-11-26 | Contract stubs: stage p4b-fw () |
| `8e042319f53` | 2026-11-26 | Contract stubs: stage p4c-fw () |
| `2ddb295f897` | 2026-11-26 | Text fields: a Shift-click in the room around the text keeps the anchor |
| `07ae0921b72` | 2026-11-26 | Text fields: a delete moves both selection endpoints through the deleted range |
| `b2e7b612cbf` | 2026-11-26 | Text fields: a delete moves the selection through the two stretches it removes |
| `a371b8bf3b5` | 2026-11-26 | shell-w1: net change of 3 commits |
| `7bcf5d40806` | 2026-11-26 | shell-w2: net change of 3 commits |
| `692139a47e7` | 2026-11-26 | show-w1: net change of 2 commits |
| `89cdff6caa9` | 2026-11-26 | canvas-w2: net change of 3 commits |
| `1cd17760f57` | 2026-11-26 | owed by canvas-w1: register the zoom_scheme trial module |
| `ceaf497316d` | 2026-11-26 | Merge main into fix/mesh-ops-tangents |
| `2dd1d6c20d8` | 2026-11-26 | owed by dialogs-w1: stub contract::text::drafts_parse (dl.F7) |
| `8f1e57456b5` | 2026-11-26 | pilot compile: make transform_box::hit_trials pub(crate) so registry! reaches its trial |
| `08c1bfe41de` | 2026-11-26 | pilot-run-3: cargo fmt |
| `db23db7c2b0` | 2026-11-26 | owed by widgets-w2: wg.F3 one_line_chars keeps the base ten characters |
| `8b7a0d42152` | 2026-11-26 | pilot: regenerate the craft facade features table (UPDATE_FACADE=1) |
| `06277ad9fbd` | 2026-11-26 | red-pilot-fw-1: fix three pilot framework trials |
| `fdd1ae99faf` | 2026-11-26 | Merge branch 'port/deckcraft/red/red-pilot-fw-1' into port/deckcraft/area/pilot |
| `9df3db216bc` | 2026-11-26 | pilot: the chain trial takes Hebrew from craft-fonts (q292) |
| `2b105702b8c` | 2026-11-26 | red-pilot-fw-2: the File view takes plain Escape as the routed Cancel intent |
| `d6196f9e5b4` | 2026-11-26 | Merge branch 'port/deckcraft/red/red-pilot-fw-2' into port/deckcraft/area/pilot |
| `459a3dba576` | 2026-11-26 | red-pilot-gallery-1: the File view rail keeps the side-menu width; long labels ellipsize |
| `049a284ce4f` | 2026-11-26 | Merge branch 'port/deckcraft/red/red-pilot-gallery-1' into port/deckcraft/area/pilot |
| `5bbddb458d9` | 2026-11-26 | Preserve tangent frames around collapsed mesh faces |
| `20a7c6d6084` | 2026-11-26 | Preserve tangent frames across fallback regions |
| `c1ff1dbd409` | 2026-11-26 | Merge main into fix/mesh-ops-tangents |
| `192c7ebd0b3` | 2026-11-26 | Clarify tangent fallback range limits |
| `03ba4ae515b` | 2026-11-27 | canvas-w3: net change of 3 commits |
| `ec34872a36e` | 2026-11-27 | canvas-w1: net change of 3 commits |
| `7e5960cf9c3` | 2026-11-27 | canvas-w4: net change of 4 commits |
| `804ef886d28` | 2026-11-27 | dialogs-w1: net change of 2 commits |
| `cd10d14e59b` | 2026-11-27 | dialogs-w2: net change of 2 commits |
| `e362defade4` | 2026-11-27 | canvas-w5: net change of 2 commits |
| `e6dbf86f8f5` | 2026-11-27 | dialogs-w3: net change of 5 commits |
| `de128d5831e` | 2026-11-27 | panels-w3: net change of 3 commits |
| `3d95ee04cce` | 2026-11-27 | ribbon-w2: net change of 3 commits |
| `b12d6b17d92` | 2026-11-27 | panels-w2: net change of 2 commits |
| `aadc602c49e` | 2026-11-27 | platform-w1: net change of 2 commits |
| `1a8d771ea09` | 2026-11-27 | panels-w1: net change of 2 commits |
| `af9d0b795f6` | 2026-11-27 | ribbon-w1: net change of 3 commits |
| `447dae2012f` | 2026-11-27 | platform-w2: net change of 2 commits |
| `6934082b3d0` | 2026-11-27 | show-w2: net change of 4 commits |
| `a4adbb46e44` | 2026-11-27 | widgets-w1: net change of 2 commits |
| `771b159ccee` | 2026-11-27 | show-w3: net change of 3 commits |
| `614f3ca2b97` | 2026-11-27 | widgets-w3: net change of 2 commits |
| `1cdb4655600` | 2026-11-27 | widgets-w2: net change of 3 commits |
| `021b5c04a37` | 2026-11-27 | canvas-w9: net change of 3 commits |
| `51b2d868fd2` | 2026-11-27 | shell-w11: net change of 3 commits |
| `335e2664a7d` | 2026-11-27 | shell-w7: net change of 3 commits |
| `f61c9c3dd38` | 2026-11-27 | shell-w2: review fixes (review-2) |
| `63852be4d13` | 2026-11-27 | shell-w2: review fixes (review-4) |
| `f138cfbf342` | 2026-11-27 | shell-w2: review fixes (review-3) |
| `e1710d8bd3b` | 2026-11-27 | owed by panels-w12 and dialogs-w17: stubs the framework batch calls |
| `83d73d039d1` | 2026-11-27 | framework batch compile: make primitives::flag_mark pub(crate) so registry! reaches its trials |
| `90c1bacc79d` | 2026-11-27 | framework batch compile: flag_mark::trials pub(crate) for registry! |
| `0f7a678b1ab` | 2026-11-27 | framework batch compile: lead fixes for rustc-only slips |
| `662673018b9` | 2026-11-27 | framework batch: cargo fmt |
| `bd264e5b47e` | 2026-11-27 | framework batch: regenerate the craft facade features table (UPDATE_FACADE=1) |
| `f7a7c736cce` | 2026-11-27 | red-fw-1: framework batch trial fixes |
| `efa3c8758ca` | 2026-11-27 | red-fw-3: framework batch trial fixes |
| `7f57d330639` | 2026-11-27 | red-fw-1b: q309 nesting relation; DockRoot mounts as the central pane so a nested area fills |
| `98664589dd4` | 2026-11-27 | red-fw-2: framework batch trial fixes (numeric-only targeted Increment/Decrement, stories, ribbon chevrons) |
| `9db7c4757a8` | 2026-11-27 | Merge branch 'port/deckcraft/red/red-fw-1' into port/deckcraft/area/framework |
| `05ee7463e1f` | 2026-11-27 | Merge branch 'port/deckcraft/red/red-fw-2' into port/deckcraft/area/framework |
| `f43f30daed9` | 2026-11-27 | Merge branch 'port/deckcraft/red/red-fw-3' into port/deckcraft/area/framework |
| `73383c09a7d` | 2026-11-27 | red-fw-2c: help search trial finds the result by its HelpEntry label (q311 A) |
| `bc81d34dc58` | 2026-11-27 | Merge branch 'port/deckcraft/red/red-fw-2b' into port/deckcraft/area/framework |
| `f2e3439ccd4` | 2026-11-27 | red-fw-gallery: SpellingMarks stories use the framework's text layout; TextEditor story on the panel surface |
| `50cd4edf1d9` | 2026-11-27 | Merge branch 'port/deckcraft/red/red-fw-gallery' into port/deckcraft/area/framework |
| `2e393f7d70a` | 2026-11-27 | red-fw-gallery-2: RangeSlider span story shows its axis and readout (q312 A) |
| `3381167c2ab` | 2026-11-27 | Merge branch 'port/deckcraft/red/red-fw-gallery-2' into port/deckcraft/area/framework |
| `e1657548b7b` | 2026-11-27 | platform-w1 follow-up: ControlOptions::take_flag reads the control-token flags (q314) |
| `9b2438f5e01` | 2026-11-27 | Merge branch 'port/deckcraft/fix/platform-w1-take-flag' into port/deckcraft/area/framework |
| `a84275d0d4b` | 2026-11-27 | WIP fw-app-1: partial framework follow-ups (Codex stopped: usage limit / killed); not reviewed, not merged |
| `8605387a1af` | 2026-11-27 | WIP fw-app-3: partial framework follow-ups (Codex stopped: usage limit / killed); not reviewed, not merged |
| `97285bdddd1` | 2026-11-27 | WIP fw-app-2: partial framework follow-ups (Codex stopped: usage limit / killed); not reviewed, not merged |
| `f6ae74bf483` | 2026-11-27 | A grid's max_rows counts whole visual rows, each as tall as its tallest tile, and min_rows still pads rows it does not lay out |
| `fbdcc6b07ec` | 2026-11-27 | Complete the independent SplitButton menu and the shared over-picture surface |
| `48db5210060` | 2026-11-27 | A wide glyph tile reads in its sample's own direction and names its face |
| `f0cf66390ca` | 2026-11-27 | Drop the resolved PageSpec::resettable assumption markers |
| `ab70f251771` | 2026-11-27 | A container measured from a context and an env sizes from its content, as measure_in does: the entry's Ui is no sizing pass, where a filling container takes the whole room |
| `487e3ed114d` | 2026-11-27 | Merge branch 'port/deckcraft/fix/fw-app-1' into port/deckcraft/area/framework |
| `1da9ab4e591` | 2026-11-27 | Merge branch 'port/deckcraft/fix/fw-app-2' into port/deckcraft/area/framework |
| `5af9888f62c` | 2026-11-27 | Merge branch 'port/deckcraft/fix/fw-app-3' into port/deckcraft/area/framework |
| `7632e28b851` | 2026-11-27 | dialogs-w9: net change of 2 commits |
| `0dc0a30a96d` | 2026-11-27 | dialogs-w17: net change of 2 commits |
| `213a20a5f94` | 2026-11-27 | panels-w7: net change of 2 commits |
| `360ab76e724` | 2026-11-27 | panels-w5: net change of 1 commits |
| `e2dcc5fd5a1` | 2026-11-27 | panels-w4: net change of 2 commits |
| `26abdd2b66b` | 2026-11-27 | dialogs-w18: net change of 3 commits |
| `29c984eb9a6` | 2026-11-27 | panels-w12: net change of 2 commits |
| `0cc12758384` | 2026-11-27 | Merge branch 'port/deckcraft/area/app-fw' into port/deckcraft/area/framework |
| `eb8209c3444` | 2026-11-27 | ListRow declares Role::None among its alternative roles |
| `6aded003af6` | 2026-11-27 | host: an answered browser save counts as a write in ScriptedFiles::written |
| `1a55a2f92c2` | 2026-11-27 | focus: a dialog's first-field focus passes over read-only text |
| `cbbfa814d4b` | 2026-11-27 | keys: a focused canvas's untaken Enter reaches the window's intents, as its Escape does |
| `3c6e6a53bd5` | 2026-11-27 | canvas: the zoom-modifier wheel zooms with Zoom with Trackpad Pinch off; only the pinch is refused |
| `15d5b8e194d` | 2026-11-27 | cargo fmt |
| `132843e3fec` | 2026-11-27 | text editor: the host may take Tab, word and paragraph stops, word deletes and Copy's HTML |
| `6151c0add8c` | 2026-11-27 | cargo fmt |
| `b71124daf6f` | 2026-11-28 | collections: a toggle cell is one access node, the item's own |
| `25a6fd365bb` | 2026-11-28 | text editor: the canvas editor keeps Shift+Tab only for a host with its own Tab |
| `dd5c8337992` | 2026-11-28 | Command board: declared edits reach the instance around the focus; a window layer can take unfocused keys |
| `dcaf059a06e` | 2026-11-28 | cargo fmt |
| `fa234114b52` | 2026-11-28 | list rows: a thumbnail slot is sized from its picture's aspect plus the frame, so a custom-ratio picture keeps its ratio inside the frame |
| `34ee5771e55` | 2026-11-28 | collections: Enter on a disabled lead is no activation, so the popup or menu the collection is in stays open |
| `f4e89d15d50` | 2026-11-28 | text editor trial: Shift+Tab leaves the canvas editor for a second editor beside it |
| `1b3ebaae060` | 2026-11-28 | Merge branch 'port/deckcraft/red/fw-r8' into port/deckcraft/area/framework |
| `8868c704c23` | 2026-11-28 | key stage: a stop may keep plain Tab and let Shift+Tab move the focus out (KeyUse::shift_tab_leaves); the canvas text editor of a host without Tab keys does |
| `8395cdf73f0` | 2026-11-28 | ruler: a double press that drags a stop moves it and asks for no Tabs dialog; only a released double click does |
| `6552b638127` | 2026-11-28 | preferences window: a nested dialog takes clicks while it is open; only the page and Cancel wait for it |
| `d35666a71cb` | 2026-11-27 | image-codecs: the XMP decoy check reads the result instead of the time |
| `f8a2a68db71` | 2026-11-28 | list rows: drop the placement module's unused imports |
| `df338235c06` | 2026-11-28 | Merge branch 'port/deckcraft/red/fw-r9-1' into port/deckcraft/area/framework |
| `6c66cae2362` | 2026-11-28 | Merge branch 'port/deckcraft/red/fw-r9-2' into port/deckcraft/area/framework |
| `df3405c3e1a` | 2026-11-28 | layers: an anchored layer keeps its anchor floor when a real pass places it, so an empty result stays as wide as its opener and the rows that come back get that width |
| `e605059dd23` | 2026-11-28 | window host: a wake from another thread leaves the pass state alone |
| `c3f9a32cb4c` | 2026-11-28 | edge panes: the grip takes the edge it shares with the centre |
| `b1b182c2876` | 2026-11-28 | collections: an empty list sized from its content takes its empty text's width |
| `73ac0edbaab` | 2026-11-28 | preferences trials: format the nested dialog trial |
| `ddcd8677085` | 2026-11-28 | Merge branch 'port/deckcraft/red/fw-r10-1' into port/deckcraft/area/framework |
| `4ca579a6387` | 2026-11-28 | Merge branch 'port/deckcraft/red/fw-r10-2' into port/deckcraft/area/framework |
| `a787c30e93d` | 2026-11-28 | icon picker: an opt-in natural height for a picker shown in a scrolling body |
| `7cbba1e3589` | 2026-11-28 | ribbon: a card body stands a margin in from the region's edges, the row padded inside it |
| `1ea150b08e9` | 2026-11-28 | ribbon: a card body takes the surface radius, as a card inset on the window surface does |
| `90912a72007` | 2026-11-28 | about: a centred column layout, as an app's own About shows it |
| `c97d5d645ab` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-2' into port/deckcraft/area/framework |
| `fa59fa863b2` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-3' into port/deckcraft/area/framework |
| `c95d31e08b8` | 2026-11-28 | automation: ui.move to a labelled node and ui.drag; table: CellGrid takes the natural height |
| `0e79a632fef` | 2026-11-28 | Merge main into fix/footer-bar-wraps |
| `d64796530f0` | 2026-11-28 | injected input: a target change withdraws only what is aimed at a point |
| `2fbb352066b` | 2026-11-28 | windows: a viewport mount can open its own window over a full-screen opener |
| `91842c9c15d` | 2026-11-28 | tile grid: a framed picture edge for slide and page panes; marks at the small glyph size |
| `6205af4e3e1` | 2026-11-28 | tile grid: the output names each shown group header and its rect |
| `0f9a78ac6ea` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-1' into port/deckcraft/area/framework |
| `2d6a304ae67` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-2' into port/deckcraft/area/framework |
| `47bbce5c479` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-3' into port/deckcraft/area/framework |
| `75665387c76` | 2026-11-28 | icon picker: a row cap for a long picker in a menu or popover |
| `3b14f2a8ba5` | 2026-11-28 | table: a sheet sized from its content is as wide as its columns |
| `60c900029d1` | 2026-11-28 | menu: a gallery tile under the pointer fills and names its item |
| `5025eaa5c49` | 2026-11-28 | tile_grid: framed pictures stand the ring off, fade when hidden and keep faint marks; headers may scroll with their tiles |
| `6fcfb5fdc68` | 2026-11-28 | viewport window: an ordinary app window with the OS frame (ViewportWindowKind::App) |
| `cda73eadcb4` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-3' into port/deckcraft/area/framework |
| `e8a68c225b4` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-1' into port/deckcraft/area/framework |
| `5dbb63db349` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-2' into port/deckcraft/area/framework |
| `7d481231620` | 2026-11-28 | icon picker: a search that keeps its query on Escape, so one Escape closes a popover |
| `ee820581ca7` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-2' into port/deckcraft/area/framework |
| `ff6d6e31396` | 2026-11-28 | Merge main into fix/hayro-softmask-self-draw |
| `3d50d0acbce` | 2026-11-28 | Layout: a wrapped row runs its body in a child like an unwrapped one |
| `829a5a8841d` | 2026-11-28 | picture: PictureSize::FitCentred takes the room and draws at its aspect in the room's middle |
| `0fa83221457` | 2026-11-28 | icon picker: the search field shows its name as its hint; IconPickerGroups::FlatWhileSearching lists a search's matches without headings |
| `487b29c5596` | 2026-11-28 | access names: split arrows are '<label> options', a label's line break reads as a space, the ribbon's chevrons say what they scroll |
| `1f9f0443e80` | 2026-11-28 | review: the Replies form's cards each carry their reply box, Resolve or Reopen and Delete |
| `c064eb61661` | 2026-11-28 | alt codes: only keypad digits enter a code |
| `b12487f81c4` | 2026-11-28 | LOCAL egui override: egui crates from the local fork clone with RawInput::numpad_keys |
| `20b176104d3` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-1' into port/deckcraft/area/framework |
| `c6898679b78` | 2026-11-28 | Merge branch 'port/deckcraft/look/fw-3' into port/deckcraft/area/framework |
| `6275c18fad5` | 2026-11-28 | review: Replies cards on the soft control tile; its slide headings are titles that do not fold |
| `ef130e8e6d7` | 2026-11-28 | review: Replies cards fill with surface.chrome, the selected one with the selection fill |
| `fc5cb2bab56` | 2026-11-28 | buttons: a stacked face takes tile corners; RecentList::remove and BackstageView::back_look options |
| `9c04f74d1ee` | 2026-11-28 | draw: TransformBox look option; Document draws a slide editor's neutral selection |
| `48ecb241955` | 2026-11-28 | text: TextRuler numbers option; Document counts from a zero ahead of the column across the strip |
| `a9b8c0f45ab` | 2026-11-28 | font-manager: FontPicker name_click option; OpensList opens the plain box's list on a name click |
| `04ffcdba240` | 2026-11-28 | backstage: the glyph Back is a side-menu row face with its label unpainted |
| `e5886c417e8` | 2026-11-28 | Merge look-fix-canvas framework work (BoxLook, RulerNumbers, NameClick) |
| `d1c5c2ebca5` | 2026-11-28 | Merge look-fix-comments-pane framework work (Replies cards act from every card) |
| `d4dd00eae1e` | 2026-11-28 | ribbon: a named fit (RibbonFit::Scroll) keeps every group whole and scrolls; the card body has no edge |
| `2022e8bc14a` | 2026-11-28 | buttons: a stacked button or toggle takes the control corners, so a tall pressed toggle is no oval |
| `407c750fd22` | 2026-11-28 | number field: NumberPrecision::Hundredths (two decimals, whole percents); link: a muted shade in place of the accent |
| `c30cfe5c869` | 2026-11-28 | title bar: UnsavedMark::Edited marks an unsaved title 'Title — Edited' |
| `a0f1e135869` | 2026-11-28 | ui-contract: clippy clean (dead split_runs, named cut type, trial lint scopes, icon trial split by encoding) |
| `82290f895dc` | 2026-11-28 | bars: an over-picture bar places its members over the picture, in the scrim's ink |
| `f51ff0b04f0` | 2026-11-28 | Merge look-fix-ribbon-row framework work (RibbonFit::Scroll, stacked corners, NumberPrecision::Hundredths, Link shade, UnsavedMark) |
| `8785cd41e0d` | 2026-11-28 | canvas: fit the document inside the theme's space.inset.fit |
| `1a72778b99e` | 2026-11-28 | ui-contract: an AccessKit Click on a text field counts as a click on its text |
| `9df137ceead` | 2026-11-28 | ui: NumberPrecision::Hundredths and InchSpelling::Mark, root options for a slide editor's fields |
| `8866c69e08c` | 2026-11-28 | color-ui: GradientEditor stop_fields, with a Transparency variant |
| `15d9a00da49` | 2026-11-28 | Merge look-fix-backstage framework work (RecentList remove, BackLook, stacked tile corners) |
| `8355e939856` | 2026-11-28 | Merge parked numpad-keys work (developer unparked it 2026-11-28): keypad-only Alt codes on RawInput::numpad_keys, LOCAL egui override |
| `2c491064c9c` | 2026-11-28 | ribbon: every control with a command declares the ribbon's context menu on its node |
| `8577b382a1d` | 2026-11-28 | alt codes: a digit enters a code only when its physical key is on the keypad (Key::Numpad*, storytold/egui#48) |
| `5cb36597ba8` | 2026-11-28 | ui: leave NumberPrecision::Hundredths to the integration branch's own; keep the inch mark |
| `6e973283c73` | 2026-11-28 | Merge look-fix-format-editors framework work (access Click on text, StopFields, InchSpelling::Mark) |
| `004fb14fc20` | 2026-11-28 | trials: restore the grid spacing rejection and silent refused peer trials |
| `2d2048ae124` | 2026-11-28 | Merge look-fix-show-fit framework work (over-picture bar members, space.inset.fit) |
| `d73f6606991` | 2026-11-28 | Merge look-fix-automation-2 framework work |
| `74cd72a5512` | 2026-11-28 | Merge restore-tests framework work |
| `857aba8dc4c` | 2026-11-28 | recent list: an always-shown remove part keeps the end column past a row's age or note |
| `c7b796ec686` | 2026-11-28 | list: rows in a side menu take the place row look (large body text and icon, roomy sides, segment padding) |
| `3748681abac` | 2026-11-28 | segmented: wrap segments to more lines in a room narrower than the row, so none is cut |
| `b2ccb8be181` | 2026-11-28 | Footer bar: keep the end-group probe within the contract rules |
| `4e2e30f1eb8` | 2026-11-28 | canvas: ViewTarget::scroll(ScrollBounds::FitMargin) lets a view with Overscroll off scroll the fit inset past a larger document's edge |
| `5fbbf790f2d` | 2026-11-28 | ribbon: one row height on every tab: the overflow bar takes no room, fields take the look's row height |
| `8f681ce68ef` | 2026-11-28 | access: a part that takes context requests offers its component's context menu on its own node |
| `9f1d9e221cf` | 2026-11-28 | Merge look-fix-place-rows framework work (side-menu list rows, recent remove column, Segmented wraps) |
| `d83543ade0b` | 2026-11-28 | clippy: ui-widgets and ui-patterns clean (doc-comment blank lines, a Copy clone, struct init, the span bar trial's checks in helpers) |
| `6f152b23dd7` | 2026-11-28 | Merge look-fix-ribbon-height framework work (overlay row bar, ribbon fields on the row pitch, part context menus) |
| `459f86f4a19` | 2026-11-28 | tile grid: CaptionPlace::BelowWrapped sets a long name on two centred lines before it is cut |
| `53dee1298ca` | 2026-11-28 | automation: a request left waiting at a pass end asks for the main window's next frame |
| `b1412262b92` | 2026-11-29 | Merge look-fix-pinch-anchor framework work (ScrollBounds::FitMargin) |
| `197ff5ae6b3` | 2026-11-29 | Merge look-fix-request-drain framework work (a waiting request asks for the next frame) |
| `f0d18692c17` | 2026-11-29 | Merge look-fix-new-page framework work (CaptionPlace::BelowWrapped) |
| `4efb6921960` | 2026-11-29 | canvas trial: drop a DIAG print left in the touchpad glide trial |
| `796d74c3e9f` | 2026-11-28 | Merge main into fix/mesh-ops-tangents |
| `72e54d723d6` | 2026-11-28 | Footer bar: place a start group's end group with the same probes |
| `a9a49b3add8` | 2026-11-28 | Merge main into fix/footer-bar-wraps |
| `a3bd3e5e07f` | 2026-11-29 | Merge craft-libs main 07a8c471ed into the port (skeleton: conflict markers left in for the area merges) |
| `0663f18e622` | 2026-11-29 | Framework sync, patterns area: resolve the merge of craft-libs main 07a8c471ed |
| `eb9288d7530` | 2026-11-29 | Framework sync, widgets area: resolve the craft-libs main merge in ui-widgets and its trials |
| `dfdc37c7423` | 2026-11-29 | Framework sync, platform area: resolve the conflicts of craft-libs main 07a8c471ed |
| `6b20ce161df` | 2026-11-29 | Framework sync, contract area: resolve the ui-contract conflicts |
| `becc015c980` | 2026-11-29 | Combine framework sync area contract |
| `8379c3e89ed` | 2026-11-29 | Combine framework sync area widgets |
| `b1be858f9a4` | 2026-11-29 | Combine framework sync area patterns |
| `4db85cb0e58` | 2026-11-29 | Combine framework sync area platform |
| `db6781125f0` | 2026-11-29 | Framework sync: the port's slot and page calls take upstream's version argument (c417cd305) |
| `0c98aae8440` | 2026-11-29 | LOCAL egui override: the workspace egui is the local fork clone (932a73b2 + storytold/egui#48); drop with the craft-libs egui rev move |
| `f16630e06a0` | 2026-11-29 | Framework sync: compile fixes where the port's code meets upstream's changes |
| `618ad498c0d` | 2026-11-29 | Framework sync: list toggle cells take upstream's design (Q369/Q371 ruling B) |
| `111335361b3` | 2026-11-29 | font-catalog: skip non-regular files in the scan |
| `fdc2944eb9d` | 2026-11-28 | Merge main into fix/footer-bar-wraps |
| `ee2a83d5036` | 2026-11-28 | Footer bar: keep a start group of every action together and wrapping |
| `44e264d69a5` | 2026-11-29 | Framework sync: a layer's anchor floor holds in the placed run only for a list layer, and within its room |
| `689fcfe5092` | 2026-11-29 | Framework sync: runtime (layer 2) no longer imports contract::text or primitives |
| `82002e474c9` | 2026-11-29 | Framework sync: DeckCraft Dark pins a raised surface faint text reads on without lifting it |
| `9f09688ee1c` | 2026-11-29 | Framework sync: survey_columns is a removed entry with fit_columns its own; components index regenerated |
| `f520d4c2e81` | 2026-11-29 | Footer bar: skip the end-group probe when every action is in the start group |
| `c4666371e5d` | 2026-11-29 | Footer bar: measure the end group's line at a finite width |
| `025f9ecc3a1` | 2026-11-29 | Merge branch 'merge-fw/toggle' into merge-fw/main |
| `cc09418f5fb` | 2026-11-29 | Merge branch 'merge-fw/trials' into merge-fw/main |
| `051b57c1902` | 2026-11-29 | Merge branch 'merge-fw/fonts' into merge-fw/main |
| `781be5c8bfe` | 2026-11-29 | Revert "LOCAL egui override: the workspace egui is the local fork clone (932a73b2 + storytold/egui#48); drop with the craft-libs egui rev move" |
| `c219d0c6fae` | 2026-11-29 | Framework sync: merge craft-libs main (186a229c8, with the egui numpad rev) |
| `7abd4842600` | 2026-11-29 | Framework sync: cargo fmt |
| `ec4f2f8c1de` | 2026-11-29 | ui-contract: test fixtures read a paint chunk's members through their own transform and clip |
| `17d50b9d650` | 2026-11-29 | ui-contract: test a nested paint chunk with its own transform and clip |
| `179e63c5d22` | 2026-11-29 | ui-contract: fixtures skip chunk members with an empty clip and scale glyphs with their text |
| `7aa8f46dc6c` | 2026-11-29 | Design lint: ServeOptions and ColumnRule::FitToView are non-exhaustive |
| `878ebe405b8` | 2026-11-29 | Design lint: the theme colour menu spaces its sections with stacks; ColorPick::Scheme is non-exhaustive |
| `3e06f8189da` | 2026-11-29 | Design lint: Bar and CommandPalette setters come from the props macro |
| `7bcd2b94647` | 2026-11-29 | ui-shell: AppShell::page_kind is a prop; ScreenModeFollow::follow takes FollowBy |
| `c5229798f11` | 2026-11-29 | Design lint: ui-contract ids, AccessKit and trial colours through the contract |
| `4259eb1dd7b` | 2026-11-29 | Design lint: stories, picture and comment row |
| `3562f506fea` | 2026-11-29 | Side-menu ink trial: the menu stands on Brand; a Chrome rail reads in text contrast |
| `b2a4cfc26fb` | 2026-11-29 | Clippy: port test code and the cancel response of upstream callers |
| `caa0e85b8e7` | 2026-11-29 | Merge branch 'merge-fw/lint' into merge-fw/main |
| `20de7662f73` | 2026-11-29 | craft-mesh-ops: compute_tangents keeps the indices and vertex count |
| `74cbf60c48b` | 2026-11-29 | craft-mesh-ops: f32 UV determinants that flip sign use the f64 fallback |
| `07f10fc3c09` | 2026-11-29 | craft-mesh-ops: fully collapsed meshes get tangents without a corner buffer |
| `b3cd5e3d134` | 2026-11-29 | craft-mesh-ops: compute_tangents_split splits vertices at mirrored seams |
| `8592eb9101f` | 2026-11-29 | craft-mesh-ops: compute_tangents_split keeps topology for mismatched colors |
| `07a4c415a0e` | 2026-11-29 | ui-contract: fixtures report negatively scaled shapes exactly where egui's tessellator draws them |
| `61fc6d26260` | 2026-11-29 | update: the UpdateCheckDialog doc link resolves by its label |
| `cfe20059f86` | 2026-11-29 | ui-contract: mirrored fixture shapes keep positive radii and stroke widths |
| `33a08375d28` | 2026-11-29 | craft-mesh-ops: tangent docs limit the handedness guarantee to corner frames |
| `e1752a97278` | 2026-11-29 | craft-mesh-ops: tangent fallback and weld bound handle rounding cases |
| `c5ed39ce053` | 2026-11-29 | Merge fix/mesh-ops-tangents into feat/mesh-ops-split-tangent-seams |
| `4649d8c3d3f` | 2026-11-29 | ui-contract: fixtures leave out transformed chunk members that their clip hides |
| `4fe5bbd953a` | 2026-11-29 | Framework sync: merge craft-libs main (9949e08d6) |
| `a945bc835a6` | 2026-11-29 | ui-contract: fixtures match egui for clipped text and mirrored bands, text and corners |
| `41b9cd58e00` | 2026-11-29 | craft-mesh-ops: tangent frames stay unit length for tiny normals and projections |
| `78a4ebd1319` | 2026-11-29 | craft-mesh-ops: drop a primitive checker test the perpendicularity check already covers |
| `4ab22ea60b3` | 2026-11-29 | ui-contract: fixtures use one egui visibility rule for every chunk member |
| `3696bf568a9` | 2026-11-29 | Merge fix/mesh-ops-tangents into feat/mesh-ops-split-tangent-seams |
| `6951680cf4d` | 2026-11-29 | ui-contract: fixtures snap text origins and keep mirrored underlines where egui draws them |
| `14d3f01b9c8` | 2026-11-29 | craft-mesh-ops: split tangents normalize unused-vertex normals in f64 |
| `3c4020654a4` | 2026-11-29 | ui-contract: fixtures snap transformed text in its own space and keep mirrored glyph rects ordered |
| `3bf9142f7ef` | 2026-11-29 | craft-mesh-ops: tangent fallback pairs nonmanifold edges once and keeps small gradient terms |
| `ee60045f276` | 2026-11-29 | craft-mesh-ops: MikkTSpace path checks gradient direction and fallback drops matched edges |
| `49db2160e81` | 2026-11-29 | Merge fix/mesh-ops-tangents into feat/mesh-ops-split-tangent-seams |
| `bfd5000d90a` | 2026-11-29 | GPU: pending reads check device validity between polls and wait slices |
| `9254c39fc53` | 2026-11-29 | GPU: the device validity check polls before its probe |
| `131dbeec7d3` | 2026-11-29 | ui-contract: fixtures tessellate mirrored underlines in source space |
| `fd4b036867f` | 2026-11-29 | GPU: idle polls detect device loss and uploads recheck out-of-memory |
| `94cfd1df005` | 2026-11-29 | Form dialogs: RadioLayout::Column heads a document dialog's radio options one per line; full-width text rows span the form and a multi-line field opens at its start, nothing selected |
| `1e79ea61f15` | 2026-11-29 | GPU: a poll returns completed reads before checking the reads still waiting |
| `a15005e4f9d` | 2026-11-29 | Hyperlink dialog: starting_place selects a place while the link names none, so OK is live in the place mode |
| `b93efe6da43` | 2026-11-29 | Icon picker: columns asks a content-sized picker for that many cells across (the grid's card_columns) |
| `4d1b4434bfd` | 2026-11-29 | Rulers: leave out a tick label that would run into the next labelled tick |
| `e26efdbddf0` | 2026-11-29 | SmartGuides: dash an extension in the theme's dash pattern |
| `ede1c54f560` | 2026-11-29 | BoxLook::handle_look: the handle look of a box look for points a host draws beside it |
| `832c1f85868` | 2026-11-29 | Brush Preset picker: a row of recently used brushes under the search field |
| `8b8c934db0a` | 2026-11-29 | Collections: an empty list that takes its width from its content takes its empty text's width, not the room |
| `ec6ec02a642` | 2026-11-29 | Update prompt: one sentence names the new version, the head's version line the running one |
| `805c89c6ead` | 2026-11-29 | About: the contributors count line reads as counted phrases (10 contributors · 41 commits) |
| `992edb605bf` | 2026-11-29 | hayro-interpret: rustfmt the patch 89 tiling pattern call and self-draw tests |
| `48f8dad776a` | 2026-11-29 | ui-contract: a pane's measuring run shows its egui panel under an id of its own |
| `a29c09b416b` | 2026-11-29 | MediaControls over a picture: the over-picture bar, an accent track and a small dot thumb |
| `fb8479eff43` | 2026-11-29 | Brush Preset picker: recent-row tests run as trials; listed rows key every shown field |
| `fcba40b8a79` | 2026-11-29 | Listed preset rows: key the picture's aspect and the trailing icons too (CodeRabbit review) |
| `161d75cc270` | 2026-11-29 | Merge look-fix2 framework work (slot 1) |
| `726175cf176` | 2026-11-29 | Merge look-fix2 framework work (slot 2) |
| `4c276eaa36b` | 2026-11-29 | Merge look-fix2 framework work (slot 3) |
| `0f7dff8d630` | 2026-11-29 | Merge look-fix2 framework work (slot 4) |
| `5f2a8442ae2` | 2026-11-29 | Value menus: ValueMark::Fill marks the current value with the selection fill |
| `19e28118a0a` | 2026-11-29 | TableSizePicker: caption reads columns x rows and the word Table |
| `3b82bcada82` | 2026-11-29 | Brush Preset picker: the recent-row trial module is reachable by the trial registry |
| `e1ae5a5ea1b` | 2026-11-29 | TextField: inline look, type role and wrapping from one line |
| `d70ea78c9e9` | 2026-11-29 | RecentList: heading_sections opt-in for a page's own section heading |
| `9ee16bf7403` | 2026-11-29 | TileGrid: CaptionType option for a body-size name on bare tiles |
| `dc39554e8b0` | 2026-11-29 | Labels: LabelGap env value for a property list's value column |
| `744812cbf94` | 2026-11-29 | ui-contract: an Alt code types its character once with winit 0dfcec0e |
| `d2dec5de996` | 2026-11-29 | imaging: cylinder warp Bottom handle sets the lower depth only, corners keep the depth in units, wrap 0.9, square handles |
| `2182b53708a` | 2026-11-29 | Warp fields over type: no Split, Grid greyed, Custom listed greyed |
| `2371e119cd7` | 2026-11-29 | imaging: cylinder corner comment says the depth stops at the half axis |
| `f37e93403af` | 2026-11-29 | NumberField: PresetClick::OpensList opens the presets list on a click on the field |
| `796aaa8df33` | 2026-11-29 | draw: PaintBar gives the Pencil the smoothing gear and the brush Angle field |
| `e3614bb25bd` | 2026-11-29 | Openers show open while the container they opened shows |
| `d67b08ec7c1` | 2026-11-29 | GPU: a read that maps during the second poll keeps its bytes when the device is then lost |
| `b0f4dbea643` | 2026-11-29 | ui-contract: a dialog the host removes gives up the keyboard in that pass |
| `693ce7da8fc` | 2026-11-29 | Parts whose popup is open show open, faces included |
| `b535e91d905` | 2026-11-29 | Ribbon: a scrolling row shows whole groups clear of the chevrons; control menus hang over the control |
| `a6a70f8d424` | 2026-11-29 | Revisions card: the heading elides before the Accept and Reject buttons |
| `9f649dc80d8` | 2026-11-29 | ui-contract: a lost carrier release and a focus loss end an Alt code's state |
| `063aae43771` | 2026-11-29 | craft-raster3d: return camera depth, view-space normal and part ID for each pixel |
| `a25dc2ca0e5` | 2026-11-29 | Brush Preset picker stays open under its range alert; a typed Size fraction is cut off |
| `4833df11dce` | 2026-11-29 | GPU: the blocking read wait collects mapped reads before it polls again |
| `42f874c0f86` | 2026-11-29 | ui-contract: fixtures report untransformed shapes as main does |
| `71d68251a1e` | 2026-11-29 | craft-raster3d: average resolve blocks of more than 256 subsamples in f64 |
| `c201908614d` | 2026-11-29 | overlay: a window raised after a carried raise comes in front of it |
| `529571a92ae` | 2026-11-21 | craft-raster3d: rayon is optional behind a parallel feature |
| `d896484bdc1` | 2026-11-29 | craft-raster3d: move the 256-subsample resolve cutoff to its own pull request |
| `a309ca99f4d` | 2026-11-29 | Merge look-fix2-panes framework work |
| `cfe42f024ad` | 2026-11-29 | Collections: a revealed row is the scroll anchor |
| `4b1d442bb97` | 2026-11-29 | ui-contract: a top-row Alt code leaves the next key press alone on Windows |
| `12708e3462c` | 2026-11-29 | number fields: truncate_typed keeps a value already at the commit decimals (1.15 stays 1.15) |
| `340da93ecea` | 2026-11-29 | craft-raster3d: keep inverse-square falloff at or below 1 |
| `2a3cd86f368` | 2026-11-29 | Merge look-fix2-ribbon framework work |
| `b12d5bc631f` | 2026-11-29 | raster3d: a material with an opacity below 1 is transparent |
| `fc716fbbd49` | 2026-11-29 | craft-raster3d: exact normal interpolation, f64 depth ties and aux-only scratch buffers |
| `a9e4511f8a8` | 2026-11-29 | Merge look-fix2-backstage framework work |
| `9c997d746e0` | 2026-11-29 | Merge look-fix2-views framework work |
| `dcb9d06b651` | 2026-11-29 | color-ui: the Color Picker's OK names the swatch its color was picked from |
| `6f6534556d9` | 2026-11-29 | craft-raster3d: the fallback search reports needed as limit + 1 |
| `8dcf8804245` | 2026-11-29 | GPU: readback keeps mapped bytes and validation faults when queue callbacks race the polls |
| `f0964be120b` | 2026-11-29 | Ribbon trial: an overflowing scrolling row ends on a whole group clear of the chevron |
| `f0ca612ac58` | 2026-11-29 | color-ui: a swatch pick needs the Full layout, and a refused batch also undoes the dialog's start |
| `fb0a7756ff0` | 2026-11-29 | ui-contract: a memoized view's content keeps the flow start and gap of the Stack around it |
| `1d67a723c90` | 2026-11-29 | color-ui: a Color Picker set to the Tabbed layout names no swatch |
| `234ccddf01e` | 2026-11-29 | craft-raster3d: charge fallback work in batches before its coverage tests |
| `4b872d86725` | 2026-11-29 | Form dialogs: a radio row with its options in a row keeps its caption in a shared caption column |
| `5ee97d67661` | 2026-11-29 | Find and Replace: the simple dialog's word check box reads Find whole words only |
| `e5fcc1d03f5` | 2026-11-29 | Tile grid: PictureEdge::Fill shows the selected tile under the selection fill |
| `627ffc26c0d` | 2026-11-29 | Canvas: ScrollBounds::Fitted keeps a zoomed document over its fitted picture |
| `842f86eb06e` | 2026-11-29 | color-ui: Restore current color and a refused single field leave no stale swatch, and kept values stay on the opening color |
| `5a69244212b` | 2026-11-29 | raster3d: charge the search under discarded pixels before its tests |
| `995df131377` | 2026-11-29 | GPU: a read that maps during the wait validity check keeps its bytes when that check finds the device lost |
| `8969af23298` | 2026-11-29 | craft-raster3d: move the batched fallback charge to #4363 |
| `115c77702fd` | 2026-11-29 | craft-raster3d: move the limit + 1 fallback count to #4363 |
| `7b77a917e78` | 2026-11-30 | Pin egui at storytold/egui#71's merge commit 07c20531 (photocraft#18000) |
| `229d24becf8` | 2026-11-29 | raster3d: clip far-off depth crossings again in f64 |
| `e7d328a278f` | 2026-11-29 | About: the column layout's credit tabs open as a wide dialog |
| `26070dd9ecb` | 2026-11-29 | color-ui: an eyedropper sample clears the picked swatch, and a caller's color survives a new swatch view |
| `168643233be` | 2026-11-29 | craft-raster3d: exact aux depth ties from vertex positions, normals transformed before rounding |
| `8954a34dd34` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into pin/egui-window-move |
| `b82e2aca890` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/picker-stays-under-range-alert |
| `37a39d2eda0` | 2026-11-30 | Rerun CI on main with #4346 (the file-import test build fix) |
| `6510588bdcd` | 2026-11-29 | Ribbon gallery: the More list hangs below the whole ribbon row |
| `50ae5a5081f` | 2026-11-29 | ui-panels: a dialog's side buttons stand in a row in a window too short for their column |
| `98c9b651108` | 2026-11-29 | ui-contract: fixtures keep mirrored glyph UV rects ordered |
| `3e6595f4b08` | 2026-11-30 | ui-contract: an open part's press mix reads its inputs, not a test on State::Pressed |
| `64373523624` | 2026-11-30 | Merge look-fix3-dialogs framework work |
| `0fba614959b` | 2026-11-30 | IME: an editor that took the focus owns the next frame's IME events |
| `ae2412ce34a` | 2026-11-30 | Grid: GridCrowding::Dense keeps the spacing down to one screen point |
| `1c8c93a6345` | 2026-11-29 | ui-panels: side buttons measure the body beside the row, reuse a rejected row fit and retry it when labels shorten |
| `45cbe90df16` | 2026-11-29 | craft-raster3d: shadow casters clipped at the near plane take one f64 fraction when a position difference overflows |
| `12a06c8cf5f` | 2026-11-30 | Ribbon gallery: the More list hangs from the More button |
| `e620bf533d5` | 2026-11-30 | overlay: Dismiss::modal, so a popup can stay open under a modal opened above it |
| `988e77876f9` | 2026-11-29 | ui: a canvas body can claim a wheel gesture and mark it modal |
| `e356d38cd30` | 2026-11-30 | Text fields: opening at the start is an opt-in (TextField::open_at_start), set by form dialog multi-line rows |
| `7ec7ac20013` | 2026-11-30 | Merge look-fix3 framework work (slot 3) |
| `be148fabf79` | 2026-11-30 | Merge look-fix3 framework work (slot 4) |
| `71f6cf47ae4` | 2026-11-30 | Cover numeric scrub with a nondecimal point rate |
| `81836e65445` | 2026-11-30 | Round number scrubs to the field step, not drag speed |
| `60a7e651c77` | 2026-11-30 | Use the two-decimal codec in the scrub regression |
| `4b9f322363c` | 2026-11-29 | platform: the macOS screen capture uses objc2-core-graphics in place of core-graphics2 |
| `72ac710eebc` | 2026-11-29 | craft-raster3d: perspective shadow casters edge-on to the light write no texels |
| `839ff945b4f` | 2026-11-29 | ui-widgets list rows: ThumbSize::Custom, a row height in whole points from 12 to 100 |
| `91632e151b2` | 2026-11-29 | ui-panels: only a dialog's side buttons reflow, and a label change retries a rejected row |
| `3c7dbc8a57f` | 2026-11-29 | platform: the crash hook tests run in their own process |
| `654e284b0d4` | 2026-11-29 | Merge main into fix/gpu-device-loss-followup |
| `af3769cdc29` | 2026-11-29 | Merge main into fix/focus-leaves-closed-scope |
| `61201e81ffe` | 2026-11-29 | Merge main into fix/raster3d-resolve-large-blocks |
| `947b79ba8d0` | 2026-11-29 | Merge main into fix/winit-alt-codes-pinch |
| `3de017b9995` | 2026-11-29 | ui: a wheel claim names its share, and a claimed swipe leaves no glide samples |
| `1fa92a85668` | 2026-11-29 | ui-panels: a side footer without buttons keeps its layout |
| `432c9eee846` | 2026-11-29 | Merge main into fix/overlay-newer-raise-on-top |
| `1600f80f6b4` | 2026-11-29 | Merge main into fix/raster3d-inverse-square-falloff |
| `d6cdb2001fc` | 2026-11-29 | Merge main into fix/memo-view-stack-gap |
| `8063b87352d` | 2026-11-29 | Merge main into fix/raster3d-opacity-below-one |
| `0c02ae255c9` | 2026-11-29 | Merge main into fix/raster3d-fallback-work-count |
| `1591334df29` | 2026-11-29 | Merge main into fix/color-picker-picked-swatch |
| `2297942b1db` | 2026-11-29 | Merge main into fix/raster3d-near-plane-depth |
| `3215285d7b7` | 2026-11-29 | platform: craft-theme is an optional dependency of the appearance feature |
| `66923d268ae` | 2026-11-29 | ui: CanvasSpace::with_wheel keeps one argument, and a share's receiver can mark it modal |
| `0e26ace92de` | 2026-11-30 | Trials: no explicit deref of a borrowed key; no unused Show import (clippy) |
| `53043a4032d` | 2026-11-29 | GPU: a mapped read keeps its bytes when a poll first finds the device lost, and uploads report out of memory over validation |
| `07d874b6c5b` | 2026-11-30 | ui-widgets: a whole-only number field rounds a typed fraction with the range alert |
| `2c855e2858f` | 2026-11-30 | TransformBox: a disabled document box fills its handles with their rim's ink |
| `6e3591ca68f` | 2026-11-30 | Pasteboard: a plain page's line edge lies under the document |
| `43f59b517b4` | 2026-11-30 | Ribbon: keep an edge chevron's slot only while groups run past that edge |
| `d00725a7ad5` | 2026-11-30 | Preserve native FigCraft image dimensions in header reads |
| `8dfb7780fa6` | 2026-11-30 | Merge branch 'main' into fix/winit-alt-codes-pinch |
| `c1b1ca120a7` | 2026-11-30 | Merge branch 'main' into fix/screen-objc2-core-graphics |
| `9240b69c5ea` | 2026-11-30 | Merge branch 'main' into fix/platform-unused-craft-theme |
| `83475e4b610` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into pin/egui-window-move |
| `ca369a53e15` | 2026-11-29 | GPU: a read copy rejects out of memory found by its validity probe, and map errors skip unchanged rescans |
| `37c3959c5bc` | 2026-11-30 | Rulers: leave out a stacked vertical number a tick would cut |
| `091ebbd78a0` | 2026-11-30 | raster3d: list the inverse-square radius change in the README |
| `4749b0a256b` | 2026-11-30 | ui-patterns: a whole-only row shown in a shared unit takes the rule too |
| `7dd943f93ab` | 2026-11-30 | vendor/hayro-interpret: record the rustfmt'd hashes of pattern.rs and self_draw_tests.rs |
| `6c9315adb95` | 2026-11-30 | ui-canvas: name the glide trial's swipe sample as a documented const |
| `3df48918fd8` | 2026-11-30 | Merge branch 'main' into fix/hayro-softmask-self-draw |
| `6d09e7e5a85` | 2026-11-30 | Merge branch 'main' into fix/raster3d-inverse-square-falloff |
| `afd8ece65ee` | 2026-11-30 | Merge branch 'main' into feat/wheel-gesture-claims |
| `cc830af9eaa` | 2026-11-30 | Merge pull request #4336 from dotCooCoo/fix/winit-alt-codes-pinch |
| `93072713a20` | 2026-11-30 | Merge pull request #4378 from dotCooCoo/fix/screen-objc2-core-graphics |
| `0bd77c0f92a` | 2026-11-30 | Merge pull request #4382 from dotCooCoo/fix/platform-unused-craft-theme |
| `c7748a86e96` | 2026-11-30 | Merge pull request #4381 from dotCooCoo/fix/platform-crash-test-sink |
| `9e01ebc239f` | 2026-11-30 | Merge pull request #4359 from dotCooCoo/fix/memo-view-stack-gap |
| `5ed2179f882` | 2026-11-30 | Merge pull request #4354 from dotCooCoo/fix/overlay-newer-raise-on-top |
| `1ca1aee51e0` | 2026-11-30 | Merge pull request #4350 from dotCooCoo/fix/focus-leaves-closed-scope |
| `a22b5d7d81f` | 2026-11-30 | Merge pull request #4366 from dotCooCoo/fix/color-picker-picked-swatch |
| `6609acd2536` | 2026-11-30 | Merge pull request #4277 from dotCooCoo/fix/fixture-paint-chunk-child-transform |
| `ccbad84ba9b` | 2026-11-30 | Merge pull request #4380 from dotCooCoo/feat/thumb-size-points |
| `2307a20979c` | 2026-11-30 | Merge pull request #3992 from dotCooCoo/fix/image-codecs-xmp-scan-count |
| `5f1ef7f5249` | 2026-11-30 | Merge pull request #4353 from dotCooCoo/fix/raster3d-resolve-large-blocks |
| `548ba59eccc` | 2026-11-30 | Merge pull request #4372 from dotCooCoo/fix/raster3d-shadow-casters |
| `6f72e45286f` | 2026-11-30 | Merge pull request #4362 from dotCooCoo/fix/raster3d-opacity-below-one |
| `f86e6d402b3` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into res-4363 |
| `c1fca571110` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into res-4356 |
| `89ba4dbb1e1` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into pin/egui-window-move |
| `0737cf1ad1d` | 2026-11-29 | Merge main into fix/raster3d-near-plane-depth |
| `38b374e0ac5` | 2026-11-30 | TileGrid: an empty content-cell grid asks no room for its columns |
| `607aeb0b552` | 2026-11-29 | craft-mesh-ops: tangents read glTF UVs with v up again |
| `e706a71a014` | 2026-11-30 | Merge pull request #4373 from dotCooCoo/feat/wheel-gesture-claims |
| `19805ced1ee` | 2026-11-30 | Merge pull request #2619 from dotCooCoo/fix/hayro-softmask-self-draw |
| `08362a38f68` | 2026-11-30 | Ribbon trials: drop the widening trial, which passed without the slot fix |
| `2d97cb92b8f` | 2026-11-30 | Merge look-fix4-popups framework work |
| `b802c4dbd40` | 2026-11-30 | List: a dimmed row's toggles dim with its name |
| `bbfbcda742c` | 2026-11-30 | BarItems: a checked command's item shows on |
| `08196cfe6bb` | 2026-11-30 | Merge pull request #4363 from dotCooCoo/fix/raster3d-fallback-work-count |
| `074e2a6ac00` | 2026-11-30 | Merge pull request #4356 from dotCooCoo/fix/raster3d-inverse-square-falloff |
| `d45308b704a` | 2026-11-30 | Merge pull request #4384 from storytold/fix/figcraft-native-image-dimensions |
| `891f4060c4a` | 2026-11-30 | Merge pull request #4365 from dotCooCoo/fix/raster3d-near-plane-depth |
| `ca902a4ad24` | 2026-11-29 | Merge main into feat/craft-raster3d-parallel |
| `214b5cad513` | 2026-11-29 | Merge main into feat/craft-raster3d-aux-outputs |
| `def18a6f21c` | 2026-11-29 | Merge main into fix/footer-bar-wraps |
| `716a24ce40c` | 2026-11-29 | svg(paths): preserve source group ancestry during import (#4374) |
| `3299b862cbe` | 2026-11-30 | Merge look-fix4-canvas framework work |
| `6a4729d5afa` | 2026-11-30 | Merge pull request #4298 from dotCooCoo/feat/mesh-ops-split-tangent-seams |
| `18dfdba5edd` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into res-2985 |
| `9f4d2c583c2` | 2026-11-29 | craft-mesh-ops: the UV G-buffer rasterizes a triangle once when two submeshes list it |
| `3407288b592` | 2026-11-29 | Save for Web: the color table marks web-shifted colors through the runtime focus and key APIs |
| `c3f9f872eec` | 2026-11-28 | craft-docx: a symbol keeps its font in the formatting before a tracked change |
| `0e9bc25b8cc` | 2026-11-29 | craft-mesh-ops: material UV maps split vertices on a tile border |
| `28ffa4359e7` | 2026-11-30 | Merge craft-libs main 716a24ce4 into the port's framework |
| `7c55aea94e3` | 2026-11-29 | craft-silhouette-studio: segments after a close start a new contour instead of being dropped |
| `8978358d31b` | 2026-11-30 | ui-panels: the footer wrap trial compares with the top line, not the first label |
| `3f720e598dd` | 2026-11-29 | Merge main into feat/craft-raster3d-aux-outputs |
| `4ec6ef01ae4` | 2026-11-29 | silhouette-studio: a path after a text's trailing space is not read as a letter |
| `f3dd5d52e92` | 2026-11-29 | raster3d: count fallback coverage tests per render, not in a static |
| `680e58d3a1e` | 2026-11-30 | Merge pull request #3463 from dotCooCoo/fix/footer-bar-wraps |
| `5190e08ab8e` | 2026-11-30 | Merge pull request #2985 from dotCooCoo/feat/craft-raster3d-parallel |
| `aa7e668ec6e` | 2026-11-29 | media: expose MXF package identity and timing for FilmCraft component media (#3776) |
| `166d470acf9` | 2026-11-29 | raster3d: a clipped edge crosses at the same corner in both directions when its distances tie |
| `6fd0800e2c7` | 2026-11-29 | image-codecs: tests pass with the tiff feature off |
| `133e8eb88b2` | 2026-11-29 | ui-panels: the side-button focus test checks that Preview has focus |
| `8cb2664252e` | 2026-11-29 | ui: only the current gesture's recipients, during a pass, can mark a wheel gesture modal |
| `80883709489` | 2026-11-29 | GPU: a map error collects reads that mapped during its probe before failing the rest on device loss |
| `c8beb6de25d` | 2026-11-29 | raster3d: project corners shared with the f64 path the same way as the f32 path |
| `cb48d1dc6e0` | 2026-11-29 | Merge main into feat/craft-raster3d-aux-outputs |
| `0fac2ef2246` | 2026-11-29 | Merge main into fix/raster3d-fallback-test-counter |
| `3b879c8836c` | 2026-11-29 | silhouette-studio: a path after a trailing tab or line break is not read as a letter |
| `20adee340d1` | 2026-11-29 | craft-mesh-ops: mesh queries take a triangle once when two submeshes list it |
| `dac426addb7` | 2026-11-29 | GPU: a fault recorded by a second-pass map error probe fails the reads still waiting |
| `6c680ec358b` | 2026-11-29 | Merge #4407 (image-codecs: tests pass with the tiff feature off) |
| `5b434c9f148` | 2026-11-29 | craft-mesh-ops: per-corner tangents keep their direction when the UV gradient is huge |
| `4f95c2ac6bd` | 2026-11-29 | ui: route key releases to the focused component with the pointer position |
| `c1900c2ffa7` | 2026-11-29 | silhouette-studio: writer module docs describe the format only |
| `8cf011b394a` | 2026-11-29 | craft-mesh-ops: drop two duplicate-listing tests that cannot fail |
| `9322774ba47` | 2026-11-29 | svg: empty groups no longer count against the group metadata limit |
| `443036a85fe` | 2026-11-29 | image-codecs: CI runs the tests with TIFF left out |
| `e03a6125346` | 2026-11-29 | Merge main into fix/dialog-fits-window-scrolls |
| `c12f75f7904` | 2026-11-29 | ui-panels: the side-button trials use documented window sizes and tolerances |
| `cec42d1a2a4` | 2026-11-29 | media: cap the pictures a clip-wrapped MXF element splits into |
| `b57fcb01cb8` | 2026-11-29 | ui-panels: a footer bar's probe measures leading controls with the bar's remembered state |
| `e61a4f043fc` | 2026-11-29 | media: MXF recovery ignores a same-numbered package whose body holds no essence |
| `445a88c428e` | 2026-11-29 | ui-contract: a handed-on End share and a field's inner scroll owner mark the wheel gesture |
| `69e4954a100` | 2026-11-29 | ui-panels: side buttons retry a rejected row when settle_buttons shortens their labels |
| `eff5b9a4127` | 2026-11-30 | Merge pull request #4407 from dotCooCoo/fix/image-codecs-tests-without-tiff |
| `815ddb5d47c` | 2026-11-30 | Merge pull request #4399 from dotCooCoo/fix/silhouette-close-continue |
| `3ee37806d8b` | 2026-11-30 | Merge pull request #4417 from dotCooCoo/fix/silhouette-writer-docs |
| `a974f956fff` | 2026-11-30 | Merge pull request #4400 from dotCooCoo/fix/silhouette-space-glyph-owner |
| `2076fa32512` | 2026-11-30 | Merge pull request #4402 from dotCooCoo/fix/raster3d-fallback-test-counter |
| `99c4c7b5c43` | 2026-11-30 | Merge pull request #4411 from dotCooCoo/fix/raster3d-projection-precision |
| `510c21408cd` | 2026-11-30 | Merge pull request #4415 from dotCooCoo/fix/mesh-ops-tangent-scale |
| `14f4e467065` | 2026-11-30 | Merge pull request #4398 from dotCooCoo/fix/mesh-ops-uv-tile-border |
| `957ddb513cd` | 2026-11-30 | Merge pull request #4392 from dotCooCoo/fix/mesh-ops-gbuffer-triangle-once |
| `9a3c1c1b792` | 2026-11-30 | Merge pull request #4393 from dotCooCoo/fix/save-for-web-shift-runtime |
| `aa82ca199c2` | 2026-11-30 | Merge pull request #4349 from dotCooCoo/fix/gpu-device-loss-followup |
| `10bc5c49b3f` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into res-4406 |
| `07b34eea1e9` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into res-4414 |
| `d5a421a76ab` | 2026-11-30 | Merge pull request #4406 from dotCooCoo/fix/raster3d-crossing-tie |
| `3b15c491896` | 2026-11-30 | Merge pull request #4414 from dotCooCoo/fix/mesh-ops-shared-submesh-triangles |
| `801e44365c7` | 2026-11-30 | Merge pull request #4409 from dotCooCoo/fix/wheel-gesture-claim-followups |
| `64383b5906b` | 2026-11-30 | Default branch is red: `test menu::steady_pass::a_row_announces_the_letter_it_has_among_all_its_siblings`, `crates/ui-widgets/tests/it/menu/steady_pass.rs:26`, `test validate::tests::allows_windows_single_instance_socket_live_and_stale_and_r` (#4425) |
| `6ffc396957f` | 2026-11-30 | Merge pull request #4364 from davidmann4/pin/egui-window-move |
| `0ef4e09a9b4` | 2026-11-30 | Merge #4383 into the batch |
| `b15c9043184` | 2026-11-30 | Merge #4337 into the batch |
| `20572c58e15` | 2026-11-30 | Merge #4338 into the batch |
| `13fd0454f29` | 2026-11-30 | Merge #4340 into the batch |
| `370fd6a1aca` | 2026-11-30 | Merge #4323 into the batch |
| `4d9ed376c5b` | 2026-11-30 | Merge #4348 into the batch |
| `fc56018cb6e` | 2026-11-30 | Merge pull request #4375 |
| `9890e02ed2d` | 2026-11-30 | draw: the Pencil's Angle keeps the host's angle in an edit's before |
| `ba8a2b943e2` | 2026-11-30 | Merge pull request #4428 |
| `40ef337ff9b` | 2026-11-30 | ui-widgets: a truncated typed value counts only float error as already at its precision |
| `1ccea91875c` | 2026-11-30 | ui-contract: an app can keep Alt codes to the keypad, and a host that composes codes ends its Alt hold |
| `dd783b15e3f` | 2026-11-30 | Merge #4340 (review fix) into the batch |
| `d300b35cd8e` | 2026-11-30 | Merge #4348 (review fix) into the batch |
| `0e92e67bde8` | 2026-11-30 | Merge pull request #4450 from storytold/integration-craft-libs-20261130-1 |
| `eb29d76619e` | 2026-11-30 | Merge pull request #4452 from storytold/integration-craft-libs-20261130-2 |
| `e80e6d630ec` | 2026-11-30 | ui-contract: format released_at to the workspace rustfmt width |
| `2680a3b3fe4` | 2026-11-30 | Merge pull request #4451 from davidmann4/batch/davidmann4-2026-11-30 |
| `ecb844b8d7b` | 2026-11-30 | Merge main into feat/craft-raster3d-aux-outputs |
| `59e347fced5` | 2026-11-30 | ui-widgets: the truncation test runs through the number field in the integration binary |
| `8326e69c21c` | 2026-11-25 | Merge pull request #3218 from mocenigo/page-view-fit-width |
| `3837e0b64da` | 2026-11-30 | pages: paint the anchored zoom immediately and support floating scrollbars |
| `b2974fdc0e3` | 2026-11-30 | Merge the PdfCraft page zoom and scrollbar fixes into current framework |
| `6afe03f5b6d` | 2026-11-30 | pages: retain docked scrollbar sizing and exercise both floating thumbs |
| `17612a595b7` | 2026-11-30 | Preserve current document geometry in the page scrollbar backport |
| `00be8552ed6` | 2026-11-30 | Cause: on current main the `cos` integration tests are built into `craft |
| `1e321ca65c7` | 2026-11-30 | Merge pull request #4488 from storytold/fix/page-zoom-first-frame |
| `1e2010ad1e8` | 2026-11-30 | Merge main into fix/dialog-fits-window-scrolls |
| `3093928272f` | 2026-11-30 | ui: inset titled dock headers and allow text tabs to match menu labels |
| `d5b0c02a409` | 2026-11-30 | Merge the PdfCraft dock title and toolbar type fixes |
| `a6b9e568f85` | 2026-11-30 | Paint neighboring pasteboard tiles without seams |
| `d4a504b054e` | 2026-11-30 | pdf: bound pattern shadings to the rendered cell |
| `b18a80ec2f4` | 2026-11-30 | Merge commit 'd4a504b054e565fc3e87e3b7c6fae34458c32806' into fix/shading-inside-pattern-cells |
| `81f6bce6b2a` | 2026-11-30 | Open native dialogs on the owner's monitor and let the OS move them |
| `22c98087bad` | 2026-11-30 | Place overlays using the actual monitor and dim the full modal region |
| `29c6a28d668` | 2026-11-30 | rails: preserve the Edit toolbar button's activation in the rail output |
| `da37fe05fa0` | 2026-11-30 | Switch the flyout binding when its neighboring dock tab is clicked |
| `ddb7340bacb` | 2026-11-30 | fix(pptx): preserve font subset preference (#3410) |
| `92de4bcc6d1` | 2026-11-30 | rails: backport docked button responses on replay from 47d6a3e09 |
| `4b627d07fac` | 2026-11-30 | Retain coverage of activating the toolbar editor on the release branch |
| `898f179e361` | 2026-11-30 | Record the narrow backport of the existing docked rail response fix |
| `9b96acd30cb` | 2026-11-30 | Keep icon textures alive while recorded paint can replay them |
| `d5cdd69da94` | 2026-11-30 | Populate Character horizontal and vertical scale preset menus |
| `1402435ea07` | 2026-11-30 | Merge pull request #4489 from storytold/fix/dock-title-and-menu-type |
| `9f2278f1d94` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/shading-inside-pattern-cells |
| `d489319ea12` | 2026-11-30 | Merge pull request #4484 from dotCooCoo/fix/ui-widgets-number-rule-test-lint |
| `59b2730bb8a` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/shading-inside-pattern-cells |
| `f31beb26d4b` | 2026-11-30 | Place overlays using the actual monitor and dim the full modal region |
| `8aa1d255d92` | 2026-11-30 | window: cover an offset portrait display at mixed DPI |
| `63b57f76083` | 2026-11-30 | Exercise both Character scale dropdowns through pointer clicks |
| `cbda6a305a8` | 2026-11-30 | Consume headless fixture texture deltas and format Character presets |
| `2701c97af74` | 2026-11-30 | Merge commit '8aa1d255d92941130e2b83967df9480f44323ac5' into fix/pdfcraft-portrait-work-area-provenance |
| `e08876e6469` | 2026-11-30 | Skip drawing a PDF form when inherited clips leave no paintable area |
| `1afc2e1f0af` | 2026-11-30 | Merge commit 'e08876e6469a15bd3e9846846dde7f2621edec07' into fix/vectorcraft-framework-app-main |
| `924e030a206` | 2026-11-30 | WIP: a dropdown pick in a floating panel's own window takes effect (photocraft#17190) |
| `43f0909c274` | 2026-11-30 | Merge pull request #4491 from storytold/fix/shading-inside-pattern-cells |
| `b14d963e657` | 2026-11-30 | Test inherited clipping bounds with the pinned kurbo geometry |
| `30c3e72f474` | 2026-11-30 | Merge commit 'b14d963e6' into fix/vectorcraft-framework-app-main |
| `f9038a1b735` | 2026-11-30 | Merge pull request #4494 from storytold/fix/dock-rail-edit-response |
| `002121f7ab4` | 2026-11-30 | Merge pull request #1326 |
| `c1e813cd405` | 2026-11-30 | Align page rasters and their hit geometry to physical pixel boundaries |
| `32b994f64cb` | 2026-11-30 | Merge physical pixel alignment for page rasters and hit geometry |
| `517bb2106a2` | 2026-11-30 | Exercise the clipped form with the interpreter device fixture |
| `c522b138314` | 2026-11-30 | Merge commit '517bb2106a2a1695a24e989258aad8de5859c963' into fix/vectorcraft-framework-app-main |
| `901999c6d4f` | 2026-11-30 | Merge pull request #4506 from storytold/fix/pdfcraft-portrait-work-area-provenance |
| `035a2e669dd` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/vectorcraft-framework-app-main |
| `1649d831903` | 2026-11-30 | Merge craft-libs main (901999c6d) into the port's framework |
| `2e39c9ed84d` | 2026-11-30 | Merge pull request #4509 from storytold/integration-craft-libs-20261130-5 |
| `24e9069fb2e` | 2026-11-30 | Keep a popup window's layer out of replayed records (photocraft#17190) |
| `e20fa1cfd1e` | 2026-11-30 | Merge branch 'pr-4420' into fix4423 |
| `3ff7d694ef8` | 2026-11-30 | Run icon lifetime and dialog placement checks through the registered UI integration suite |
| `53eb679f12b` | 2026-11-30 | Merge commit '3ff7d694ef8208ef0020871faf5b496aa49a0479' into fix/vectorcraft-framework-app-main |
| `164744252ba` | 2026-11-30 | Reflow document print settings and preview instead of clipping the paper |
| `309a2a76165` | 2026-11-30 | Merge pull request #4419 from dotCooCoo/fix/image-codecs-tiff-off-ci |
| `aa5146e4a43` | 2026-11-30 | Merge pull request #4418 from dotCooCoo/fix/svg-empty-group-metadata |
| `b46ac678842` | 2026-11-30 | Merge pull request #4420 from dotCooCoo/fix/mxf-clip-edit-unit-limit |
| `775c926900c` | 2026-11-30 | Merge pull request #4453 from dotCooCoo/fix/alt-code-entry-switch-main |
| `c995fc73be0` | 2026-11-30 | Merge pull request #4416 from dotCooCoo/fix/ui-contract-key-release-intent |
| `d20d453e936` | 2026-11-30 | Merge pull request #4422 from dotCooCoo/fix/footer-probe-leading-state |
| `62e48cdade4` | 2026-11-30 | Merge the responsive document print-preview layout |
| `4651885fb49` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix4423 |
| `a0ef2c7bb33` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix4370 |
| `417555f5267` | 2026-11-30 | Integrate current framework main before IME validation |
| `ccd83fc3277` | 2026-11-30 | Cover IME deletion with a reversed selection |
| `814581fb34d` | 2026-11-30 | Give the print settings grid a static column definition |
| `fe0a786ee3f` | 2026-11-30 | Use static document columns in both framework lines |
| `2d035c72d39` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/pdfcraft-main-sharp-pages |
| `58848ba9c62` | 2026-11-30 | media: MXF recovery keeps every frame slot when one slot alone holds a picture |
| `b2957e937a9` | 2026-11-30 | Merge commit '2d035c72d' into fix/pdfcraft-main-print-preview |
| `dce04edd592` | 2026-11-30 | Support square color samples and light floating tool palettes |
| `f009edf9c4f` | 2026-11-30 | Offer monochrome selection and hand pointers and an open drawing crosshair |
| `b908af051ef` | 2026-11-30 | Merge commit 'f009edf9c4fac2e9a790a89c16244af9e9ff7ea3' into fix/vectorcraft-framework-app-main |
| `1d7beeb45ba` | 2026-11-30 | Use the built-in secondary variant for the palette style trial |
| `4d845d18f67` | 2026-11-30 | Merge commit '1d7beeb45ba01520de7a948ecbbb560d8f239c8b' into fix/vectorcraft-framework-app-main |
| `6ef0d9d6963` | 2026-11-30 | Format the print dialog imports |
| `898fe0a8171` | 2026-11-30 | media: MXF recovery drops a picture track whose only picture is truncated |
| `b5a3ff6234a` | 2026-11-30 | ui-contract: GridCrowding::Dense's doc names the step, not the private DENSE_STEP (rustdoc private-intra-doc-links) |
| `fa3b81533b9` | 2026-11-30 | Backport worker-safe repaint requests for startup and document background jobs |
| `df68acad0db` | 2026-11-30 | Exercise background repaint while the UI owns the active pass |
| `d67c730e2e7` | 2026-11-30 | Connect the release backport of the existing worker repaint correction |
| `12f845a7769` | 2026-11-30 | Read RGBA cursor pixels as fixed-size arrays |
| `9501cf2ebe3` | 2026-11-30 | Merge commit '12f845a776969a49e571b5622f08fe2839380a39' into fix/vectorcraft-framework-app-main |
| `4ed3d95b0f2` | 2026-11-30 | Keep popup windows of a floating panel open and hovered (photocraft#17190) |
| `df2bc6ba60f` | 2026-11-30 | Use the current sheet builder in the mainline print regression |
| `cbef41d7bbb` | 2026-11-30 | Render opted-in tool pointers at design size in black with a white edge |
| `8bc88aacb94` | 2026-11-30 | Merge pull request #4423 from dotCooCoo/fix/mxf-ambiguous-unlinked-candidates |
| `a5669ed2f1b` | 2026-11-30 | Merge pull request #4370 from dotCooCoo/fix/dialog-fits-window-scrolls |
| `97b13b0518f` | 2026-11-30 | Format the monochrome tool cursor cases |
| `82ae5969349` | 2026-11-30 | Merge pull request #4278 from dylanmtaylor/port/deckcraft |
| `96163f02fd7` | 2026-11-30 | Popups: a menu whose opener goes away no longer reopens when it comes back (#3441) |
| `a774bdfafa6` | 2026-11-30 | Document fixed monochrome pointer ink and use a neutral texture fixture |
| `eae441dd80b` | 2026-11-30 | Merge pull request #4512 from storytold/fix/pdfcraft-main-sharp-pages |
| `fe78feba82f` | 2026-11-30 | List the dedicated monochrome drawing cursor palette in design exceptions |
| `4013289001f` | 2026-11-30 | Merge pull request #4490 from storytold/fix/vectorcraft-0251-framework |
| `a9761033ecd` | 2026-11-30 | Keep print preview visible beside tall localized options |
| `9666c6f2fef` | 2026-11-30 | Merge pull request #4525 from storytold/fix/pdfcraft-main-print-preview |
| `dfde67c57b9` | 2026-11-30 | Merge pull request #3529 from storytold/lightcraft-pr/fw-click-back |
| `8351dd3dfce` | 2026-11-30 | Merge pull request #3451 from storytold/lightcraft-pr/fw-ime-delete |
| `83fa9a5dbab` | 2026-11-30 | Merge pull request #4508 from davidmann4/fix/photocraft-17190-floating-dropdown |
| `4d224ac80b8` | 2026-11-30 | Merge pull request #4539 from storytold/fix/pdfcraft-print-visible-both-axes |
| `c8e5543244f` | 2026-11-30 | Pointer-move gate: read the top modal layer through the egui runtime |
| `f87d9229d12` | 2026-11-30 | menu: the import review takes the browsing header's room, so a short window keeps its buttons in view |
| `f0ae2902630` | 2026-12-01 | Merge pull request #4555 from dotCooCoo/fix/pointer-modal-layer-runtime |
| `cb9623fcc1d` | 2026-12-01 | Merge pull request #4557 from dotCooCoo/fix/shortcuts-review-short-window-pin |
| `a83c3b4e348` | 2026-12-01 | Merge pull request #2950 from dotCooCoo/feat/craft-raster3d-aux-outputs |

## photocraft

`006b03388..1553cd3c9`: 315 commits, 160 of them non-merge, merged as `9c4bb7238`.

| commit | date | subject |
|---|---|---|
| `2eec35506` | 2026-10-30 | Tests: CMYK proptest regression seeds run again |
| `ad06c1e33` | 2026-11-01 | Merge main into fix/cmyk-proptest-regressions-path |
| `9ab6fb056` | 2026-11-07 | fix(engine): a rectangular Perspective Crop keeps shape and fill layers (#11800) |
| `fd19b63c4` | 2026-11-07 | fix(engine): measure the wand's Tolerance in the document's channels |
| `994978862` | 2026-11-07 | fix(engine): the wand measures a CMYK document's Tolerance on its inks |
| `49b88900a` | 2026-11-07 | Merge remote-tracking branch 'upstream/main' into fix/wand-document-channels-11785 |
| `ba6ae336f` | 2026-11-07 | Regenerate the scorecard after merging main |
| `1b3312fd8` | 2026-11-07 | Brush Preset picker: Size and Hardness take whole numbers and alert when out of range |
| `9bd5ec436` | 2026-11-07 | Merge remote-tracking branch 'origin/main' into HEAD |
| `988ed15c0` | 2026-11-08 | Merge remote-tracking branch 'origin/main' into pr-11855 |
| `1db2f861f` | 2026-11-08 | Perspective Crop #11855: rounding-safe rectangle test, stroke scaling, vector masks on skewed quads |
| `29432a9f9` | 2026-11-11 | Merge remote-tracking branch 'origin/main' into HEAD |
| `de1a5da09` | 2026-11-11 | Merge origin/main into #11882 (Magic Wand in the document's channels) |
| `35045e3fb` | 2026-11-11 | #11882: opaque grayscale ramp in the wand tests; Magic Wand params name the Sample All Layers case |
| `27234f0ca` | 2026-11-12 | Merge main into fix/cmyk-proptest-regressions-path |
| `d91a70fcd` | 2026-11-13 | Merge main into fix/cmyk-proptest-regressions-path |
| `41d83b9e6` | 2026-11-13 | Merge main into fix/cmyk-proptest-regressions-path |
| `07aa2d085` | 2026-11-13 | perf(algo): bound the f32 staging bands of the stored-levels reader |
| `181b61719` | 2026-11-13 | Merge main into fix/cmyk-proptest-regressions-path |
| `a6c1c6af7` | 2026-11-14 | Merge main into fix/cmyk-proptest-regressions-path |
| `4a8ee119e` | 2026-11-14 | Merge upstream/main into fix/wand-document-channels-11785 |
| `e2e40c230` | 2026-11-14 | Port the Paint Bucket match rule into the channel-generic wand fill |
| `633790221` | 2026-11-15 | fix(ui-egui): require at least two files in Load Files into Stack dialog (#14000) |
| `61b8c3447` | 2026-11-14 | Merge main into fix/cmyk-proptest-regressions-path |
| `0de1ba32c` | 2026-11-15 | style(ui-egui): format two-file stack dialog test |
| `9e4326794` | 2026-11-15 | Merge upstream/main into fix/wand-document-channels-11785 |
| `a66553308` | 2026-11-15 | Merge main into fix/11817-picker-integer-alert |
| `e03ea87ba` | 2026-11-15 | fix(ui): Reset Tool gives Color Replacement a 13 px hard tip at 25 % spacing (#11932) |
| `04f4d58f5` | 2026-11-15 | Merge main into fix/11817-picker-integer-alert |
| `70a0eb975` | 2026-11-14 | Warp: the style menu starts at Custom, grouped as the reference, with an icon per style (#12500) |
| `571416613` | 2026-11-14 | Warp on type: opens as Arc 0 with no mesh, Split hidden, Grid greyed, Custom greyed in the list (#12499) |
| `864c2fb3c` | 2026-11-14 | Dropdown with icons: a keyboard step onto a disabled row keeps the value (CodeRabbit on dropdown.rs:132) |
| `722bb81c9` | 2026-11-14 | Warp: re-entering a smart object warped with a preset shows that preset (#12491) |
| `22b11bffd` | 2026-11-14 | Warp: the arc family opens as its mesh under an uneven scale (CodeRabbit on warp_cmds.rs:95) |
| `09804a1ad` | 2026-11-14 | Warp: test that an uneven scale previews the shape the canvas shows |
| `9845156ca` | 2026-11-14 | Quick Selection: transparency is an edge for the cut on a layer (#12921) |
| `62b246492` | 2026-11-14 | Quick Selection: transparency is an edge only on a layer's own pixels (CodeRabbit on smartselect_cmds.rs:138) |
| `851e48c06` | 2026-11-14 | Quick Selection: the cut applies to the sampled 8-bit RGB layer only (CodeRabbit on smartselect_cmds.rs:139, :140, :144) |
| `2f5375db9` | 2026-11-14 | Magic Wand: Sample Size option, Point Sample up to 101 by 101 Average (#11777) |
| `0bc764251` | 2026-11-16 | Merge upstream/main into fix/wand-document-channels-11785 |
| `1a38b4c9f` | 2026-11-15 | Merge main into fix/cmyk-proptest-regressions-path |
| `e1ff26f90` | 2026-11-16 | Merge upstream/main into fix/wand-document-channels-11785 |
| `c57eb974c` | 2026-11-16 | Merge main to pick up upstream CI test fixes |
| `3acce8fc9` | 2026-11-16 | Merge remote-tracking branch 'origin/main' into fix/14000-load-stack-needs-two-files |
| `77b53b071` | 2026-11-14 | Canvas menu: a right-click menu acts only on the document it was opened on (#12359) |
| `0cbb44f9a` | 2026-11-16 | cargo fmt after rebasing #14831 onto main (module order) |
| `63f123d84` | 2026-11-16 | Merge branch 'main' into fix/color-replacement-reset-tip-11932 |
| `3fb31e686` | 2026-11-17 | Merge remote-tracking branch 'origin/main' into fix/color-replacement-reset-tip-11932 |
| `7cd3029db` | 2026-11-17 | Merge remote-tracking branch 'origin/main' into fix/color-replacement-reset-tip-11932 |
| `d69dab1ad` | 2026-11-17 | Group from Layers: keep clip groups whole (#14713) |
| `f4722c5d7` | 2026-11-17 | Group from Layers: test that undo restores a released clipping flag (#14713) |
| `61309ba38` | 2026-11-18 | Merge main into fix/cmyk-proptest-regressions-path |
| `1bb882c98` | 2026-11-18 | Merge main into fix/cmyk-proptest-regressions-path |
| `cb6bf4b17` | 2026-11-18 | Merge remote-tracking branch 'origin/main' into fix/color-replacement-reset-tip-11932 |
| `2bd4a0a6d` | 2026-11-18 | test(ui-egui): color replacement reset tip tests take the boxed app main's PhotocraftApp::new returns |
| `97de98dcd` | 2026-11-18 | perf(algo): keep the RGBA wand fill the Paint Bucket and Magic Eraser share |
| `5bd374d6c` | 2026-11-18 | Merge main into fix/cmyk-proptest-regressions-path |
| `50e869804` | 2026-11-18 | Rerun CI |
| `e5978540d` | 2026-11-18 | Merge main into fix/cmyk-proptest-regressions-path |
| `40460b499` | 2026-11-19 | Merge upstream/main into fix/wand-document-channels-11785 |
| `657a8c7a2` | 2026-11-19 | Merge remote-tracking branch 'origin/main' into fix/color-replacement-reset-tip-11932 |
| `b68939064` | 2026-11-19 | Merge remote-tracking branch 'origin/main' into fix/color-replacement-reset-tip-11932 |
| `3a731de6e` | 2026-11-20 | Merge upstream/main into fix/wand-document-channels-11785 |
| `404cdb773` | 2026-11-20 | Merge main into fix/cmyk-proptest-regressions-path |
| `a6129bec3` | 2026-11-20 | Merge main into fix/cmyk-proptest-regressions-path |
| `3664e32a9` | 2026-11-23 | Artboard from Layers: OK makes the Artboard tool current (#14579) |
| `12d5e162d` | 2026-11-23 | Merge main into fix/cmyk-proptest-regressions-path |
| `d82adfae0` | 2026-11-24 | Color Lookup: Data Order and Table Order for .cube files |
| `8a549a98e` | 2026-11-24 | Options bar: a test that the brush size under the tip lies inside the bar (#16340) |
| `755a8ba3a` | 2026-11-24 | no-mistakes(review): Compare brush field height to a one-line control |
| `c8e147a5e` | 2026-11-24 | no-mistakes(test): Require the brush field to sit on the bar's middle |
| `3c98cbed1` | 2026-11-24 | no-mistakes(document): Rustfmt the brush size options bar regression test |
| `8cf2ddb0f` | 2026-11-25 | Color Lookup: no orders for a LUT read by Load 3D LUT… |
| `adce4dae7` | 2026-11-25 | Color Lookup: an explicit LUT Format decides the orders |
| `f5a25ea60` | 2026-11-25 | Show the Freeform Pen nib over the canvas |
| `def47f37c` | 2026-11-25 | Layers panel: Ctrl+click on a group's folder icon loads no selection |
| `db74040b3` | 2026-11-25 | Layers panel: the group Ctrl+click test starts from a selection |
| `a6b4d2980` | 2026-11-26 | fix(history): default History Brush source is the open snapshot (#12845) |
| `cc51cd4de` | 2026-11-26 | fix(history): follow the history when it moves the source record |
| `474d3ee06` | 2026-11-26 | test(history): cover the CLI report and the tools that share the source (#12845) |
| `05429b751` | 2026-11-27 | Merge main into feat/color-lookup-data-table-order-14423 |
| `606bea666` | 2026-11-28 | Color Lookup: show the orders for .cube text given with no file name |
| `3bfd6c9b3` | 2026-11-28 | Cover the Apply Image Mask menu separators (#16724) |
| `ea67b975d` | 2026-11-28 | Separate the choices in Apply Image Mask menus (#16724) |
| `1ce60954c` | 2026-11-28 | Layers: a vector mask thumbnail's right-click menu (#16781) |
| `6f5293e3c` | 2026-11-28 | test(history-brush): make the re-set source recovery checks prove the paint |
| `07b1589f0` | 2026-11-28 | fix(history): a duplicated copy cites the state it starts on (#12845) |
| `0ba490828` | 2026-11-28 | fix(history): keep the duplicate source pin clear of main's #14680 hunk |
| `f9e1c2fa4` | 2026-11-28 | fix(compose): honour Anti-aliased for a Gaussian or Ring Satin (#14984) |
| `6db3ac0cf` | 2026-11-28 | Layers: a layer mask dropped on a masked layer asks Replace Layer Mask? (#16787) |
| `dcaf13143` | 2026-11-28 | Layers: the mask drop test expects the Replace Layer Mask? question on a masked row (#16787) |
| `99d31e5e1` | 2026-11-28 | Make Texture Depth Fade grow into the pattern |
| `140cad3dc` | 2026-11-28 | Apply hosted formatting to the texture depth test |
| `bb6180e40` | 2026-11-28 | Honor Show Tooltips preferences in the Craft UI runtime |
| `eb554b23a` | 2026-11-28 | Integrate current main so required brush CI can run |
| `aa2947d09` | 2026-11-28 | Merge main into #14788: two-file rule on the craft form dialog |
| `49a61ca01` | 2026-11-28 | Merge remote-tracking branch 'origin/main' into pr-15119 |
| `d16a8f8df` | 2026-11-29 | fix(ui): restore layer pixels after leaving Quick Mask (#17564) |
| `7131f6610` | 2026-11-29 | test(ui): report Quick Mask fixture failures without unwrap |
| `e88f20bed` | 2026-11-29 | Hold a legacy Brightness/Contrast brightness in -100..100 |
| `a651b60fa` | 2026-11-29 | Paint Bucket: the chosen pattern is still chosen after a restart (#17753) |
| `d6539d814` | 2026-11-29 | Window menu: Gradients and the other preset panels are enabled and checked (#17721) |
| `7db0dd052` | 2026-11-29 | Pin craft-libs at storytold/craft-libs#4263's merge commit 955c64f1 |
| `d2ea829cd` | 2026-11-29 | Move the egui and winit fork pins to the commits craft-libs 955c64f1 builds against |
| `b1a33973e` | 2026-11-29 | fix(ui): disable edge resizing on the floating Tools palette |
| `cbca2e010` | 2026-11-29 | WIP: Eyedropper: the sampling ring stays on screen while the button is held (#17931) |
| `94f36d85a` | 2026-11-29 | Tests read shapes inside egui's retained paint chunks |
| `52e97e03c` | 2026-11-29 | Brush resize test: a retained chunk's child is checked under its own clip, intersected with the chunk's |
| `37758c220` | 2026-11-29 | Eyedropper: the sampling ring stays on screen while the button is held (#17931) |
| `018e08cb7` | 2026-11-29 | Merge remote-tracking branch 'origin/main' into HEAD |
| `2a32a2262` | 2026-11-29 | Brush Preset picker: a Size or Hardness typed out of range opens the range alert (#11817) |
| `35312061e` | 2026-11-29 | Preferences: Memory Usage Percent labels itself, so its label shows once |
| `965474be7` | 2026-11-29 | Merge remote-tracking branch 'fork/pin-craft-libs-955c64f' into fix/eyedropper-ring-flicker |
| `eaaf39554` | 2026-11-29 | Pin craft-libs at storytold/craft-libs#4276's merge commit bfd8fec3 (#17931) |
| `9caca9d07` | 2026-11-29 | Custom paper test: the reveal scroll goes up past where the list opened |
| `f27e28645` | 2026-11-29 | Merge #17914's reveal fix into the eyedropper ring branch |
| `874900f90` | 2026-11-29 | Type: name each Anti-Alias History state after its method (#17959) |
| `1f5aa215e` | 2026-11-29 | Merge remote-tracking branch 'origin/main' into pin-craft-libs-955c64f |
| `1d21b8e36` | 2026-11-29 | Pin craft-libs at storytold/craft-libs#4263's merge commit 955c64f1 |
| `eac181658` | 2026-11-29 | Merge main (pin 9ad1dbf1 via #17809) into the 955c64f1 pin |
| `b1f1b4da2` | 2026-11-29 | Merge the branch's earlier fixes, which main (#17809) already carries |
| `ac36619b5` | 2026-11-29 | Merge #17914 (now on main with #17809) into the eyedropper ring branch |
| `ec510c7ac` | 2026-11-29 | Merge #17914's head b1f1b4da (same tree) |
| `53ebd4234` | 2026-11-29 | Adjustment layers: name a settings change "Modify <kind> Layer" in History (#17623) |
| `23d1a505a` | 2026-11-29 | Frame from Layers: "Frame N", the layer's name on its content, "Add Frame to Layers" (#17329) |
| `6f65f2d9e` | 2026-11-29 | Merge main (#14693's Eyedropper Shift-click samplers) into the eyedropper ring branch |
| `8238038ff` | 2026-11-29 | Type: new text takes the active text layer's font and size (#17913) |
| `9687d1d14` | 2026-11-29 | Merge remote-tracking branch 'origin/main' into HEAD |
| `51efd125f` | 2026-11-29 | Merge main (craft-libs pin f0f9bb38 via #11859) into the eyedropper ring branch |
| `810eacbe9` | 2026-11-29 | Pin craft-libs at storytold/craft-libs#4299's merge commit 01bbfa00 (#17952) |
| `768592563` | 2026-11-29 | Brush Preset picker range alert test: show the dialogs, so OK can be pressed |
| `35668afe6` | 2026-11-29 | Frame from Layers: a blank name takes "Frame N" too (#17329) |
| `56e3da4a7` | 2026-11-29 | Merge main into fix/wand-document-channels-11785 |
| `e5245c263` | 2026-11-29 | Merge origin/main into the Perspective Crop vector layers fix |
| `12d27805c` | 2026-11-29 | Merge origin/main into fix/wand-sample-size |
| `5dd939013` | 2026-11-29 | Merge remote-tracking branch 'origin/main' into HEAD |
| `f022cb93a` | 2026-11-29 | Merge main into fix/14713-group-from-layers-clipping-stack |
| `a15af6bef` | 2026-11-29 | WIP: fix two timing-dependent ui-egui tests (#18011) |
| `ebef18697` | 2026-11-29 | Merge remote-tracking branch 'origin/main' into HEAD |
| `d2e29f223` | 2026-11-29 | Magic Wand Sample Size: a clicked pixel unlike the average starts no fill |
| `32bab724d` | 2026-11-29 | Merge remote-tracking branch 'origin/main' into HEAD |
| `520803ea2` | 2026-11-29 | Quick Selection ramp test: click the 120 block (x 280), as the test's name says (CodeRabbit nitpick) |
| `15d6f7333` | 2026-11-29 | Canvas menu: rows of a menu opened on another document list greyed (#12359 review) |
| `6c0b70aa1` | 2026-11-29 | Merge origin/main into fix/warp-type-defaults |
| `80b0026f3` | 2026-11-29 | RAW Defaults: Resolution takes whole numbers from 1 to 999 (#17773) |
| `b22eb7be0` | 2026-11-29 | test(ui): make two timing-dependent tests deterministic (#18011) |
| `903f139c1` | 2026-11-29 | Warp type defaults tests: PhotocraftApp::new already boxes the app |
| `57eb75a0f` | 2026-11-29 | Warp: the smart-object preset tests follow main's transform session |
| `042590eb7` | 2026-11-29 | test(engine-core): build the Perspective Crop vector layer tests on an installed session |
| `7d10e056e` | 2026-11-29 | test(engine-core): start the wand colour-mode tests from an installed session |
| `a3248ceac` | 2026-11-29 | Fill: Script option with Brick Fill (#17428) |
| `83dcfd287` | 2026-11-29 | Canvas menu tests: a switch away closes the menu for good, as main's sync_views does |
| `5c5753212` | 2026-11-29 | Canvas menu: layer-pick and brush-mode rows list greyed on another document too (#12359 review) |
| `8fbc6fa70` | 2026-11-29 | Fill: grey History in Contents when its source does not match (#17464) |
| `81833526e` | 2026-11-29 | Magic Wand Sample Size: paint test pixels directly, leave idle options alone |
| `b697067c6` | 2026-11-29 | Quick Selection composite cut tests: start from crate::session(), which installs the commands in engine-core |
| `39d6c0662` | 2026-11-29 | Fill: open on Foreground Color without a selection (#17461) |
| `86c3e0cfe` | 2026-11-29 | Fill: History on a layer missing from the source clears to transparent (#17465) |
| `b87a7818f` | 2026-11-29 | Warp over type: test the grid decision through show_warp |
| `17340f881` | 2026-11-30 | Magic Wand Sample Size tests: use the session with the commands installed |
| `bc3f33872` | 2026-11-30 | Fill: refuse History when the source has another colour mode or bit depth (#17463) |
| `394b380e4` | 2026-11-30 | Background from Layer: convert the background colour to grey in Grayscale documents |
| `6d698cdea` | 2026-11-30 | Fill: ignore a pattern phase param (#17468) |
| `6db21c79f` | 2026-11-30 | Fill: with no selection, fill the layer's off-canvas pixels too (#17466) |
| `9bc82e63b` | 2026-11-30 | Brick Fill: find every tile that covers a pixel; keep exact colours at zero drift |
| `07ee5d7e8` | 2026-11-30 | Warp grid type test: clear the pass's texture deltas |
| `57e7779ed` | 2026-11-30 | Fill: Color and Foreground Color convert to the Grayscale document's grey (#17469) |
| `aead9765f` | 2026-11-30 | Brick Fill: bound tiles at the scale the placement samples with |
| `28545c69b` | 2026-11-30 | Fill: Bitmap documents get only black or white (#17475) |
| `f1b68ea9b` | 2026-11-30 | Fill: the non-finite phase test now covers Paint Bucket only (#17468) |
| `11be39a05` | 2026-11-30 | Fill: keep alpha channels greyscale in Bitmap documents (#17475) |
| `6382dcc0e` | 2026-11-30 | Merge main into fix/14713-group-from-layers-clipping-stack |
| `3c685af1b` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/17463-fill-history-mode-depth |
| `51c85c8f1` | 2026-11-30 | Test: the Free Transform style test uses a yellow Stroke |
| `8ddbee2c2` | 2026-11-30 | Fill: colour fills in 8-bit Monotone documents take the grey value (#17478) |
| `767a0012d` | 2026-11-29 | RAW Defaults: Resolution alerts when a typed value is clamped and drops a typed comma (#18027) |
| `4e028bc29` | 2026-11-30 | Fill: grey colour-only modes in 8-bit Duotone and Multichannel (#17477) |
| `a70e2a4fa` | 2026-11-30 | Merge #14831 into the merge queue batch |
| `9a1888225` | 2026-11-30 | Merge #15010 into the merge queue batch |
| `085412427` | 2026-11-30 | Merge #14824 into the merge queue batch |
| `3269ba467` | 2026-11-30 | Merge #15012 into the merge queue batch |
| `006a02e49` | 2026-11-30 | Merge #11855 into the merge queue batch |
| `3c2d97d51` | 2026-11-30 | Merge #18012 into the merge queue batch |
| `c4a7664bf` | 2026-11-30 | Merge #14660 into the merge queue batch |
| `68c2c30f7` | 2026-11-30 | Fill: test that a two-ink Duotone greys the same modes (#17477) |
| `2c1cda8c2` | 2026-11-29 | Magic Eraser: Opacity erases with a strength in 255 steps in 8-bit RGB (#18069) |
| `b244007fd` | 2026-11-29 | fix(engine): keep the Background Eraser's brush tip in a tool preset (#18061) |
| `2731e6012` | 2026-11-30 | Fill: Quick Mask colour fills in Grayscale, CMYK and Lab take the grey profile's value (#17487) |
| `4c8b12c5f` | 2026-11-30 | Merge queue batch #18040: #14831, #15010, #14824, #15012, #11855, #18012, #14660 |
| `0bcc37105` | 2026-11-30 | Fill: refuse unsupported Quick Mask fill options (#17489) |
| `dbcfe21d7` | 2026-11-30 | Merge main into fix/wand-document-channels-11785 |
| `2f4b98231` | 2026-11-29 | Background Eraser: Reset Tool keeps Pressure for Size (#18058) |
| `2b08d14fb` | 2026-11-30 | Quick Mask: warn when leaving with nothing selected (#17492) |
| `5e1884e8b` | 2026-11-29 | fix(paint): refuse the Background Eraser on any partial channel target (#18096) |
| `dce12a9e5` | 2026-11-29 | Move tool: a move refused by a locked linked layer says so (#18139) |
| `d2d5d2379` | 2026-11-29 | Magic Eraser: the unmeasured lock cases keep Opacity / 100 (#18069) |
| `b0a22998e` | 2026-11-30 | Warp: grey Remove Warp Split until an inner anchor is picked (#12942) |
| `74105dac1` | 2026-11-29 | fix(ui): show the Background Eraser's pen warning next to the control that needs it (#18059) |
| `97174cc7b` | 2026-11-30 | Rebuild the menu model when the Warp grid's pick changes (#12942) |
| `8c5372c37` | 2026-11-30 | Move tool: a locked layer selected with its group keeps the layer-is-locked alert (#18139) |
| `34d0a4dbc` | 2026-11-30 | Background Eraser: show the Opacity row in the resize readout |
| `19b49b8ac` | 2026-11-30 | Warp: hard outline when Image Interpolation is Nearest Neighbor (#17578) |
| `74caf38e3` | 2026-11-30 | Eraser Block mode keeps its square with Caps Lock on |
| `6b6fee4e8` | 2026-11-30 | fix(automation): align MCP discovery and validate canvas edits |
| `02a54d237` | 2026-11-30 | Warp: keep the antialiased outline outside 8/16 bit RGB (#17578) |
| `f1b39135a` | 2026-11-30 | Eraser Block Caps Lock test: drop an unneeded mut |
| `6f5b30962` | 2026-11-30 | Color panel shows one K slider while an alpha channel is targeted |
| `6617c73d6` | 2026-11-30 | Gradient tool: arrow next to the options-bar preview opens the preset picker (#12199) |
| `48a0dbfc6` | 2026-11-30 | Gradient picker tests: a missing gear row fails the test |
| `754d70296` | 2026-11-30 | Merge #16628 into the merge queue batch |
| `75a785ea0` | 2026-11-30 | Merge #17273 into the merge queue batch |
| `b0a8b9ad7` | 2026-11-30 | Merge #17290 into the merge queue batch |
| `76c03b7dd` | 2026-11-30 | Merge #17138 into the merge queue batch |
| `a14f81d90` | 2026-11-30 | Merge #17341 into the merge queue batch |
| `9b5eee733` | 2026-11-30 | Merge #17354 into the merge queue batch |
| `66a3a62f7` | 2026-11-30 | Merge #17382 into the merge queue batch |
| `fc4c5f8cb` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into pin/craft-libs-4299 |
| `839612932` | 2026-11-30 | Open Measurement Scale on Custom with Pixel Length focused |
| `554558d7d` | 2026-11-30 | WIP: split the psd-tools mutation sweep into four parts (#18259) |
| `291541dfb` | 2026-11-30 | A window move runs no frame (#18000) |
| `ca1644b48` | 2026-11-30 | Pin craft-libs at storytold/craft-libs#4383's merge commit 2680a3b3 |
| `c92a017a2` | 2026-11-30 | Split the psd-tools mutation sweep into four parts (#18259) |
| `c1ab94334` | 2026-11-30 | Retry CI after Windows canvas page-order failure |
| `b98790da7` | 2026-11-30 | Merge queue batch #18134: #16628, #17273, #17290, #17138, #17341, #17354, #17382 |
| `904683cf4` | 2026-11-30 | Merge #14788 into the merge queue batch |
| `bdeb526e5` | 2026-11-30 | Merge #15119 into the merge queue batch |
| `471f9a817` | 2026-11-30 | Merge #16516 into the merge queue batch |
| `5d2ef8663` | 2026-11-30 | Merge #16904 into the merge queue batch |
| `5ed5ecdd0` | 2026-11-30 | Merge #16987 into the merge queue batch |
| `a70e5576e` | 2026-11-30 | Merge #17049 into the merge queue batch |
| `693076a37` | 2026-11-30 | Merge #17444 into the merge queue batch |
| `fd3c21f82` | 2026-11-30 | Merge #17587 into the merge queue batch |
| `84455d21e` | 2026-11-30 | Merge #17763 into the merge queue batch |
| `f42e0c1fb` | 2026-11-30 | Merge #17882 into the merge queue batch |
| `ba2345fbc` | 2026-11-30 | Merge #15954 into the merge queue batch |
| `f0e082247` | 2026-11-30 | Merge #17973 into the merge queue batch |
| `e0aa5defc` | 2026-11-30 | Merge #17975 into the merge queue batch |
| `c9432628d` | 2026-11-30 | Merge #17990 into the merge queue batch |
| `1ca4bc11f` | 2026-11-30 | Merge #15523 into the merge queue batch |
| `12270525a` | 2026-11-30 | Merge #18017 into the merge queue batch |
| `a483566a8` | 2026-11-30 | Merge #17932 into the merge queue batch |
| `05a7036b0` | 2026-11-30 | Merge #18215 into the merge queue batch |
| `d6f4d304d` | 2026-11-30 | Merge #18206 into the merge queue batch |
| `286353c91` | 2026-11-30 | Merge #18199 into the merge queue batch |
| `cec1af092` | 2026-11-30 | Merge #18172 into the merge queue batch |
| `37ce0c730` | 2026-11-30 | Merge pull request #18307 from davidmann4/mq-batch-b98790da-mx35kt4e |
| `24272a529` | 2026-11-30 | Art History Brush: keep pressure toggles on Reset Tool (#18335) |
| `74807a922` | 2026-11-30 | Expand groups made from one layer with Group from Layers |
| `d398842d6` | 2026-11-30 | Merge pull request #18260 from davidmann4/fix/nightly-psd-tools-mutations-split |
| `f1f90bd4c` | 2026-11-30 | nightly: add aiongg to the manual actors |
| `0ec46b140` | 2026-11-30 | Merge pull request #18362 from aiongg/nightly-manual-actor |
| `2d7659c51` | 2026-11-30 | Retry CI after Linux GPU adapter timeouts |
| `300cd2a53` | 2026-11-30 | WIP: Crop frame only on the active document (#18368) |
| `cf0967d8b` | 2026-11-30 | Merge #17996 into the merge queue batch |
| `eb1819ffe` | 2026-11-30 | Merge #17976 into the merge queue batch |
| `0fd2ac88f` | 2026-11-30 | Merge #18126 into the merge queue batch |
| `2556678e2` | 2026-11-30 | Merge #18048 into the merge queue batch |
| `0f873c6ba` | 2026-11-30 | Merge #18042 into the merge queue batch |
| `8b94e3e17` | 2026-11-30 | Merge #18037 into the merge queue batch |
| `47bf66d67` | 2026-11-30 | Merge #18032 into the merge queue batch |
| `d6bf92e53` | 2026-11-30 | Merge #18031 into the merge queue batch |
| `1039bd2b3` | 2026-11-30 | Merge #18016 into the merge queue batch |
| `42831e0f2` | 2026-11-30 | Merge #18015 into the merge queue batch |
| `2016c78a5` | 2026-11-30 | Merge #18210 into the merge queue batch |
| `483549ce3` | 2026-11-30 | Merge #18056 into the merge queue batch |
| `5be7bafa2` | 2026-11-30 | Merge #18104 into the merge queue batch |
| `86b1ce071` | 2026-11-30 | Merge #18159 into the merge queue batch |
| `d113262ef` | 2026-11-30 | Merge #18149 into the merge queue batch |
| `18ae9b22b` | 2026-11-30 | Merge #18093 into the merge queue batch |
| `fdddb30a7` | 2026-11-30 | Merge #18204 into the merge queue batch |
| `122b9f0cb` | 2026-11-30 | Merge #18184 into the merge queue batch |
| `967b8aa08` | 2026-11-30 | Merge #18214 into the merge queue batch |
| `2f24b2d69` | 2026-11-30 | Merge #18217 into the merge queue batch |
| `65c10a56c` | 2026-11-30 | Merge #18255 into the merge queue batch |
| `db015771b` | 2026-11-30 | Crop frame only on the active document (#18368) |
| `6366303ac` | 2026-11-30 | Disable Save for Web for 32-bit and Multichannel documents |
| `25cf37a50` | 2026-11-30 | Preserve float-depth palette export regression coverage |
| `a8f0143b0` | 2026-11-30 | fix(automation): keep crops past the canvas working in gated sessions |
| `95b410669` | 2026-11-30 | Merge pull request #18358 from davidmann4/mq-batch-37ce0c73-mx39y2zt |
| `fc177b03c` | 2026-11-30 | Move tool: show W and H beside the pointer while drawing the layer marquee (#18162) |
| `e0ccf638c` | 2026-11-30 | Layer Align: name each History state after its entry (#18283) |
| `66550bff7` | 2026-11-30 | Pin craft-libs at storytold/craft-libs#4508: dropdowns and menus work in a panel's own window (#17190) |
| `4aaef1b3c` | 2026-11-30 | Merge #18207 into the merge queue batch |
| `e7232ae6a` | 2026-11-30 | Merge #18345 into the merge queue batch |
| `d83b11f03` | 2026-11-30 | Merge main into fix/17464-fill-history-greyed |
| `3b2ca66a1` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/17487-quick-mask-fill-gray-modes |
| `ccfd278fd` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/17465-fill-history-missing-layer |
| `06415bb6a` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into fix/17428-fill-script-brick-fill |
| `71cc84045` | 2026-11-30 | Open Select Data Points from a checked Custom submenu item |
| `1fac003ba` | 2026-11-30 | Merge queue batch #18387: #18207, #18345 |
| `9a84038d7` | 2026-11-30 | Merge pull request #18385 from davidmann4/fix/17190-floating-dropdown |
| `7e28e68a9` | 2026-11-30 | Merge pull request #18386 from davidmann4/perf/window-move-no-pass-18000 |
| `71001a793` | 2026-11-30 | Merge pull request #18369 from davidmann4/fix/crop-frame-active-document |
| `57b391852` | 2026-11-30 | Merge pull request #18292 from davidmann4/fix/18208-headless-mcp-discovery |
| `3dedcc6da` | 2026-11-30 | Merge pull request #18013 from davidmann4/fix/17428-fill-script-brick-fill |
| `00eede382` | 2026-11-30 | Merge #18098 into the merge queue batch |
| `86a13c114` | 2026-11-30 | Merge #10431 into the merge queue batch |
| `e9d2bccd1` | 2026-11-30 | Merge #17693 into the merge queue batch |
| `13319475b` | 2026-11-30 | Merge #11882 into the merge queue batch |
| `719b2fe37` | 2026-11-30 | Merge #18378 into the merge queue batch |
| `9e2d60af2` | 2026-11-30 | Merge #18384 into the merge queue batch |
| `6f91fb094` | 2026-11-30 | Merge main and preserve brush reset pressure settings |
| `f2ed4c6df` | 2026-11-30 | Retry Windows CI after texture page order failure |
| `71bb78174` | 2026-11-30 | Merge remote-tracking branch 'origin/main' into HEAD |
| `93a120630` | 2026-11-30 | Brush Preset picker range alert test: a typed Size fraction is cut off |
| `7118602a2` | 2026-11-30 | Merge queue batch #18394: #18098, #10431, #17693, #11882, #18378, #18384 |
| `bafe706f9` | 2026-11-30 | Merge #18028 into the merge queue batch |
| `6c28867ac` | 2026-11-30 | Merge queue batch #18405: #18028 |
| `99fbbb7cb` | 2026-11-30 | Merge #18014 into the merge queue batch |
| `35d5defc5` | 2026-11-30 | Merge queue batch #18424: #18014 |
| `424e9a551` | 2026-11-30 | Merge #12159 into the merge queue batch |
| `8acc3103e` | 2026-11-30 | Merge #18383 into the merge queue batch |
| `5a8064570` | 2026-11-30 | Merge #18357 into the merge queue batch |
| `7aeb1bf64` | 2026-11-30 | Merge #18393 into the merge queue batch |
| `1553cd3c9` | 2026-11-30 | Merge queue batch #18441: #12159, #18383, #18357, #18393 |

## The measured suites

| repository | command | result |
|---|---|---|
| craft-libs | `cargo nextest run --workspace` | 21,690 passed / 0 failed / 67 skipped (1,070.168 s) |
| craft-libs | 12 crate trials | 3,888 / 3,888 passed (170.694 s) |
| craft-libs | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (2m12s) |
| craft-libs | `cargo fmt --all -- --check` | clean |
| craft-libs | `craft-design-lint` | 28/28 |
| photocraft | `cargo nextest run --workspace` | 17,025 passed / 1 failed / 96 skipped |
| photocraft | `cargo xtask ci lint` | all 9 steps passed |

## The merge audit

Every file upstream changed, checked for the lines upstream has that the merged tree lacks:

```powershell
git -C <repo> diff --name-only <base> <upstream>              # the files upstream changed
git -C <repo> diff --numstat <upstream> <merge> -- <path>     # the lines the merged tree lacks
git -C <repo> diff --numstat <base> <fork> -- <path>          # whether the fork changed it too
```

| repository | upstream-changed files | files where the merge tree lacks upstream lines | of those, files the fork also changed |
|---|---|---|---|
| craft-libs | 719 | 11 | 11 |
| photocraft | 237 | 15 | 15 |

Every such file is one the fork changed in the same range, so each missing line is a line the fork
replaced on purpose. The two largest are `crates/ui-egui/src/canvas/paint_tool.rs` (16 lines: the Quick
Selection inside-drag) and `crates/ui-egui/src/canvas/tools/move_tool.rs` (14 lines: the cross-document
move, #11971). `Cargo.toml` accounts for 42 of photocraft's: the framework pins.

## The one failing trial

`crates/ui-egui/src/lifecycle_tests.rs:57`:

```
lifecycle_tests::queued_input_is_withdrawn_only_when_the_active_document_changes
panicked at crates\ui-egui\src\lifecycle_tests.rs:57:42:
the waiting request is answered: Empty
```

What the trial does: it queues a `ui.key` request through the control channel, runs `file.new` (which
changes the active document), calls `withdraw_stale_input`, polls, and expects a cancellation reply.

Measured facts:

| measured | value |
|---|---|
| the failure reproduces alone | yes: 0 passed / 1 failed, twice per run, in 0.17 s |
| `crates/ui-egui/src/app/control.rs` against upstream | byte-identical (`git diff upstream/main HEAD` empty) |
| `crates/ui-egui/src/control/dispatch.rs` against upstream | byte-identical |
| `crates/ui-contract/src/runtime/focus/policy.rs` with `Input::Pointer` set to `Enter` | the trial still fails |
| `crates/ui-contract/src/runtime/egui/injected.rs`, `runtime/windows/host.rs` against upstream | byte-identical |

So the trial fails on code the fork did not change, and the one fork-side difference that touches Space
(vision: `ActivateKeys::Both` versus `Enter`) does not move the result. `input_queued_for` is set in
`control/dispatch.rs:1188` on the `ui.key` path; the withdrawal reads it at `app/control.rs:103`. Both
files are upstream's.

**What is not proven:** the cause. The trial was not traced further on this round, and it is the one
non-green result reported here. It is recorded as measured, not explained.

## What is not proven

1. The failing trial's cause (above).
2. That no upstream line is lost outside the files upstream changed: the audit only covers those 956
   files (719 + 237), which is every file upstream touched.
3. The suite numbers are from this machine; the 17,025-pass run was not repeated after `fc9736112`, which
   changed a test only.
