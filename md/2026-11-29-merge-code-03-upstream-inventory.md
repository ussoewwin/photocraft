# Upstream inventory and verification

Two ranges: `craft-libs` `075cfdc29..1abc877a4` and `photocraft` `c30e3d397..84263cf4c`.

| range | commits | of which non-merge | listed below |
|---|---|---|---|
| craft-libs | 1384 | 568 | 568 |
| photocraft | 100 | 56 | 56 |

The merge commits themselves are counted, not listed: `git log --oneline --no-merges` lists change
commits only, and every count here is measured with the command beside it.

## craft-libs: 1384 commits over `075cfdc29`, 568 non-merge

```text
1abc877a4 fix(text): Columns dialog draws preset thumbnails and a sample-sized preview (#4025) (#4092)
bd4f24ac1 fix(ui-patterns): a preferences text row takes a placeholder (#4028) (#4091)
7c058a1d2 fix(menu): GalleryFace::rendered gets a checker switch (#4027) (#4059)
1a09c8ad7 ListManager list keeps its height; tabbed Colors dialog's Standard page shows the compare block (storytold/wordcraft#7979, #7984) (#4032)
6e4d50560 fix(theme): a disabled solid button's label reads and the button stays unlike the enabled one (wordcraft#7978) (#4030)
b037b2a6b canvas chrome: corner widgets sit a fixed inset, the compass clears the scroll bars, the ruler corner shows a plus
2e693ebd6 craft-mesh-ops: auto_unwrap rejects triangles listed under two materials
7c05bd4e8 craft-mesh-ops: UvGBuffer bins triangles in one fallible list with a size cap
5d4e8da62 theme: ArtCraft app palettes keep faint text at 4.5:1; dark raised keeps its lift
98e505ca0 craft-mesh-ops: UvGBuffer::new rejects sizes that overflow its texel math
57e941145 theme: faint text reads at 4.5:1 below muted text in every built-in
d6f15b472 Apply review fixes
a0373063f ui-contract: a long Shift+Cmd range looks the selected keys up in a set
6b41fb681 craft-xtask: compare canonical paths in the working-directory test
e6eac94fb ui-contract: a timed repaint off the UI thread reads no pass state (photocraft#17279)
a53930f3e color-ui: a Recent Colors pick drops the rows' kept values in the chip's model
0ca8b8e14 texture: check the HDR side limit in craft-hdr
e52817525 image-codecs: drop each PNG band's spare deflate buffer before joining
aa95babe2 Testkit: fixtures skip or fail through craft_testkit::skip
bba210c37 xtask fetch: escape names in messages, limit parts to 255 bytes, fold sharp S
92ab88d44 craft-testkit: crate docs describe late results and shared rechecks
f41b28a53 craft-testkit: wait_until's limit counts from the start of the call
c85c5c553 automation: a reset connection counts as closed in the control tests
aac294955 linesweeper: allow the horizontal sort charge in the horizontal-scan work test
8f6400a39 craft-cdr: pass the begin-page instruction's end to field_starts
f6c109dc2 ui-contract: run the body's read step once for every container type
0c8208920 ui-contract: run the body's and the editor's per-pass work once for every component type
b0496c253 ui-panels: test a body button's whole frame at the end of the scroll, and a nested child's own child
4c14eb978 Save for Web: Optimize to File Size's OK waits while the size text does not parse
fd675a15d ui-contract: clear a text part's history through the text adapter
a2eab0d9f .af reader: the paragraph matching test counts lookups instead of timing
0d6990ac9 automation: the frozen-clock test server keeps a 30-second socket wait
d974c9bf5 craft-cdr: say which .cmx records give an end, and check sizes in the index test
f62b70ed4 craft-control: the restart test waits for the stopped listener to free its port
a4d1dcba1 Tooltips: require hover on an enabled root
482005a5f craft-cdr: write the .cmx header's page edges and instruction count
94d8ab2f8 craft-cdr: write .cmx colors in the model and value fields too
c99560065 craft-xml: the internal subset search counts what it reads instead of timing
95a66e534 craft-pdf: two cos loading tests count parses and references instead of timing
eb1de27a4 craft-cdr: write the .cmx index, so readers that follow it open the file
02b6bb361 proof: the large MAP test counts lookups instead of CPU time
f07c68996 svg: the ampersand run test counts name bytes instead of timing
2ab9e9fe7 craft-update: the one-installer-at-a-time test holds each installer instead of sleeping
4f779c88f ui-contract: the color range types move to a layer-2 module
3bd5078a3 host: a job can block on its Cancel until it is set
61ba2a3d6 craft-tiff: the missing byte count test counts offset reads instead of timing
99b46c38e dialogs tests: the chooser's service trial waits for the listing's wake, not 400 sleeps of 5 ms
127b7dd43 craft-psd: the long letter run test counts name reads instead of timing
13b688812 cms: the flat-table inversion test counts table reads instead of timing
2e9aabb1a print tests: CUPS deadlines and lpstat limits run on a test clock, helper stages on a handshake
7b29a321a control: the launch tests run on a test clock and wait on the calls instead of on time
b353e7c31 craft-control: the server tests cover the events thread's seat and fail without the leave signal
eacca3973 font-catalog, font-manager: scan and preview tests wait on signals instead of on time
d1c8f31ec craft-control: the server tests wait on its signals and a clock they move instead of on time
178bae917 craft-control: the client tests hold the app's answer on a gate instead of sleeping
ecc26335c kurbo: a tiny quadratic loop keeps its own tangents in the stroker
0c7bc74a1 color-ui: a press off the units cell ends the cell's click run
3fff389bd Retire shortcut conflict confirmation when a holder changes
519a4a781 automation: the control-channel tests wait on the server's signals instead of on time
3bf8cc53f Replace a keyboard shortcut through dialog automation
f7d6305ee control: the agents switch tests drive its polls instead of waiting on time
f8d2aa4a1 keymap: save imported conflict removals as final binding lists
0b48a3fd5 Clear retained number editor state when a field reappears
09889866d Discard number editor history and composition when its target changes
19c3356e7 craft-testkit: deadline limits only catch hangs; wait_until waits on a Signal
0cfac3842 rustfmt: drop the extra blank line in the Art tab test
08525664c kurbo: a stroke skips zero tangents instead of giving NaN
5ee624b38 kurbo: keep a copy of the crates.io 0.13.1 package in vendor/
426cf4b6f draw: TransformBox uses the theme's handle for an unusable host side
0c71ed22f proof: a joined word repeated on purpose is still allowed
1e41166b8 proof: hyphenate Marathi between aksharas
e77608ed0 proof: use indic::is_joiner for words, one copy of the helper
986e0a568 proof: look up a joiner run's next letter once per run
8a5a402f4 proof: keep zero-width joiners inside words
c8fb09b62 color-ui: restore the complete host color when channel edits cancel
fb9dc3785 color-ui: preserve explicit native components in Color panel edits
c889dc0c9 Report and skip nested MaterialX normal maps
468c27735 Fix linesweeper numeric bounds and sweep work accounting
34cc7ba9b Preserve MaterialX graph scope and tangent-space normal semantics
99456f156 Report image connections without usable file values
98422dfab cargo fmt: wrap the merged OpenEntry::new call as rustfmt asks
5be175e47 Validate strict material graph inputs and conversion reports
f0bc1e6f3 Clamp PBR sample coordinates and reject overflowing work
b6ca61534 Test serial and parallel PBR builds through the shared gate
d4171a04d Ignore accessibility actions on disabled collection toggles
272e4685b gpu-device: share the native wgpu instance
cabc6e060 craft: expose GPU device selection through the facade
508cc39fd Preserve PDF sweep limits and narrow geometry
ba2f2a8ed image-codecs: bound TIFF compressed chunks by the allocation limit
565513eab Validate MCP tool results and drain output during shutdown
a919a2de8 Expose video scopes through the craft facade
1bdc485d5 craft: forward texture decoder features
7c57e65bc Correct the vendored linesweeper topology hash
77b42ea1e testkit: fix native helper links in Wasm documentation
d54781d85 audio-dsp: test startup vowels at 16 kHz
48b9770c1 testkit: bound retained notification bytes
284c3a994 testkit: document initialization and failure cleanup
bfd904fb4 audio-dsp: keep noise estimation consistent across startup and mutes
ce2f746e4 testkit: validate MCP replies and stop failed queued writes
bd410233d audio-dsp: preserve held samples and order mute resets
2793c9727 audio-dsp: preserve delayed samples at full wet mix
43bbdb73b audio-dsp: count omitted channels as silence for pitch tracking
50873bbf3 rustfmt: the tooltip line fits on one line
8cd9ec9a5 audio-dsp: reset quiet runs in mute queue order
c76b8b38d audio: reject unsupported SMPTE 302M header channels
9d22eed0b audio-dsp: skip silent envelope analysis and check formant recovery
f6faed117 audio-dsp: clarify parameter timing for queued frames
bbe92d1c7 audio-dsp: preserve resonator state on empty blocks
6bb96280a audio-dsp: document the startup noise estimate limitation
7aa08eb5d audio-dsp: preserve resonator state on empty blocks
05345c06d Dock windows: the `DragBounds` summary says both policies and the default
701132c10 Tooltips: a disabled root still shows its own tooltip (hovered, contained or keyboard), so a disabled button keeps its reason
d46582174 Focus: a Tab from no focus still records which way it went
52a95b976 dock: forward each floating window's events with its own modifiers
2f632704c Preserve Theora pixel aspect ratios in decoded frames
0102723ab Reject zero Theora frame-rate components
a1d2a5ef2 Detect VPlayer files with empty clearing cues
164d888b7 Keep box coordinate interpolation finite at large extents
ba11b1bb1 Reject invalid box primitive dimensions
4ecc6fbf3 Preserve VPlayer clearing cues with space separators
420e2c44a linesweeper: size output-limit checks for slow-asserts
b35e9b8ee Keep all Swatches panel drop placements
693b97c79 Focus: the stop a Tab leaves, and a restoring scope's opener, after an unshown Tab target
5d23448c9 linesweeper: accept closed touch boundaries in sweep checks
552f325de xtask version: retain trailing spaces in path requirements
0cd60063e linesweeper: preserve subnormal gaps in finite overlaps
0a3dd3dcb craft-testkit: harden PNG decoding and keep golden verdicts
61a72f5ad Ogg: Vorbis setup validates codebook references and floor 1 X values
73e2c45a2 xtask version: replace version strings in place, restore the lock before the online retry
f4a967f26 Audio DSP: keep the wet sample at full mix, order the quiet-run reset, track pitch over all channels
335208a61 Control protocol: test that blank lines do not extend the first-request deadline
30fc20765 craft-testkit: write the skip line past the test output capture
0ffdc8436 craft-xtask: send dot segments as written, cap the curl limit, check the destination and archive name first, hash cached files within the limit, and refuse a trailing slash on a file entry
9f56a64b0 Pbr: name the conversion functions without links the default docs build cannot resolve
6195baabe gpu-device: stop linking private items from choose's documentation
c7ffe2678 Rerun CI
e4e8449f5 Rerun CI
659210a25 Rerun CI
795d798de craft-mesh-ops: the crate is the TextureCraft geometry code moved as it is
f48d7da10 craft-xtask: document that the link checks run before the writes
7245ff1d9 Ogg: Vorbis timing skips cut window headers and counts discard from audio packets
218d6d5d9 craft-xtask: report curl size refusals as TooLarge and compose names before folding case
4bdac469e craft-testkit: fail pinned on a folder variable name that cannot be read
b7fa31533 craft-xtask: drop the redundant png_info link target in ico::read docs
c22a0a2f1 linesweeper: SOURCE.json records the hashes of the merged files
2a9447cf9 linesweeper: count the removal scan's walk and fix tests on the merged tree
0265dd5f5 Testkit: an empty table inside name or head no longer fails rename_family
e11c4ad80 ui-contract units: a typed ft names Feet & Inches in a Feet & Inches field
3aa852b09 texture: say that 64-bit TIFF floats are narrowed to f32
267132a12 linesweeper: README.craft.md lists every local change in one table
b58a41387 prepress: flatten tests build on current main
60cc17a9c craft-materialx: warn when read_material_strict leaves out a normalmap scale
6db18d908 craft-testkit: connect and close docs say when the MCP reading thread stops
5eec881c4 craft-pbr: report the mesh extensions a conversion drops; check typed MaterialX values
a82336c70 craft-xtask: refuse fetch names that differ only in Unicode normalization
6c9d4b264 color-ui: say what ColorPanel::recent_models does for a chip without values
3a4427a57 craft-testkit: close waits for the rest of the MCP child's stderr after it exits
fab7546c2 color-ui: a double click on the units cell needs both clicks on the cell
f44fee67b craft-materialx: keep read_material and Value as they were; add read_material_strict
e47f08311 color-ui: ChannelRow::show keeps its return type; show_with_units adds the units cell
bf307d9f0 Flyout order trial: probe the window's foot, the one part clear of the flyout
9ed7f5f86 craft-xtask: read and write the version with toml_edit
4a41cbc24 control: re-export control-protocol's new_token instead of a second copy
2e8fef56d craft-gpu-yuv: take wgpu from the workspace
8bd8f865f craft-gpu-device: try wgpu's fallback adapter after a listed software adapter fails
381417453 craft-testkit: take skrifa from the workspace, behind the font-coverage feature
b3476c545 craft-testkit: skip an unset corpus with skip::skip
379d5747e linesweeper: drop the allocation-counting tests and their allocator
f825dd1b3 craft-testkit: font tests join the crate's one test binary
c0f1c226e craft-texture: sRGB tests check the standard only, under tests/it/
a59865c9a craft-gpu-device: take wgpu from the workspace and forward backend features
fe368e078 ui-canvas rulers: the units menu can offer Feet & Inches beside Feet
d17976c5b Flyout order trial: run the exit fade out before opening the flyout again
16e4310be craft-testkit: do not return an output that links to its temporary file
d81417e8a craft-pdf: name the operator's byte type in the renderer test helper
7500cc939 keys: take the matched press with ? in the clip's hold
f1a17bd13 keys: hold the key a paste's press was made on
16f0fb3e3 keys: say when a disabled hold is declined
90fdaac7b keys: match a clipboard event to a fired press by its typed key
a2c72e420 keys: pass over a hold binding whose command is disabled
c61b38668 Disabled response trial: settle a frame before reading containment
13f6d9a7c Disabled roots: the returned response is never hovered while it is disabled, and a trial pins it
f7ec3a33e Disabled response review: a trial for the popover a disabled opener closes (anchor_gone)
e61e8dab7 Popup-window trials: drop the second right-click trial, which main's native palette trial covers
2c272c2a8 Popup-window trials: import Dismiss from contract::overlay
991a18321 The second trial checks the pointer move before the second right-click
65d0e46e7 Two trials for a layer shown in a popup window
0ed16a7b4 docs: regenerate contract-api.md
49b26204c keys: say why a clip at an ended hold's place is left after the hold
4cc48d87a keys: keep the pass's events when a fired key's hold ends in it
78c988dcf keys: end a fired key's hold at a fresh press wherever the release landed
b656ab4c1 tests: unbind the library's Paste in the clip-place trial
bdf052a5b tests: unbind the library's Paste in the trial that keeps both pastes
9c9822311 color-ui: a double click right of an R, G or B field switches the Color panel's RGB units
46561fbc5 keys: say what the leftover events' places assume of the consumers that take events
c6ecb700a docs: start the leftover_events and frame_step notes with a full sentence
83703a38a keys: put each leftover event back at its own place
c3cc519c0 keys: end a fired key's hold at the press that ends it
56c20c141 keys: keep every clipboard event the pass leaves to the app
0435bea8f docs: regenerate contract-api.md
1299dc7c3 Size number ranges by shaped width
7c78ddc28 A root that reopens during its fade is raised in egui's area order
3632f9764 Focus: a Tab that lands on a stop gone in the same pass goes on through Tab's own entries
32132c307 docs: regenerate contract-api.md
86f19be81 docs: regenerate contract-api.md
d84ed3f2c ui-contract: AppCatalog's doc states when an app's def gives a linked set's command its dispatch
492b656c5 ui-widgets: the display-only trial says why the kept press proves nothing for the keymap's case
d44d61523 ui-shell: the own-set trial hands its empty tables over as function items
750a09535 ui-widgets: the fired command, not the kept press, tells the two display-only cases apart
a678f017c board: a linked set keeps the dispatch it declares when the app adds keys
5c0cee25f ui-widgets: the display-only trial releases J through the fixture's key release
a92c72bbb Hit test: next's let chain for the press that raises a family
53eff3ec5 among_windows: the doc says it applies to any layer that sets it
589ae3ef5 Flyout order trial: name the window's layer where only the window covers, and the float flyout note
d30327bfe docs: the fit module line back to next's, now that the fit helper is gone
925e2e123 Panel tabs: leave next's fit helper and strip docs as they were
bb5c23315 A stored placement keeps the part DragBounds keeps inside
a02f9e8fc docs: regenerate contract-api.md
d560ad877 ui-shell, ui-widgets: trials for a command the app runs itself
7f7d37765 ui-contract: carry an app's own-key dispatch onto linked sets
49f43ff03 keymap: a command the app runs itself keeps its chords out of matching
cac8725f5 Panel tabs clip and overflow: drop the ellipsis shrink
2e7fcfacc Dock flyouts stand in the floating windows' order; drop the flyout layer option
06c665c85 Title bar trial: the grab hand shows over the free band only, not over menu titles that take the press
e891128be ui-contract: paint a composite's faces at its own size
4863ffee9 Dock area: the files and keys a floating window hands back are taken in a helper, so the windows pass stays within the complexity limit
6ed035649 docs: regenerate contract-api.md
29048474e docs: regenerate contract-api.md
c774871e4 theme: faint text in the default theme reads at 4.5:1
994d03d02 craft-xtask: drop only the out-of-scope pending declarations
7111f9cf3 linesweeper: merge_coincident skips each deleted west neighbor once
9037b5440 color-ui: a Recent Colors pick in the FillStroke Color panel keeps the chip's color model
9574d4926 Pane trials: the pane's body has content, so its title row keeps a free band point
e6fe0f2d9 docs: regenerate contract-api.md
99abf8abe linesweeper: the inconsistent-winding tests run only without slow-asserts
120a25483 craft-testkit: keep fixture folders inside the root through links
8677faa3a linesweeper: a repeated pair is handled again when the segments between it change
1b65f4b1d ui-contract press winners: the move band key lives in the runtime; pane trials press their title on the band
08c0d9973 craft-xtask: describe parameter, cast and drive-relative input rules
837bc646e docs: regenerate contract-api.md
f84b8eec3 craft-xtask: resolve each input once before it is listed
6f34164a3 craft-xtask: read enum discriminants as expressions
3641b5c8b craft-xtask: keep a declaration pending across a macro in its header
a83685686 craft-xtask: keep generic commas in test-only cast types
3e48c109c craft-xtask: keep a declaration pending across nested declarations in its header
a2854ae0f craft-xtask: read the type after a test-only parameter pattern
acb2b98ee audio-dsp: noise_suppression test covers a mute one STFT size long
03d26a82c audio-dsp: bitcrusher rounds the hold in progress at new bits and clears left-out channels
837c5469b audio-dsp: voice_pitch keeps feeding Keep Formants for channels a block leaves out
1bede88da craft-testkit: check the fixture again after removing its temporary
3837c89fe audio-dsp: tremolo, noise_suppression and voice_pitch handle review edge cases
37bba8971 audio-dsp: voice effects keep their state on empty blocks and stay finite at the f32 limit
fbc52de39 craft-testkit: harden fixture roots, names and publication
f52799a8b tabs: ellipsis panel tabs all shrink to their least before any overflows
785a6fc0d audio-dsp: vibrato swings the pitch of a live voice with no latency
ce2cd5627 Focus: a Tab onto a stop gone in the same pass goes on to the next stop
2b90092e9 audio-dsp: tremolo gives a live voice a pulsing level with no latency
2e30cc952 craft-xtask: keep generic commas, borrowed closures and raw identifiers in test-only code
1d065e17b audio-dsp: ring_mod, voice_pitch and noise_suppression handle review edge cases
73b9c0b92 audio-dsp: bitcrusher gives a live voice a lo-fi sound with no latency
af0c7b0d9 audio-dsp: ring_mod gives a live voice a robotic or metallic sound with no latency
3f3d6f167 audio-dsp: noise_suppression keeps every frame that touches a mute out of the estimate
783d30a73 ui-contract overlay: DragBounds::TitleVisible lets a moved dialog go past the window's edges
525743f82 ui-contract viewports: the window's movable flag read between passes answers for the viewport's last pass. egui counts a pass when it ends, so read after the frame the flag the pass wrote looked stale and said the window was movable everywhere, over a title bar's Home button too. Title bar trial under the movable flag over a control and over the free band, with a measuring run before the drawn run
286120ae3 Leftover keys: pass the took closure by value (clippy needless borrow)
586bc9b8a ui-contract, ui-panels, ui-patterns: popups that stand below the floating windows; DockConfig::flyout_layer
d468b0f79 tabs: panel tabs can shrink to a readable prefix ending in an ellipsis
0be3d77cd ui-panels docking: a panel's flyout can be as tall as its body (PanelSpec::flyout_height)
7102556d5 ui-contract press winners: a window's move band takes no drag from under a control over it, so a press-drag on a title bar's Home, menu title or caption button no longer moves the window and a double click on it no longer maximizes it; the free band still moves and zooms the window. Title bar trial under a press on a control over the band
cfe29b2d9 Keys: keys::unclaimed becomes the documented runtime::keys::leftover_events
ebd722399 Keys: the hold of a key a command fired for ends at any release of the key
74193afa1 Keys: a clipboard event nothing took comes back in its place among the leftover events
f139fe3ab Dock: the forwarded keys are DockAreaOutput::forwarded_events, as craft-ui main names them
59500168a craft-xtask: fix more of the name scanner's review findings
a6674a711 audio-dsp: noise_suppression lowers steady noise under a live voice with 5.3 ms of latency
6369585b9 linesweeper: the README row says when a reversed lookup does not allocate
c70a55fe5 audio-dsp: voice effects feed silence to channels a block leaves out
3096cf1b8 craft-xtask: fix the name scanner's review findings
f4cf1b975 audio-dsp: voice_formant moves a live voice's formants, and voice_pitch can keep them
b67fab9d1 craft-gpu-yuv: both provider modes take the same output sizes
1224c3a46 craft-xtask: decode \xHH escapes in basic strings
dfeb20ddc craft-gpu-yuv: an input larger than the largest buffer is refused before it is read
ab4bb95db linesweeper: events doc gives each fragment's own start and end
9ef829add craft-xtask: document that a write error during extraction keeps the files already written
843e2e196 craft-xtask: fold Unicode case, bound the name registry and check a trailing-slash destination
0383ca695 linesweeper: reversed comparison lookups reuse the flipped order's buffers
887441c1c linesweeper: almost-horizontal pieces keep the y-tolerance comparison
043608f65 Dock: a held command key's repeats are not forwarded with shortcuts_repeat on either
e5c16b9e5 Report a disabled root's effective state on its returned Response
a9d772ab9 Keys: unclaimed sorts events and reads focus through runtime::egui, where raw egui events and memory belong
72da7087f Dock: the repeats of a key a command fired for in a native float are not forwarded while it is held
c9ea4f538 Test kit: a child window's held modifiers go in as an event, as this egui takes them
f56b1b647 Dock: floating windows in their own OS windows report the keys nothing took (DockAreaOutput::forwarded)
df9a3dfaa prepress: the flattener's winding lists are shared between neighboring segments
e6f2d6b09 linesweeper: limit the winding queries that pick a split piece's parent
e94ca1361 linesweeper: docs say which entry points reject an invalid eps
f802a2ce7 craft-testkit: reject a required variable name that cannot be read
b6c5cf4fb craft-testkit: fail a skip on a required variable set to 0
2a66d054d linesweeper: test the parent of a hole or island that touches one of two touching contours
843018f74 craft-testkit: fail a skip on a required variable that is not empty, 0 or 1
53964d396 linesweeper: compare_segments returns None for horizontal segments
aa4d41dac linesweeper: document the panics of TreeVec::range and range_mut
e523f784f craft-pbr: reject a MaterialX integer value that is not one whole number
6dd2b7bd6 craft-pbr: keep a connected constant's MaterialX color space
ed22fd21c craft-pbr: read non-color MaterialX values in the working color space
1457977ff craft-pbr: bind Standard Surface's color opacity image as RGB
e654940c9 craft-pbr: read space-separated MaterialX values, nodegraph file prefixes and convert nodes
bd68c8df9 craft-pbr: reduce Standard Surface's colored opacity by its luminance
5b2515847 craft-pbr: bind MaterialX coat and sheen roughness images to their first channel
f55a704f4 craft-pbr: drop coat-only MaterialX inputs while the coat is off and reject colors that overflow when decoded
b65170076 craft-pbr: convert craft-mesh and MaterialX materials into a surface
7fb92dd0b craft-texture: read a ._ prefix on the leaf only and keep rooted names apart
eb0518362 craft-texture: recognize texture sets and map roles from file names
08f4c5a8f craft-mcp: keep the request doc comment on request
20a4c50d4 craft-audio: repair_wav refuses a short first ds64 and writes the pad byte last
80f83c25f craft-media: Opus control headers are read once, and AV1 keeps its random access flag
40a85523d craft-audio: repair_wav refuses the extensible fmt fields the reader refuses
c40c6692c craft-media: Vorbis setup checks and priming-only first pages
7d5cff8b9 craft-video: H.264 README examples pass the presentation time
840e2657d craft-gpu-device: test that an adapter below the requested limits is skipped
21d0cd6a4 craft-audio: repair_wav and the WAV reader use the first ds64 and fact chunks
1ab3eb3c9 craft-media: the transport stream demuxer reads Opus, AV1 and MPEG-4 Part 2
8fd418260 craft-gpu-device: end an unbounded wait on a fault another clone records
53df8e8c0 craft-audio: repair_wav refuses sample widths the WAV reader cannot decode
513526a4d craft-control-protocol: send no rejection reply after the first-request deadline
3228207a0 craft-audio: repair_wav finishes an interrupted RF64 promotion
a97095ee2 craft-media: VorbisTiming gives Ogg Vorbis packet starts, durations and trims
f3958d58c craft-gpu-device: drop the no-software notice when a software device opens
2e08f63b8 craft-mcp: build resource, prompt and completion results with cursor pages
d24067aac craft-audio: repair_wav reads Ambisonic PCM and empties the ds64 table
fb6b61331 craft-mcp: validated initialize negotiates the protocol version, 2025-06-18 included
2eb49db4b craft-video: H.264 encoder takes NV12 and P010 pictures
928692ebf craft-gpu-device: keep the choice off avoided entries, stop waits on a recorded fault
ed1375538 craft-control-protocol: check the first-request deadline before admitting a request
5d9da61da craft-audio: repair_wav docs name each field it rewrites and every error
16db9400e craft-audio: repair_wav rewrites the sizes of a WAV left unfinished by a crash
a168d6c37 craft-control-protocol: serve_tcp closes a connection that sends no request in time
6e3c3065e control-protocol: generate session tokens that valid_token accepts
5da2ec511 craft-video: EncoderConfig::level_idc checks an H.264 configuration before Encoder::new
41920cf89 craft-audio: wav_float_header_with_bwf writes a growing float WAV with a bext chunk
f3e24c384 craft-gpu-yuv: the shader rounds a value just below a half down
c18e5240d craft-gpu-device: read capabilities from DeviceCaps, open from async code
99b402b29 craft-gpu-device: report caps and device loss in craft-gpu's types
918e4de6d craft-mesh-ops: G-buffer edge test stays within a texel for far corners
29452e195 craft-gpu-yuv: layout sizes saturate instead of overflowing
2f1b129d0 craft-gpu-yuv: allocation failures, internal device errors and the rounding check
03ec8838b craft-gpu-device: polls run after an out-of-memory error, and faults keep their cause
df0ff2d3b hayro-jbig2: shifted pattern copies leave room for the entry charge
763d235f7 New Document: optional Don't Color Manage entry under Color Profile
b4973c6f2 hayro-jbig2: a low pixel limit pays for a refined instance's tall reference
138da94c5 PDF: the read-only contract's lockfile takes hayro-jbig2 from the vendored path
79d12f902 hayro-jbig2: a low pixel limit pays for a refined text instance it allows
9bd80946d hayro-jbig2: the retained-words bound counts each row's padding
b7cdf5d80 hayro-jbig2: a narrow region within a low pixel limit can be stored
8d8b7af5c hayro-jbig2: bitmaps and gray-scale values that cannot be reserved are refused
48fcda55a hayro-jbig2: a pixel limit below eight still allows a halftone grid of one cell
4b511924b hayro-jbig2: SOURCE.json records the committed hashes
95d9c858c hayro-jbig2: a low pixel limit still pays for decoding a bitmap it allows
76e510ce3 hayro-jbig2: the gray-scale byte check runs before the bitplane is allocated
b7be97a24 hayro-jbig2: a gray-scale image too large for one allocation is refused
f3540bc05 hayro-jbig2: the JBIG2 decoder applies the document's pixel limit
da1afb736 linesweeper: the decomposition test checks that one or two pieces stay inline
0fe148bdb prepress: the inconsistent-winding tests check where the error comes from
a1f26cdec linesweeper: a topology with an output limit preallocates within it
d9473fcef craft-gpu-yuv: run as the craft.yuv provider on craft-gpu
37c859ece linesweeper: a sweep stopped by a range step stays stopped when the limit is raised
83393ba3f prepress: FlattenOptions sets the region sweep's work and output limits
7b3b0ce4b linesweeper: test a ulp step that crosses zero by more than one ulp
010483ed3 linesweeper: test the sweep position after every edit and with slow-asserts
383ae5d15 craft-gpu-device: pick returns OpenError, and the docs describe the web path
fe05a4ad3 linesweeper: test a reversed curved crossing and a nonempty bounding box
ffd6453e3 craft-gpu-yuv: the layout check in unpack does not allocate
e66c13b9b craft-gpu-yuv: unpack refuses a layout whose fields were changed
50b82932c craft-gpu-device: Software draws with the newest version of a driver listed twice
30a5407a7 craft-gpu-device: keep only third-party sources in ATTRIBUTION.md
228e53c90 craft-gpu-yuv: drop the source line from ATTRIBUTION.md
ef6df591b craft-gpu-yuv: RGBA to NV12, P010 and I420 on the GPU
5c4c73f4a craft-gpu-device: bounded waits keep one target, and a label cannot mark a loss
a7d402ff9 craft-gpu-device: choose and open a wgpu device
da9ab27c9 linesweeper: list src/topology.rs among the patched files in NOTICE
a392c421d linesweeper: holes touching their outer contour need no winding test
76a85c3ac linesweeper: the work limit counts the probes of a position search, not the segments before it
249e5481b linesweeper: the shared-start cache tests check the cache size after every sweep line
ee9808161 craft-scopes: peaks skip oversized scopes and data past the plane
aea1ee686 craft-testkit: refuse corpus files opened outside the folder and control characters in paths
c0845ba8d craft-testkit: open corpus files without waiting on a named pipe
5f47a0abe craft-testkit: a malformed MCP reply to another id is a protocol error
958ced53e craft-testkit: an MCP message whose id is not a string, number or null is a protocol error
87e810f34 craft-scopes: waveform, parade, histogram and vectorscopes of a frame
750d4b49f texture: refuse every deep EXR part and read CR-only HDR header ends
dbfa48925 craft-gpu: sync the docs with the implemented readback behavior
dd2e729f9 craft-gpu-wgpu: correct the crate docs on wasm32 read_buffer
ca3f6ff1b Run cargo fmt on the new ordering test.
64b1c2f4a Pop the OOM scope before the call that would misuse a failed buffer.
c4beee980 Run cargo fmt on the no-device fallback branch.
406b20e14 Drop a needless return clippy flagged in the adapter-probe lane.
8c0a33605 Fix the error-scope API call and run cargo fmt.
4aefc2dbb Fix the no-device caps fallback, capture allocation failures, free buffers.
5b33ccf51 Implement free_buffer for NullContext.
a0951756a Add free_buffer and device_status to GpuContext.
9c25dd40c craft-gpu: per-job batch results, wasm staging reads resolve
1ccaafb7a craft-gpu: buffer-size guards, empty-buffer parity, read_buffer keeps other completions
f731e5252 craft-gpu: real device wiring, device loss and async readback (RFC-0022)
ba866e1e4 craft-gpu: add the GPU job traits and the shared providers.
259549fe9 craft-texture: sRGB tests fail on a difference that is not finite
3d0bace80 craft-testkit: the spawn test compares the parent's variable with its value before the child starts
3b0d43204 craft-testkit: blank MCP stdout lines are protocol errors
a01bfbd6d craft-testkit: add the mcp feature, an MCP stdio test client with deadlines and line limits
cf0f8cc77 craft-xtask: fix the Windows lock test, close piped stdin, ignore stderr write failures
a53602471 craft-texture: decode PNG, TIFF, Radiance HDR and OpenEXR into float planes
6701acfcf craft-testkit: bound collection and use-path allocations and fix guard edge cases
7e2432768 craft-xtask: add the display-name scanner for words the app lists
d19c54346 craft-xtask: download pinned files and archives checked against SHA-256
466471e92 craft-xtask: pack PNG images into .ico and .icns files
50aabe2c5 craft-xtask: add the workspace version command
a221d6081 craft-testkit: parse pinned-corpus manifests and check a corpus folder against them
c97a9819d craft-testkit: add the image feature for image comparison and golden checks
3a710e4c6 craft-texture: tests check the sRGB pair against the standard, craft-cms, craft-mesh and craft-psd
15cdfd851 craft-testkit: fonts reads Mac Roman names by character and rewrites only the family name
97d1335ca craft-testkit: skip or fail a test that lacks a program, a corpus or the craft-fonts faces
925cfdfcf craft-testkit: the workspace README lists fixtures, and the docs say it generates only missing fixtures
3c5599595 craft-testkit: fonts renames a test face's family and builds TrueType collections
94274d332 craft-testkit: add fixtures with locked publication and an exact required rule
efdff346d linesweeper: near-limit tests cover curved segments and overlapping rectangles
aa173c382 linesweeper: the repeated intersection test checks the sweep and winding numbers
1ca19009c linesweeper: the flat-end shape tests check each piece at its extrema
effdc272c linesweeper: test next_touch_after on a crossing after a skipped touch
8547321a9 linesweeper: a piece cut past the end's height on a flat start does not turn back
6a035f26f linesweeper: invalid tolerance pairs stay invalid after the large-x floor
809f438d5 prepress: the even-odd rebuild stops at the sweep's work and output limits
4cdef932a craft-mesh-ops: normalize_to reaches a large radius from a small mesh
58e99a181 craft-mesh-ops: fallback tangents keep edges that vanish when divided
f0ff7e70f craft-mesh-ops: query_box finds nothing in an inverted box
40bf3ca2c craft-mesh-ops: tangent frames treat a non-finite normal as +Y
c4a958171 craft-mesh-ops: a G-buffer band is capped at the buffer size
5cec6a2b2 craft-mesh-ops: UV centroids of large finite UVs stay finite
fc955fef5 craft-mesh-ops: nearest keeps a point on a triangle's plane at distance 0
ac472d8c0 craft-mesh-ops: tangent splits stop at the vertex limit before copying
a42612b98 craft-mesh-ops: material UV mapping, append and subdivision copy names fallibly
abd6f4627 craft-mesh-ops: primitives check tangent vertex copies against the vertex limit, and ray casts skip boxes first reached at infinity
d1a2a317f craft-mesh-ops: subdivision keeps midpoint normals and tangents of long input vectors
9df251e34 craft-mesh-ops: material UV mapping checks its vertex copies against the vertex limit and reserves them first
4355d6dfd craft-mesh-ops: appending reserves every array before changing the mesh, and face normals of very wide triangles stay exact
8fef407fd craft-mesh-ops: wire edges, UV seams, UV tiles and material UV mapping check listed triangles against the limits
4ccd1e5b1 linesweeper: the contour test counts the winding checks in release builds
673fe1537 craft-mesh-ops: try_append reserves its memory before copying
32f7a79fa craft-mesh-ops: test that from_parts checks the triangle cap first
a32a377e0 linesweeper: short chords at huge x and subnormal line x stay finite and exact
479c598e6 craft-mesh-ops: an empty mesh passes no attributes on when appended
353f120da linesweeper: the vendored copy passes clippy 1.100.0 with every feature
dc391e97a craft-mesh-ops: keep far and tiny geometry finite and bound MikkTSpace welding
a1377503a craft-mesh-ops: keep the normal and chart plane of a small face far from the origin
c6acc0569 craft-mesh-ops: subdivision reserves its copy of the input arrays
b0e877a6b craft-mesh-ops: reserve primitive storage and copy only the attributes a vertex has
1244414f0 craft-mesh-ops: split mirrored tangent frames and keep UV charts from overlapping
e35ec1c4c craft-mesh-ops: G-buffer budgets are checked before its buffers are reserved
c8a410ff9 craft-mesh-ops: subdivision checks materials and welding reports OutOfMemory
c9dcc3929 craft-mesh-ops: G-buffer and unwrap work stays within Limits
453843d53 craft-mesh-ops: mesh operations, a BVH and primitives for the 3D apps
59aa7ed75 linesweeper: README checks the curve_metrics example with the metrics feature
bf6f9fb0d linesweeper: README says pdf.yml runs for changes to this copy
3043c5804 linesweeper: SOURCE.json records the hashes of the merged files
6d413f48f linesweeper: output limit tests and records for the merged fixes
8ed94a77b linesweeper: removal scans run once from each segment beside ended runs
80c38019b linesweeper: constructors without an output limit count no output units
6a9770992 linesweeper: subnormal heights, uneven wide segments and huge x in fit_quadratic
555e2f2c6 linesweeper: the output limit counts the entries of winding numbers
1027a9010 linesweeper: the topology checks the work limit after each range step
00d2bf552 linesweeper: a topology can stop at an output segment limit
ea4edb6c1 linesweeper: the work limit counts the horizontal segments a sweep line range visits
c4f38b5ef linesweeper: the west-chain test counts scan-west links, not inside calls
687b3ed53 linesweeper: the work limit counts sorting a sweep line's horizontal segments
0c2bfe4cc linesweeper: count comparisons of co-starting segments toward the work limit
404fa9dc6 linesweeper: reject oversized coordinates in the work-limited sweep
4b8c5e547 linesweeper: list every merged local change and record the merged hashes
d71b61df4 linesweeper: fix tests and code where the merged pull requests interact
6cc590868 linesweeper: events after increase_x start each fragment at its own start
68077c0ca linesweeper: the bus example's viewBox fits the one composite it draws
a3ef362d7 linesweeper: building a topology and walking contours no longer allocate per segment
da3ee360b linesweeper: the regression test finds its inputs under a path with glob characters
d8e8139d2 linesweeper: with_y_slop keeps the comparison's metrics
08d0b4aed linesweeper: the shared-start storage bound applies when the curves do not cross later
efaf569b9 linesweeper: line_segment's doc says it can return an exited segment
04b358b7c linesweeper: removal scans share the walk over segments that end at the sweep height
663497a22 linesweeper: an output curve cut at a repeated end handle stays on its input
e8299ed92 linesweeper: an infinite eps is replaced like a NaN or zero eps
05d0b1b1f linesweeper: the work limit counts linear searches of the sweep line
76d365714 linesweeper: debug builds compare finite curves near 1e8 without panicking
18b61d7ab linesweeper: neighboring segments share stored winding numbers
4227b8a2e linesweeper: segments that start at one point no longer store a comparison per pair
314fb2ce2 linesweeper: binary_op returns an error instead of dropping small subpaths beside a far point
54a40358b linesweeper: removal scans start from a segment that does not end at the sweep line
84fd92c98 linesweeper: output curves cut near a flat end stay on their input
7fc724ced linesweeper: comparison caches keep one order per pair and drop ended pairs
ed977f5bc linesweeper: near-parallel cubics are ordered from their control points without recursing
a7b1dc28f linesweeper: an eps that is not usable returns an error or is raised instead of overflowing the stack
f7aa4e96f linesweeper: curves taller than 1e154 are ordered correctly
50ffe089c linesweeper: a comparison cache given another arena compares again
da0dc7e29 linesweeper: the work limit counts the position checks of the interval scans
1609d7269 linesweeper: contours tests a segment for the boundary only when the walk asks
a2e666059 linesweeper: a ulp step past f64::MAX gives infinity instead of NaN
77f38a985 linesweeper: checkerboard generators return empty collections for n = 0
f1fb7feab linesweeper: another_monotonic_bezier fails instead of returning a horizontal cubic
695bcccf7 linesweeper: curve comparisons near f64::MAX take overflow-free midpoints
62f3c7b6c linesweeper: next_touch_after finds the touch after one that contains y
3a5a3d465 linesweeper: tall near-parallel curves no longer split into millions of entries
145b8a660 linesweeper: a sweep past its work limit returns no sweep line
b7ba824de linesweeper: contours follows each scan-west chain once instead of once per contour
1886e3010 linesweeper: add_bez_path leaves the arena unchanged when a subpath is open
8f89ee88e linesweeper: merge output segments only within one input curve
4df639a81 linesweeper: contours builds paths only for boundary segments
db5a9291e linesweeper: sweeps can stop at a comparison limit instead of running for minutes
099bbef23 linesweeper: heights near f64::MAX no longer overflow the stack in solve_t_for_y
9b0200729 linesweeper: check_invariants accepts an empty order
4ee9cd266 linesweeper: with_y_slop and order_after accept an empty order
d637028aa linesweeper: record the committed bytes' digests for curve/mod.rs and topology.rs
2bd5155eb NOTICE: the vendored linesweeper copy has local changes
616389a4c linesweeper: test the recorded metrics depths and the single-y entry
2556e63c3 prepress: region cleanup keeps a curve held just inside its right edge
0cbf8f472 linesweeper: intersect_cubics no longer panics on reversed curves or bad tolerances
3ccd05f43 linesweeper: move the iterator stack test next to insert_get
000d50b4a linesweeper: tree iterators no longer allocate for trees of up to 8 levels
9785a1439 linesweeper: is_disjoint no longer prints to stderr and skips deleted segments
f317bca3a linesweeper: curve comparisons record metrics only with the metrics feature
4b8b18221 linesweeper: a cut almost-horizontal piece is no longer reported as close where it is not
bc6662a2a prepress: one wide curve no longer slows region cleanup for every other curve
1a2b3ae28 linesweeper: pieces whose approximations stay apart are ordered without cutting the cubics
64a08eecd linesweeper: intersection scans step over ending segments in one pass
c16cb2605 linesweeper: coincident horizontal edges get one output segment per run
a7ebe01f0 linesweeper: record the committed bytes' digests for lib.rs and segments.rs
c856c8c02 linesweeper: each segment's horizontal decomposition takes 288 bytes instead of 824
efd09f488 linesweeper: holes that touch at a point stay siblings in the contour tree
c7470fdb2 linesweeper: a run of three or more coincident segments merges fully
d9f4b423e Prepress: keep catching panics around the linesweeper contour walk
79e39a5aa linesweeper: inconsistent winding numbers are an error, not a panic
4ca6a57f0 linesweeper: a leading ClosePath no longer panics in Topology and binary_op
7626ca64b linesweeper: splitting a cubic no longer clamps its handles into each piece's y-range
e669f8f9c linesweeper: grouped walks deeply nested contours without overflowing the stack
628b54bca linesweeper: coordinates above f64::MAX / 16 return an error instead of panicking
3fbe31308 linesweeper: contours stops on inconsistent winding numbers instead of looping
d33aa5efa linesweeper: record the committed bytes' digest for sweep_line.rs
65a60fc80 linesweeper: record the committed bytes' digest for visualize_op.rs
70c2b6b5b linesweeper: record the committed bytes' digest for position.rs
25d4f1cf9 linesweeper: record the committed bytes' digest for perturbation.rs
61e66cdc3 linesweeper: test the zero sign at an exact ULP step
60b287c84 linesweeper: the paperjs test fails when its data files cannot be loaded
9aa0870fe linesweeper: the paperjs image check counts a difference in alpha
798f4319f linesweeper: TreeVec::range rejects a reversed or overflowing range
c4559388c linesweeper: output events on different segments no longer compare equal
8cf35b8ba linesweeper: crossing heights above 9e307 no longer become infinite
5302ac385 linesweeper: cubics with very small or very large y split where y turns
af2396da1 linesweeper: float_in_range stays in range when the range is wider than f64::MAX
389f269be linesweeper: the Ish entry between opposite curve orders has zero height
6ca022380 linesweeper: the curve_metrics example's SVG shows the left half of each curve
76387742d linesweeper: add_points skips a point equal to the one before it
f94872456 linesweeper: visualize_op draws its inputs with the even-odd fill rule
7fdd8b33a linesweeper: close segments that start at y < 0 are put in order
5c42ac9d1 linesweeper: Segment::lower bounds a horizontal line by its left end
d339fb619 linesweeper: the copy registers only targets that compile
a9f859743 linesweeper: example SVG strokes scale with the bounding box's width
b46c2dfbd linesweeper: compare_segments rejects horizontal segments with a message
1c0d1cf60 linesweeper: a ulp step across zero on a subnormal value flips its sign
f53bc79b9 linesweeper: the QuadraticApprox doc says the quadratic gives x of y
f9966045b linesweeper: a line less than 5.6e-309 tall no longer gives NaN positions
5427cd7b2 linesweeper: the ratio lemma assumes a finite, nonzero denominator
14e949d11 linesweeper: keep curve comparison metrics inline
0e2387ec2 linesweeper: skip the curve comparison for segments that are far apart
9ab8a4ff9 linesweeper: find sweep-line positions by binary search
```

## photocraft: 100 commits over `c30e3d397`, 56 non-merge

```text
84263cf4c ci(nightly): omit arch format until package.sh supports --arch-tar-dir (#17459)
7f88b8cf3 ci: pin storytold/craft-common-actions to @main universally (#17456)
6f6225b73 ci(nightly): raise panic_hunt CI timeout to 180s and prune resolved Sonar debt entry (#17452)
15078a06e Apply hosted formatting to the brush pixel regression
43e53973c Options bar: write back only the paint fractions that changed (#16806)
6b728336b Make brush Noise a light seeded grain
f7d76f5be Fix nightly profile reopen after saving settings and session state (#17339)
0a44e0fc9 Stop brush dabs when Size Fade reaches zero
64fc59266 Smart Guides: with View > Snap off, a Move drag still shows exact alignments (#16857)
41d9c33a2 Format the export profile preflight
9a89aab43 Options bar: Up and Down step the painting tools' % fields on every press (#16806)
5ec2e5a7a fix(compose): honour Anti-aliased for the Drop Shadow map (#14881)
5f9ae763c Refuse profile reads before committing floating selections
11285de79 Apply export regression formatting
a058b21f3 Embed working profiles in untagged exports
4c9438f9e test(ui): follow the box handle's grab offset on main (#13472)
73197b366 Color Settings: grey the two rows with Param::disabled (main's craft-libs made Param.enabled_when a method)
610c86b96 Fix PhotoCraft Nightly signer inputs and macOS notice layout (#17231)
26217faa4 Shapes: carry the Triangle's corner radius from the new craft-libs ShapeGeometry (#17279)
67d5fac34 Pin craft-libs at storytold/craft-libs#4065's merge commit af4e8181 (#17279)
5488eb4d4 fix(control): check the picker gesture guard on the driven canvas
a6995eb1e Count tool: markers sit on the clicked pixel's centre (#11761)
8c981cedc fix(layers): a Background's extra lock keeps its row unmeasured (#16777)
b79aca08f Contextual task bar: a crop applied or discarded while the bar is hidden still ends its context
94ba7afff Dodge and Burn: single-channel curve in 8-bit Grayscale and on layer masks (#12675, #12689)
cededa48f Contextual task bar: a dragged, unpinned bar goes back to automatic placement on a context change
e9efb4cbe Options bar: a workspace switcher at the right end (#16799)
7c440bfff fix(layers): keep the unmeasured layer states on their menu (#16777)
6b846030e Apply Image: offer a lower layer sharing a name by its id
7a93c30d1 fix(control): ui.pointer samples into an open Color Picker
9afc38587 Options bar: a Search button at the right end runs Edit > Search (#16800)
cd9c4a378 cargo fmt
391cb0171 --version: name the commit of a dev build from git (#5247) (#5300)
382f418f0 fix(ui): File Info takes the document's name and stays on it (#13824)
301922cce Parity: RFC-0052 headless column from the engine registry (#17252)
7c43b5562 docs(ui): name the full-screen fallback beside the desktop offset
60a7b9652 fix(ui): floating document windows open over the document area (#16883)
fe81b8304 Retry the Windows CI check for #16832
ba97bc463 Use typed cursor pixels in the contrast test
ec1a2c799 Show a centred target for the Precise Eyedropper (#16832)
17252c462 Free Transform: refuse group Warp before a background prepare, grey it during a commit (#16731)
c5b500f40 Layers: thumbnail gestures get the reference application's history names (#16786)
ba9065fcf Free Transform: grey Warp for a group box (#16731)
f7ac49f7a test(layers): the thumbnail menu of a row that is not active (#16777)
4735e1dc1 fix(layers): the thumbnail menu for every layer kind (#16777)
7b8f5841d Apply Image: open the Source on the target every time
0846d8e9b Apply Image: keep source alphas and layers named like built-ins apart
46546b8dc Apply Image: name the target's source channel row Channel
416ca051e Apply Image: Source document dropdown, Target line, same bit depth only
0e3d4b762 test(ui): pins for the custom shape box follow-up (#13472)
0d8f41b03 fix(ui): the placed custom shape shows its bounding box (#13472)
5c2b46256 Fix test setup for duplicate-layer naming
2a6aaab93 Keep a diagonal plain line live under W and H edits
39ffff7fd Add W and H fields to the Line tool's options bar
7c154afd0 Color Settings: grey the paste and missing-profile boxes when every policy is Off
6e1f1eefb engine: name a duplicated new document Untitled-N (#14608)
```

## What these numbers do not prove

- A count is the range's size, not a review of each commit: a commit can touch code the fork never had.
- The suites ran on the working trees the two merge commits record; a later commit is not covered by them.
