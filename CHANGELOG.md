# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions follow
[semantic versioning](https://semver.org/spec/v2.0.0.html). The `.gtui` format version
(`"version"`, 11 now) and the crate version are independent; see "Version numbers" in the README.

## [0.23.0] - 2026-12-17

### Changed

- inline markup is Markdown plus HTML, not GTUI tags (text)

## [0.22.0] - 2026-12-04

### Changed

- guard unsaved changes, add the vim-style write/quit verbs (quit)

### Fixed

- an unnamed group takes the default ink (colour)

## [0.21.0] - 2026-11-24

### Changed

- fold the style overview into the tutorial's appendix, in English (tutor)
- keep edge direction and colours, and test the JSON Canvas path (canvas)

### Fixed

- keep the cursor mode across tabs and paint the drawn cursor on text boxes (tabs)

## [0.20.0] - 2026-11-24

### Changed

- Breaking: remove headless protocol (headless)
- render `--help` from the Markdown in docs/usage.md (help)
- Breaking: drop the global arrow style (config)
- `[links]` values may carry options; the docs name `custom` up front (links)
- English-only generated config, default UI language en (config)

### Fixed

- reject control characters in imported documents (security)
- explicit lang beats the document; one cursor in drawn mode (ui)

## [0.19.0] - 2026-11-21

### Changed

- Breaking: help and the detailed docs are English only (help)
  `--help` no longer follows the locale: it is documentation output, so it stays
  English, while `--lang zh` keeps switching the TUI's own text (menus, status
  line, key reference, tips) and still writes `view.lang` into a document.

  The seven `docs/*.zh.md` pages are gone. `docs/*.md` is the single source for
  the reference and `src/help.rs` reads only `usage.md` -- the language plumbing
  (`lang_of`, `lang_from_env`) is deleted rather than left half-working.
  `README.zh.md` becomes a full translation of README.md instead of a second
  document that has to be kept in sync, and the release script no longer rewrites
  a version into `format.zh.md`.

## [0.18.0] - 2026-11-19

### Changed

- Breaking: call edge notes edge labels (fmt)
  `.dot` already has one word for "the text attached to something": a node label
  is a node's text, an edge label is an edge's text. Our note was the second one,
  so everything is a label now:

  - `.gtui` v11: `view.notes` -> `view.edge_labels`, `view.labels` ->
    `view.node_labels`; v10 and older files still read (`notes`, `labels`, and the
    v4 `elabels`), one save writes v11;
  - CLI: `--no-notes` -> `--no-edge-labels`, `--labels` / `--no-labels` ->
    `--node-labels` / `--no-node-labels`;
  - verbs: `:notes` -> `:edge-labels`, and a matching `:node-labels on|off`;
  - config actions: `toggle_notes` -> `toggle_edge_labels`, `toggle_labels` ->
    `toggle_node_labels`;
  - headless: the `render` request takes `node_labels` / `edge_labels`, and each
    edge reports `edge_label` / `edge_label_rect`; `set` takes `edge_label`;
  - `.dot`: the note-box marker is `edge_label=<n>` (old `note=` still read), and
    the edge's own `label` stays the edge label.

  Code follows: `Document::new_edge_label`, `edge_label_of`, `edge_label_spot`,
  `is_edge_label`, `View::edge_labels` / `node_labels`, `EdgeLabelsMode`.

- Breaking: `--area x,y,w,h` replaces `--size WxH` (cli)
  `--size` only had one degree of freedom, and the centring was baked in. The
  window is now explicit: `x,y` is the canvas cell that lands at the picture's
  top-left, `w,h` is the output size, and every field may be `auto` on its own --
  `auto` for `x,y` centres the content, `auto` for `w,h` takes the content box
  plus padding. `--area auto` is the same as no flag, `--area auto,auto,120,36`
  is the old centred 120x36, `--area 0,0,120,36` pins the window at the canvas
  origin. Same rectangle for `.svg` / `.png` export, and the headless `render`
  op maps its `size` onto it.

  Still 1:1: the window crops when the content does not fit, it never scales, and
  says so on stderr. `--size` is gone rather than aliased.

- Breaking: `--export -` replaces `--dump` (cli)
  `--dump` and `--export` overlapped: both drew the picture and exited, one to
  stdout and one to a file, with `--export` silently winning when both were given.
  There is one flag now. `--export -` writes the picture to stdout and honours
  `--format`, `--size`, `--labels` / `--no-labels` and `--no-notes`; `--export
  <path>` keeps writing a file (`.gtui`, `.svg`, `.png`, `.canvas`, `.dot`). A
  picture still comes out with no flags at all when stdout is not a terminal, so
  pipes and redirections are unchanged.

  `--dump` is gone rather than deprecated: it is now `unknown option --dump`, and
  the tests, the docs and both `--help` blocks use `--export -`.

- highlight matches as a background (search)
  Every hit is painted with a background instead of a foreground colour: blue
  for the rest, orange for the one the cursor is on -- the last n/N jump, or the
  first hit right after `/`. Only the matched characters are painted, so a framed
  box keeps its border, fill and group colour; a hit that came from an alias or
  initials (the label has no such word) still highlights the whole label, and a
  point node's single cell is painted because it has no room for text.

  The cursor lands on the first character of the match rather than on the label's
  first character, so the terminal cursor and the orange highlight point at the
  same cell. The current match comes from the match list, not from the cell under
  the cursor.

  The whole-box background is gone: blit used to paint every cell of a hit node,
  and because `Cell::set_style` merges (`None` keeps the old colour) the text pass
  could not clear that background, which left the box's first cell coloured.

## [0.17.2] - 2026-11-18

### Fixed

- The `.dot` round trip no longer loses document data. Import sizes a node from its label's line
  count (text-only: `widest x lines`, framed: `widest + 2 x lines + 2`), so multi-line labels --
  which the export has always written as `\n` -- are accepted instead of refused with "the text
  does not fit"; `examples/multiline.gtui`, `examples/styles-all.gtui` and
  `examples/real/cjk_test1.gtui` convert again. The export writes the box size (`size="WxH"`), the
  text colour and background, the edge's arrow head and background, and each note box's edge
  binding (`note=N`), so hand-resized boxes, coloured text, `:head` styles and edge notes come back
  unchanged; a note box is no longer duplicated by its edge's `label`. Edge colour is always
  written (the group colour when the edge inherited it), which is what lets the importer infer the
  group colour back. Regions now carry `color` / `box` / `padding` / `collapsed` / `layer` on their
  cluster.

- `.dot` export names each node by its box id (`b1`, `b2`, ...) and always writes the text as
  `label=`, with `node_names="id"` in the `graph` line. Two boxes with the same text, or with no
  text at all, used to collapse into one node on re-import because the label was the node name;
  now the whole picture survives (`examples/styles-all.gtui`, 33 boxes, round-trips exactly) and
  the ids do not leak into `terms`. A `.dot` from elsewhere keeps the old rule: the name is the
  identity, `label` is the text, and the name becomes a search alias.

- `.dot` export and import agree on coordinates now. The export writes
  `graph [pos_unit="cell"]` and puts `pos` where Graphviz expects it: cell units, y up, at the box
  centre (`via` points likewise). Reading such a file back restores the exact cells -- negative
  coordinates, even-width centres and box styles included -- and the picture is byte-identical;
  before, the import rescaled everything onto the nominal canvas and flipped y, so a round trip
  came back mirrored, shrunk and shifted. A `.dot` without the marker (anything written by hand or
  by Graphviz) keeps the old projection.

## [0.17.1] - 2026-11-17

### Fixed

- The build now passes Clippy on Rust 1.100. Three `for i in 0..len` loops that only indexed
  the collection (one in `model::Graph::layers`, two in render tests) use iterators instead.
  No behaviour changes.

## [0.17.0] - 2026-11-17

### Changed

- `--dump` follows the destination: plain text when stdout is a pipe or a file (or when `NO_COLOR`
  is set, or `TERM=dumb`), true-colour ANSI on a normal terminal, and `--format ansi` / `text` still
  override either way. `--dump` itself is implied when stdout is not a terminal, so
  `graph-tui a.gtui > out` and `graph-tui a.gtui | nvim -` work without the flag. `--help`,
  `--version`, `--print-config`, `--init-config`, `--export` and `headless` are untouched.

- `--help` comes from the docs now, in the UI language. `docs/usage.md` and `docs/usage.zh.md` each
  carry a `cli-help` block (markers around a fenced block) and `src/help.rs` extracts it, so the
  reference and the flag cannot drift; a missing block fails the tests instead of falling back. The
  language follows `--lang`, else `LC_ALL` / `LC_MESSAGES` / `LANGUAGE` / `LANG` (a value starting
  with `zh` gives Chinese), else English. Error messages stay English.

## [0.16.0] - 2026-11-12

### Added

- Inline markup for text: `~~strike~~`, `<u>underline</u>`, `<dim>dim</dim>`,
  `<fg=#rrggbb>…</fg>` and `<bg=#rrggbb>…</bg>` (with `default` to go back), alongside the existing
  `**bold**`, `*italic*` and `[label](target)`. They nest by a stack and combine with each other;
  unknown, unclosed or crossed tags stay on screen as text, and a literal `<` is written `\<`. The
  markers take no width, so alignment, search and hit-testing are unchanged; links keep their
  underline and the transient UI (search yellow, cursor, dim) still wins over inline colours.
  `--dump` emits SGR `;9` for strike and the SVG export writes `line-through` (and dim as opacity).
  `examples/styles-all.gtui` grew a box that shows every tag.

- A tip for the session: when the lower status row has nothing to say it shows one short line about
  a key or feature (`5l moves five cells`, `E isolates the node and its neighbours`, ...), in the
  UI language. One tip is picked per session from 28 bilingual entries with `now ^ pid` -- no new
  dependency, no re-randomising on redraw -- and `?` advances to the next one, which the status row
  then shows too. The `?` overlay prints it on its own row above the "any key closes this" line and
  drops it entirely when the key table does not fit. `--dump`, `--export` and headless never see it
  (`View.tip` stays `None` there), so their output is byte-identical to before.

- `Ctrl-Z` undoes, next to `u` (`Ctrl-r` still redoes). It is a normal-mode key like the rest, so
  inside the prompt, the `:` line and the in-place editor it does nothing -- `Esc` first.

### Changed

- `space` is an `Enter`: it opens the link under the cursor and confirms an unconfirmed block
  selection, which is easier than `Enter` when the other hand is on the mouse. It also creates the
  edge in link mode, and the "linking" hint says so. Centring the cursor cell moved to `z`.

### Fixed

- Editing a box whose text already contains an unescaped `<|new box|>` was a no-op: the commit saw
  the marker, decided there was "nothing to split", and dropped the whole draft (and with two
  non-empty segments it split again instead of writing the edit). The split now only fires when the
  marker is **new** -- a box that already holds one is written as it is -- and when a split cannot
  produce two segments the text is kept as typed instead of being thrown away.

- `i` on a double-width character edits **that** character. The caret was derived from the cursor's
  cell column treated as a character index, so in CJK text it landed roughly twice as far into the
  line -- pressing `i` on the first CJK glyph of `examples/real/cjk_test1.gtui` put the caret on a
  later character. The column is now walked by display width and the caret lands on the character
  under the cursor, including its right half (nvim's rule); every glyph cell of that file now maps
  back to its own character in the test.

## [0.15.1] - 2026-11-10

### Fixed

- A zero-byte `.gtui` opens as a new document instead of failing with `json: byte 0: unexpected
  end of input`. `touch empty.gtui && graph-tui empty.gtui` now behaves like `nvim`: empty buffer,
  `:w` writes it. Any empty file (not just `.gtui`) is treated the same way, and `--dump` of one
  prints the blank document rather than an error.

- Editing text in place with double-width characters no longer swallows them. The draft was written
  one character per cell, so each CJK character's right half was overwritten by the next one; the
  caret column was counted in characters as well, so it drifted half a cell per wide character.
  Both now use display width: wide characters occupy two cells (the second is a blank continuation,
  like the static text path), and `Up` / `Down` keep the column in cells, landing on the character
  boundary at or before it -- the same rule nvim uses.

## [0.15.0] - 2026-11-09

### Added

- `graph-tui tutor` opens a walkthrough document built into the binary: 8 short chapters (welcome,
  moving, finding, view, editing, building, styling, files) joined by arrows, plus a sandbox with a
  text to edit, an empty box, two boxes to link, an edge and a point node. It is an ordinary
  document in a scratch buffer -- edit it, break it, `r` it into another layout -- nothing is
  written anywhere, `:q` leaves, and running the command again starts from the original. The
  English document is compiled in from `assets/tutor.en.gtui`; the tutorial itself is English-only
  for now, while `--lang` still controls the app's own UI text. The subcommand takes no file
  argument and refuses `--dump` / `--export`.

### Fixed

- `w` / `b` are a horizontal ray across the whole picture. The ray used to pick an axis from the
  picture's proportions and give up as soon as it left the viewport, so on a wide picture it
  printed `nothing ahead of the cursor` and on a tall one it walked up the column and could never
  reach a box hanging off to the side. It now goes right (`w`) / left (`b`) from the cursor's row
  to the edge of the picture, stops at the first box or edge it meets, and scrolls the view there;
  an edge counts as a stop wherever it is drawn (edges are measured inside the window only, so
  beyond it the first box is the stop). When the row is empty -- a vertical stack, a table-like
  layout -- it falls back to the nearest box in the forward half-plane (right or below) or the
  backward one (left or above), measured to the box border, so a vertical column stays walkable and
  a detached box (a legend, a note pinned to the left) is still reachable. Keys and directions are
  unchanged.

- Dragging a box in a medium document no longer stalls: the port plan was recomputed for every
  layer twice per frame (once in the routing pass, once in the inking pass), and its inner
  candidate loop called `content_center` -- and through it `text_metrics`, which splits and
  re-collects the label -- for every pair of candidate cells. `content_center` is now computed once
  per box and the plan once per layer per frame. On `local/llvm-tablegen.gtui` (36 boxes, 35 edges)
  a full frame drops from about 353 ms to about 4 ms, and `--dump` renders in 10 ms instead of
  330 ms. No picture changes: every example and that file dump byte-identically before and after.

## [0.14.0] - 2026-11-08

### Added

- `Alt-Backspace` deletes the word before the caret while editing text in place (`i`). The other
  editors (prompt, `:` line, `/` search) already had it; the in-place draft only deleted one
  character per press. It follows the same word rule as `Alt-←` `Alt-→` there: a word is a run of
  non-space, so `alpha beta gamma` loses `gamma` in one press. `Ctrl-W` is still not bound in the
  in-place editor -- it is a line-editor key and the draft is multi-line.
- `mouse_edges` preference (default `true`): set it to `false` and a right-drag no longer creates
  an edge -- the gesture pans everywhere instead, while the right-click menu still works. It is the
  way out for documents built from one-row `none` nodes, where a drag that was meant to pan can end
  on a neighbouring text and silently link the two.

### Changed

- `E` isolates instead of dimming. It now shows the cursor node, its neighbours and the edges that
  touch it, and every other element is gone rather than greyed out: boxes, text, point labels, edge
  notes (only the ones bound to a visible edge stay), regions and search highlights are all
  skipped, so they take no space and cannot be clicked, selected or picked. Layout coordinates,
  port assignment and routing are still computed for the whole document, so a visible edge keeps
  its ports and its exact route across the toggle and the picture comes back byte-identically when
  `E` (or `Esc`) turns it off. The status line carries `isolate <name>` while it is on, `f` / `F`
  fit the visible nodes only, a jump to a hidden box leaves the isolate first, and `n` / `N` skip
  hidden matches (with a note when every match is hidden). The centre follows the cursor onto a
  visible neighbour and is tracked by box id, so deleting a box before it does not silently move
  the isolate and deleting the centre itself exits it.

## [0.13.1] - 2026-11-07

### Fixed

- An edge between point nodes now leaves them in the direction its `from_side` asks for. Point nodes
  have no port cell, so the plain L-shaped fallback used to ignore the declared side and picked
  "east then south" whenever the next node in the chain suggested a horizontal approach. In
  `examples/fun/dynasties.gtui` that made the Southern Song -> Yuan edge run east along the
  Northern Song -> Southern Song row, so the two edges overlapped and read as one line; it now drops
  out of the Southern Song downward and comes into the Yuan from the west. `uk-dynasties.gtui` loses a row of overlapping strokes the same way.

- A manual waypoint (`via`) at which the edge reverses on the horizontal **or** vertical axis is
  now skipped instead of drawn: such a point only adds a spur that has to be travelled twice and
  ends in mid-air. `hub -> leaf15` in `examples/limits/star40.gtui` used to come down to the shared
  channel and climb back up, leaving a `│` tail under the leaf's `╯`; one edge in
  `examples/fun/hongloumeng.gtui` ran five cells past its corner to a dead end, so the elbow read
  `┴` with a stub instead of `╯`. Both now stop at the corner. Waypoints that make progress (L and
  Z detours) are untouched, and no other example changes.
- Rendering is now reproducible: a layer whose edges only form closed cycles has no node of degree
  other than two, so `build_series` started the walk from whatever node `HashMap` handed back first
  and the picture changed from run to run. `examples/limits/k12.gtui` (one ring per `rank` group)
  rendered differently on every invocation; the fallback start is now the lowest node index, the
  same rule the degree-driven starts already followed. Its picture is fixed from here on, and
  every example now dumps byte-identically across runs. Same fix in the legacy `model::Graph`
  builder used by the dot importer.

## [0.13.0] - 2026-11-07

### Changed

- In neighbour view (`E`) the selected edge pulses again: the overlay that lifts the highlighted
  path above boxes and text used to repaint it in the plain edge colour, which wiped the pulse.
- In neighbour view (`E`) the cursor only picks edges of the highlighted node: pointing at an edge
  that merely passes through the same cell (or belongs to a neighbour) no longer selects it, so when
  several edges share a cell the ones from the centre win. Clicking such an edge says "E: only edges
  of the centre" instead of silently selecting it.
- Neighbour view (`E`) now keeps the highlighted path visible: the lit edges are drawn once more
  above boxes, text and labels, so a highlighted edge is not cut by the boxes it passes. Ports on a
  highlighted neighbour keep the colour of their own edge and the neighbour's other ports (arrows
  and `T`s of edges that are not lit) are dimmed, so `dbus.socket`'s 16 red arrowheads no longer
  compete with the one blue one.
- A `T` junction on a box border now uses the colour of the edge it belongs to, the same as the
  arrowhead, instead of the box's border colour. The glyph is unchanged.
- An edge that is short *relative to its boxes* (its length is no larger than the biggest box side,
  both ends on `auto`) now picks its two sides from all 16 pairs, preferring ones that can run
  straight. This only touches small boxes standing next to big ones (`systemd.gtui` moves one edge);
  everything else keeps the ordinary rule, and explicit `from_side` / `to_side` opts out.
- Ports are allocated by the **border's** capacity again, not by the text size: an 18-row box with a
  one-line label has 16 cells down each side, so a side no longer collapses to a single anchor when
  its label happens to be one line. A side with fewer than two cells that cannot hold its group
  moves the whole group to a side that has room and also faces the other box; the surplus endpoints
  otherwise move individually, choosing the side closest to the target instead of the next one
  clockwise. This fixes `systemd.gtui` at 1:1: `basic.target` keeps 16 arrowheads down its full
  right edge (instead of one plus four `v` on top, eight `^` on the bottom and a wrap around the
  left) and `dbus.socket` the same on its left.
- `layered` only forces a vertical side for adjacent ranks when the two boxes do not overlap
  vertically; two boxes side by side that merely start at a different row keep their left/right
  edges.
- The last-resort route no longer draws a line that stops halfway: when the straight fallback is
  blocked the edge draws nothing instead of leaving a dangling stroke.

- When a side runs out of cells the endpoint that moves is now chosen by gain instead of by edge
  order: plain lines move before arrowheads, and only the surplus count moves (a side with 16 cells
  and 17 ends moves exactly one). A one-row `none` node keeps its single-cell sides and shares them
  between plain lines rather than being pushed to the top or bottom.

### Changed

- Port and arrow ownership is now an explicit role model instead of "whichever edge
  last wrote the cell": a cell's port role is either `Arrow` or `Line` (never both),
  an arrowhead keeps a set of owning edges (`arrow_owners`) plus, per edge, the
  strokes / ports / arrows it actually owns. Selection, the E-mode overlay and the
  arrow colour no longer consult `edge_cells` (which stays as the hit-testing union).
- Consequences:
  - A plain connection end no longer takes a cell that an arrow end owns, so
    selecting a forward edge (`dbus.service -> dbus.socket`) no longer shows an
    arrowhead at its source (`<->`).
  - Only arrows the selected edge owns are highlighted; foreign arrowheads along
    the path (and at the picked edge's ports) keep their own colour.
  - An arrowhead shared by several edges is highlighted for every owner.
  - Routing treats other edges' ports/arrowheads as a soft obstacle (`+100`), so
    lines prefer to route around them instead of crossing them.
- Routes on `examples/real/systemd.gtui` shift (same arrow count and directions,
  three more rows of detours); the dump is stable across runs.

### Fixed



- A text node (`style=none`) endpoint no longer loses the corner where its edge turns: the cell just
  outside the port gets the hidden direction bit pointing back at the port, so the route draws
  `╭ ─ ╮ ╰ ╯` instead of a bare `─`/`│`. The port cell itself (the text) is still never drawn on, and
  a straight run stays straight. On `examples/fun/hongloumeng.gtui` three junctions gain their
  corner in `examples/fun/hongloumeng.gtui`; `systemd.gtui` is unchanged.

- The cells a selected edge's ports open onto are now taken from what was actually drawn
  (`Canvas::edge_out_cells`, recorded in `edge_full` / `path` / `edge_loop`), not from the port plan.
  When a side is full the plan has no entry for that end and the drawing falls back to `pick_port`,
  so a foreign arrowhead sitting on that cell was not suppressed: selecting
  `dbus.service -> basic.target` still showed `multi-user.target -> dbus.service`'s `>` at its
  source. It is hidden now, while the selected edge's own target arrowhead stays. The set is
  assigned once after every layer is drawn instead of being cleared per layer.

- A shared arrowhead now takes the colour of the edge that is currently active instead of the
  colour of the first edge that claimed the cell: the picked edge wins, then the single lit edge in
  neighbour view, then the first (visible) owner. In neighbour view on `fwupd.service`, the arrow
  into `dbus.service` is drawn in the `fwupd` edge's colour rather than the first owner's red; when
  several owners are lit at once the visible colour is kept (one cell, one colour). Applies to
  arrows between text nodes, to arrows embedded in a box border, and leaves the ordinary picture
  unchanged.

- A port cell's **outside** cell now carries the same role as the port (`Arrow` / `Line`), so a
  plain connection never starts on a cell an arrowhead is drawn in. `Canvas::outside_arrow` refuses
  to draw an arrow on a cell that a line end already starts from, and the E-mode overlay no longer
  repaints an arrow that `blit` hid for the selected edge. Selecting a forward edge
  (`dbus.service -> dbus.socket`) therefore no longer shows a foreign `>` at its source, in either
  state; the ordinary (unselected) picture is unchanged.

- A one-line text target (`dbus.service` in `systemd.gtui`) has exactly one arrow cell on each of
  its two usable sides, but four edges point into it. Once a side's arrow cell was taken, the port
  planner had nothing left and returned no port, so the route reached the box without an arrowhead
  (the `fwupd` and `wpa_supplicant` arrows were simply absent). Arrow ends now share the cell on
  their side when nothing else is free: the glyph is drawn once, its ink and owner stay with the
  first edge, and every sharing edge counts the cell as its own, so selecting any of them blinks it.
- The E-mode overlay used to repaint an edge's line glyph over an arrowhead belonging to another lit
  edge of the same centre, hiding the shared arrowhead again. Arrowheads stay on top there too.

- The selected edge is now painted over every other edge, including the other edges that E mode
  raises for the same centre. Before, in E mode the last drawn lit edge won the shared cells, so a
  selected edge was interrupted exactly where a neighbour edge ran along the same row.

- A port whose exit cell lied inside another box is no longer used: the edge (and its arrowhead)
  used to be painted under that box, so the arrow simply was not there. The planner now switches
  that endpoint to another side that has a way out (and overflow never lands on a covered cell).
  On `systemd.gtui` `fwupd.service` and `wpa_supplicant.service` now enter `dbus.service` from the
  right and the left with visible arrowheads (`dbus.service<` / `>dbus.service`).
- An edge could disappear completely: the port chosen on its side had its first step inside
  another box (two boxes overlap on screen), so the route had nowhere to go and the whole edge was
  dropped. `pick_port` now skips a side whose exit cell is a box cell, and when a planned route
  still fails the edge is re-planned once with both ends scanning the border instead of trusting
  the plan. On `systemd.gtui` this brings back the two edges into `dbus.service` that were
  invisible (all six of its neighbours now show their edge). The examples suite goes from ~44 s to
  ~66 s because those edges are now routed instead of being dropped.
- A cross cell keeps the colour of the shape you can see: the edge drawn first owns both the glyph
  and the colour, and a later edge (even when its group is the one under the cursor) no longer
  repaints that one cell in its own colour, which made a long red run look like it was cut by a
  blue square. Raising an edge (selection / `E`) still recolours it as a whole.
- An edge whose route cannot be found is no longer half drawn: the fallback used to return a single
  cell while the caller still painted the port stub, the arrowhead and a one-cell vertical, leaving
  a floating `^` under the box (visible on `basic.target` in `systemd.gtui`). A failed route now
  draws nothing at all -- no stroke, no port, no arrowhead.
- The route cache keyed documents by geometry only, so two documents with the same box rectangles
  but different text could reuse each other's planned strokes (and their ports). Every document now
  carries a process-wide id that is part of the key.

## [0.12.0] - 2026-11-06

### Added

- `examples/fun/hongloumeng.gtui`: 30 characters from Dream of the Red Chamber plus a title and five colour-coded relationship legends, with 32 undirected edges (blood, marriage, love, servant, kin).

### Fixed

- Self-loops were drawn twice when the planning pass went in: the loop owns border cells, so the
  planning copy took a port and the drawing copy picked a different one, which collapsed the loop
  into a straight line. `edge_loop` now only records nothing during planning (a loop is short and
  does not need to block other edges). A loop on a `none`-style (one-row) node also stopped hiding
  behind the normal port scan when its side was already taken by other edges -- it goes to the side
  centre instead, so it stays visible.
- Two `none`-style boxes whose texts end up on top of each other no longer erase single characters.
  Text is drawn for the box under the cursor / being dragged first and a box whose text would land
  on already drawn text now yields as a whole, instead of painting its wide-character continuation
  cells (a space) over the other box's first character, which looked like that character had
  disappeared. This only showed up with CJK names because those cells carry a half of a glyph.
- An explicit `from_side` / `to_side` that points away from the other box is now ignored: the edge
  used to leave the left side and arrive at the right side of a box that sits to its left, wrapping
  around the whole picture. A pin that only loses to a shorter way (say `up` with the target below
  and to the right) is still honoured, so the port can still be chosen on purpose.

### Changed

- The planned routes are cached (last four document/view combinations, keyed by the document
  revision, the box/edge geometry, the zoom, the viewport origin and the view switches that change
  which edges are drawn). Cursor movement, selection, menus and switching back to an already drawn
  tab no longer route anything; panning, zooming or editing re-routes. The cache lives in the
  renderer and is never written anywhere.

- `layered` / `tree` / `chain` layouts now record the row of every node, and an edge between two
  adjacent rows always leaves from the lower side and arrives at the upper side instead of picking
  the side from the two centres. A rank therefore reads as one vertical channel and the ports line
  up by column; edges that span more than one row keep the old centre-based choice, which keeps long
  spans from detouring around whole rows. The rows are not written to the file (they are redone by
  the next layout) and are dropped when the box count changes.

- Routing gained a planning pass: every edge in every layer is routed once with the already planned
  routes of the earlier edges as a soft penalty, and the drawing pass then follows those planned
  polylines instead of routing again. Two edges of the same group no longer run along one stroke
  (where the later one would be invisible), and a frame still costs one routing round rather than
  two. Edges whose endpoints are both point nodes, and edges with `via` points, are planned with
  the same pass but still recompute their (cheaper) L / straight legs while drawing.

- Ports are assigned per edge instead of "at most two anchors per side": three or more edges on one
  side of a wide enough box now each take their own cell, and so do three or more arrowheads. The
  cell is chosen so both ends line up (two facing boxes no longer jog by a cell) and stays near the
  content centre; assignment walks the file order, so adding an edge never moves existing ports.
  When a side is full, an arrowhead moves to the neighbouring side of that endpoint and a plain
  line may merge into the nearest junction (drawn as a `T`); a box too small at the current zoom
  keeps the old "scan the border for a free cell" behaviour, which also keeps arrows off the
  corners.

- Routing picks paths by a weighted cost instead of lexicographic (bends, then cost): length,
  10 per bend, 25 per crossing, 40 per cell that would reuse another edge's stroke (a reused stroke
  makes the later edge invisible for that stretch) and 6 for another group's ink. Fixed shapes are
  still tried first, but a detour that avoids a long shared stroke now wins, with a detour cap
  (3x the Manhattan distance + 40).
- The A\* fallback searches a 6-cell window first, then 24, then the whole document frame, so a box
  taller than the old fixed window no longer makes the edge stop at its border. Edge pairs whose
  endpoints are point nodes are routed with the same obstacle-aware code instead of a blind L (they
  used to be drawn straight through a box, which looked like a broken line because the box covers
  the stroke).
- Right drag is context-sensitive: on empty space or an edge it pans (2 cells of movement), and on
  a box it links that box — drag to another box and release to create the edge, release on empty
  space to cancel, release on the source for a self-loop. Under two cells it is still the menu
  click. Any box style works, including `point` / `none`.
- A dashed preview now follows the pointer for every kind of linking (right drag from a box, left
  drag from a border, `e` mode): with a box under the pointer the line runs to that box, otherwise
  it runs to the cursor cell, so the direction is visible before you reach a target. The preview
  never touches the document, never covers a box and never costs an undo step.
- Editing and clipboard are one-box-at-a-time now: `i` edits only the box under the cursor (a
  block selection is refused with a hint instead of writing one text into several boxes), and
  `<|new box|>` splitting applies to the in-place commit too.
- `S` splits the cursor box between the cursor line and the next one (first part stays, the rest
  moves into a new box on the right with the same style / colours / alignment / layer; edges stay
  with the original; refused on the last line, a `point` node and an edge note).
- `M` merges the selected boxes into the one under the cursor (else the first in reading order):
  texts joined with `\n`, internal edges dropped, boundary edges re-pointed at the merged box and
  duplicates collapsed, one undo step.
- `y` yanks a picture fragment without touching the document. `y` and `d` share one rule: the
  clipboard holds the boxes, their texts and the edges with **both** ends inside the selection
  (plus explicitly selected edges), while `d` still removes every edge touching the removed boxes.
- Default keys removed: `t` (the prompt path is `:text`), `a` (`:notes`), `x` (`d` cuts; the
  "boxes only" variant is gone), `V`, `Ctrl-q`, `Ctrl-i`, `z`, `=` and `_`. `toggle_labels` moved
  from `b` to `B`. `toggle_notes` and `confirm_selection` stay bindable but have no default key.

## [0.11.0] - 2026-11-05

### Changed

- SVG export draws border glyphs as vector `<path>` segments and centres every character in its
  cell, on a 9x18 px cell with a 15 px font. Before, the font's advance (8.42 px at 14 px) did not
  match the 8 px cell, so glyphs drifted about 0.4 px per column and box corners broke up.
- The jump list is global instead of per document: entries remember the tab as well as the cell, so
  `Ctrl-o` after `gf` (or any tab switch) goes back to the previous buffer and position, and
  `Ctrl-i` (`Tab`) walks forward again. Closing a tab drops its entries and shifts the rest.

### Added

- `w` / `b` (`jump_next` / `jump_prev`) cast a ray from the cursor along the picture's main axis
  (right when the drawing is wider than it is tall, down when it is taller) and move the cursor to
  the first **box or edge** the ray reaches — a connector between two boxes counts as a stop. The
  ray stops at the viewport edge, and a direction with nothing in it only prints a message.
  `toggle_labels` moved from `b` to `B` to free the vim keys.
- `i` edits the cursor box's text **in the box**: no prompt line, the frame grows as you type,
  `Enter` inserts a newline, `Esc` commits (one undo step) and `Ctrl-C` drops the draft. The caret
  starts on the character the cursor is on (the end when it is outside the text) and is the only
  cursor on screen — the terminal cursor is moved onto the draft, nothing is painted twice.
  Left/Right/Home/End move by character and line, `Alt` + arrow by word, `Up`/`Down` keep the
  column. On an empty cell `i` creates the box first and starts editing it (an untouched new box is
  dropped again on `Esc`). `t` still edits through the prompt (multi-selection and `<|new box|>`
  splitting), and a `point` node keeps the prompt because a one-cell name has no room for a draft.
- `Ctrl+G` (`edit_text_external`) edits the cursor box's text in `$VISUAL` / `$EDITOR` and writes
  the result straight into the box when the editor exits, as one undo step; `<|new box|>` splitting
  applies. The prompt's `Ctrl+G` also applies its result immediately now instead of leaving the
  text in the prompt for a second `Enter`.
- Custom URI schemes are configurable: any `scheme://…` link is looked up in a new `[links]`
  section (`custom = my-reader`) and the raw target is appended as **one** argument, run blocking
  with the terminal suspended. An unconfigured scheme only says `no handler for scheme …`. The
  core carries no vendor-specific scheme any more (there is a source audit test for it), and
  `--print-config` shows an empty `[links]` example.
- Link targets are parsed into a handler chain (`self` -> URL -> custom scheme -> local -> unknown) and
  can end in a **position**: `[x](./src/app.rs:10,4)` opens `$VISUAL` / `$EDITOR` at line 10,
  column 4 (nvim/vim get `+call cursor(10,4)`, other editors get `+10` and a note that the column
  was dropped), `[x](self:10,4)` jumps the current document's cursor to cell `10,4` and
  `[x](./other.gtui:10,4)` switches to that tab (opening one if needed) and jumps. URLs never take
  a position, `.dot` ignores it, custom schemes have no handler by default, and
  every jump is recorded so `Ctrl-o` goes back across tabs. The terminal suspend/resume for a
  positioned edit is the `Ctrl+G` path; a `true` / `false` / `:` `$EDITOR` stub now counts as
  unset.
- Each edge can pick its own arrowhead glyphs: `head` is `auto|ascii|arrows|triangles` in the
  `.gtui` file (format v10), settable from the right-click menu's `arrowhead` submenu or
  `:head triangles`, one undo step, previewed live like every other menu item. `auto` keeps
  following the global `--arrow` / `[prefs] arrow`, a new edge inherits the last chosen one, and
  files from v9 and older load with `auto`.
- A link keeps its link inside italics (`*[label](target)*`); bold already did.
- Text can carry links: `[label](target)` renders as the underlined `label`, the target takes no
  width, and `Enter` or `gf` on it opens the target. `http(s)://` and `mailto:` go to the opener,
  `file://` / `~/` / `./` / `../` / `/` are resolved to a local path (relative ones against the
  document directory), and a local `.gtui` / `.dot` opens as a tab instead of starting another
  graph-tui. The opener is `[prefs] opener`, then `$OPENER`, then `opener` / `xdg-open`; when it is
  the `opener` helper it is asked with `--which` and the `edit` answer runs with the terminal
  suspended, so `nvim` can take over. `Enter` is now `open_link` (`confirm_selection` keeps no
  default key and can be rebound).

## [0.10.0] - 2026-11-04

### Added

- Right-drag pans like middle drag or `Ctrl` + left drag, and a right **click** opens the action menu
  when the button is released: a right press is ambiguous, so nothing happens until it moves. Under
  two cells of movement it counts as a click and the menu opens at the pressed cell; two cells or
  more pans the view and no menu appears (even if you drag back to where you started). With a menu
  already open a right press still only cancels it.

### Changed

- The style menu (`s` / right click) remembers its **stack** per kind (box, edge, colour): every
  level you walked through, and the item you stood on in each. Opening it again goes straight back
  down the same path with the cursor on the item you picked, and `h` walks back to the exact item
  you came from instead of resetting to the first one. So changing a colour twice is `s`, `l`,
  `Enter`. The `edit text…` entry is gone from the box menu (use `i` / `t`); `delete` stays as the
  last item.

## [0.9.0] - 2026-11-04

### Added

- `examples/fun/uk-dynasties.gtui` follows the English/British royal houses from Wessex to
  Windsor, with the Scottish Stewart line joining in 1603: 17 `point` nodes, one line each, and no
  edge labels. `examples/fun/dynasties.gtui` grows to 50 content nodes: 44 `point` regimes plus six
  one-line `none` labels for the Warring States (Qi / Chu / Yan / Han / Zhao / Wei), which branch
  from the Eastern Zhou and merge into the Qin.
- Go-to sequences: `gg` puts the cursor on `0,0`, `{x},{y}G` jumps to that cell (read as `x,y`,
  like the status line) and `{n}G` to row `n` with the column unchanged; the view **centres on the
  landing cell** and the jump goes into the jump list. A jump that has to move the view now lands
  exactly on the cursor instead of covering only 85% of the distance, which used to leave a far
  jump looking like nothing happened. Counts (`5l`) still work, and any sequence that is still
  waiting (`12`, `100,100`, `g`) is echoed on the **right end of the bottom line** like nvim's
  `showcmd`.
- `/` searches the **text** in the document, not just node names: node labels (substring, any
  position), aliases and pinyin initials, group names and region titles. A hit on a group or a
  region collects the boxes inside it, so `n` / `N` walk real jump targets — and every matched box
  is drawn in search-yellow (frame, text, point glyph and its label) so you can see what matched.
  A text search no longer touches the group focus — that used to light up every other node in the
  same group, so one match looked like a whole chain; a bare number still focuses that group, and
  `Esc` restores the focus you had before searching. Ids are not searched, and the search prompt
  says what is.

### Fixed

- A text box no longer vanishes when the view is panned so that it crosses the edge: the whole
  text used to be skipped as soon as its region started left of (or above) the viewport, or ended
  right of it. Box text is now drawn per cell with a column clip and a per-row check, so the part
  that is on screen stays visible. `text::put_link_clip` does the clipping (and still reports the
  link cells of the visible half). A test covers a text box clipped by the left and by the top
  edge.
- `Ctrl-e` (`E`) could not select an edge once the view was scrolled: the candidate table is keyed
  by **screen** cells but the cursor was passed in canvas cells, so the lookup only matched at the
  default centre. The cursor is projected first now (covered by a test).

- Selecting an edge no longer shows a stray arrowhead at its far end: when another edge's arrow
  sat on a cell the selected edge runs through, the glyph stayed the foreign arrow (so an edge
  looked bidirectional because another edge's `<` sat on the shared cell). A raised edge now wins the
  glyph on its own cells and keeps its stroke.

### Changed

- Point-node labels are no longer dropped when their four standard slots are blocked: a node that
  sits on a crossing (for example the Eastern Zhou in `dynasties.gtui`) now gets its name on the
  offset cell above or
  below, which is usually free while the centred slot is not.
- Edge ports are fixed anchors instead of a greedy search for a free border cell: the anchor is
  measured from the node's **text**, a side carrying one edge (or three and more) uses the middle
  anchor, two edges get the two anchors nearest it, and a side never uses more than two. Adding an
  edge no longer reshuffles the others, `none` and framed styles keep the same anchor, and zooming
  cannot send an edge to another side. The trade-off: several incoming edges on one side share a
  single arrowhead.
- `0` only puts the zoom back to `1:1` and leaves the picture where it is: going to the origin is
  `gg` now, so resetting the view no longer jumps the map around. Opening a file still centres it.

## [0.8.0] - 2026-11-04

### Changed

- Keyboard cursor movement scrolls like nvim: the view stays put until the cursor reaches a
  two-cell margin, then every further step scrolls the picture by exactly one cell **immediately**
  while the cursor keeps its **screen line** (only its logical cell advances). Scrolling here is
  not eased — an animation would move the cursor down one cell and then pull it back, which reads
  as a jump. Jumps (search, `n` / `N`, click, jump history) stay animated, and all mouse gestures
  are unchanged.

### Fixed

- A point-node edge no longer routes straight along an edge that is already drawn: two edges that
  occupy the same cells collapse into one stroke, so the later edge looks invisible while the
  earlier one's arrowhead sits on it, which makes the selected edge read as bidirectional. The L
  now picks the other corner when the first one would duplicate an existing run of the same axis
  (crossings still share a single cell, as before).
- Edges keep their shape while the view moves: routing now looks at the whole document
  (every node is an obstacle, and the "this cell already has a stroke" state is kept outside the
  viewport too) instead of only at the visible cells, so panning and cursor scrolling are a pure
  translation of the picture and a long edge whose node has left the screen still shows the part
  that is on screen.

- `Ctrl-o` / `Tab` (`Ctrl-i`) walk a proper jump list: besides search hits, `n` / `N` and mouse
  clicks, every edit records its position — creating a box, editing text, changing a style — while
  plain cursor moves do not. `Ctrl-o` from anywhere first notes where you are and then goes back to
  the last place you worked.


### Added

- Six hand-placed joke graphs under `examples/fun/` (`owl`, `left-pad`, `git-graph`, `unix`,
  `invaders`, `dynasties`), listed in `docs/examples.md`. They use `geo` layout, so the stored
  coordinates are the picture; `invaders` is pure pixel art built from 46 single-cell text boxes,
  and `dynasties` is a 44-regime top-down Chinese-dynasty DAG of `point` nodes with one-line CJK
  labels placed around them: edges branch where regimes coexisted and merge where one power
  reunified, with no edge labels. The native example test walks `examples/fun/` as well.
- `<|new box|>` inside the text prompt splits one box into several: the text before the marker
  stays in the box, each following segment becomes a new box to its right (top aligned, one cell
  apart, nudged right/down when the space is taken) that copies the source box style, colours,
  fill, text alignment and layer. Edges and notes stay on the original box; the cursor does not
  move and the whole split is one undo step. Only single plain boxes split: multi-selections, edge
  notes and `point` nodes keep the marker as ordinary text, and so do `:text` and headless `text`.
  `\<|new box|>` is a literal.

## [0.7.0] - 2026-11-04

### Changed

- The bottom of the screen is **two lines** on terminals with at least 8 rows (shorter ones keep
  the single line): the upper line shows `[n/m] path *` + mode (`NORMAL` / `SELECT` / `LINK` /
  `COMMAND` / `SEARCH`) + zoom on the left and the working directory plus the cursor cell `x,y` on
  the right; the lower line carries the command/prompt/search input, the `:` path hint and the last
  message or error. Long paths truncate from the left so the file name survives, then the working
  directory is dropped. The map loses the extra row; `--dump`, `--export` and headless render do
  not.
- The default UI language is now **English** (`Lang::default` and `view.lang` in new documents).
  `--lang zh`, `:lang zh` and an existing document whose `view.lang` is `zh` still switch to
  Chinese. Style menu titles, help and the status line are fully translated, so an English UI
  shows no CJK.
- Status, command, prompt and search lines draw with a bright but **non-bold** ink; only cursors
  and selections stay bold.

## [0.6.0] - 2026-11-04

### Added

- `i` / `t` prefill the node's current text (cursor at the end), so renaming is editing rather than
  retyping; a multi-selection is prefilled only when all boxes share the same text.
- The prompt, the `:` command line and the `/` search share one line editor: left/right, Home/End,
  `Ctrl-A/B/E/F/K/U/W/D`, Delete, `Alt-Backspace` (kill the word before the cursor, like `Ctrl-W`),
  and word motion with `Alt-left`/`Alt-right` or `Alt-B`/`Alt-F`. Typing inserts at the cursor.
- Config: `edge_color` / `text_color` in `[prefs]` (`auto` = today's behaviour, or `#rrggbb`) set
  the ink for edges and text that do not carry a colour of their own; both `#ffffff` gives a
  monochrome picture. Explicit per-element colours still win.
- A new box copies the style, colours and alignment of the box you last had selected **or just
  restyled** through the `s` menu / `:box` / a colour verb; a new edge copies group / line style /
  corner / colour / background of the last selected edge. A block selection is not "a selected
  element", so it neither updates the template nor gets inherited.

### Fixed

- Changing a box style keeps the **text** where it is and reshapes the box around it. Switching to
  `none` now produces exactly the picture you would get if the node had always been `none` (the box
  shrinks to the text, edges attach to it, no phantom border), `point` puts the glyph on the first
  character's cell, and a frame grows around the text without moving it.

## [0.5.0] - 2026-11-03

### Added

- `graph-tui new.gtui` on a path that does not exist yet opens a **new file** the way `nvim` does:
  an empty document bound to that name, written by `:w`. The same applies to `:e` and `:tabnew`;
  missing `.dot` / `.canvas` files are still an error (import-only), as are `--dump` / `--export`
  on a missing input. `R` on such a buffer says the file does not exist yet.
- A POSIX `install.sh`: `curl -LsSf https://raw.githubusercontent.com/mixsoulgithub/graph-tui/main/install.sh | sh`
  downloads the matching release archive, verifies its `.sha256`, and installs to `~/.local/bin`
  without sudo. Supports `--version <v>` and `--dir <path>`.
- `examples/real/hangzhou-metro.gtui`, a 262-station Hangzhou metro map generated from the
  metro-tui OSM data, with line groups, interchanges, branches and searchable station names.

### Removed

- **The legend panel is gone (breaking).** The `.gtui` format goes to **v9**: a leftover
  top-level `legend` object and `view.legend` in a v8 file are still read, but the content is
  dropped (not converted into boxes) and neither key is written again. Removed with it: `--legend`
  / `--no-legend`, the `:legend` verb (toggle / `title` / `add` / `rm`), the headless `legend` /
  `legend_set` / `legend_add` / `legend_rm` ops and the `legend` field in the `info` / `render`
  responses, and the right-hand panel itself (the map now uses the full row, so `--dump`, `F` and
  exports got wider). Draw a key into the picture instead: `none` or framed boxes, a short edge,
  the group colours, and `geo` layout to keep it in place.

## [0.4.0] - 2026-11-03

### Added

- Star-shaped graphs (one hub, all other nodes degree 1) get a "fan" layout in `tree` / `auto`:
  leaves split into up to four vertical columns of ten, two per side, hub on the vertical middle
  line. `examples/limits/star40.dot` goes from a 527-cell-wide row to a 61x19 block. The resolved
  profile is `star`; a reverse star (all arrows into the hub) keeps the normal tree.
- The edge style menu now exposes explicit ports: `s` on an edge -> ports -> from / to -> `auto` or
  `left` / `right` / `up` / `down`. It runs the same `fromside` / `toside` commands as the prompt,
  so live preview, one undo step and cancel behave like the rest of the menu. Mixed selections
  tick nothing.

### Fixed

- An arrowhead no longer disappears when another edge crosses its cell: arrows are drawn above
  every stroke and keep their own colour. One cell still holds a single arrow; the edge raised by
  a selection or by `E` wins over an arrow of a covered edge.
- `E` (neighbour view) now raises the lit edges: a highlighted edge stays continuous where other
  edges cross it instead of dropping a cell at every crossing.

## [0.3.0] - 2026-11-03

### Added

- Tabs: several documents in one process. `graph-tui a.gtui b.dot` opens one tab per file; each
  tab keeps its own document, view, undo history, source path and external-change stamp while the
  clipboard stays shared. `:tabnew [path]` / `:tab <n>` / `:tabnext` / `:tabprev` / `:tabclose [!]`
  / `:tabs`, plus `Ctrl-t` / `Ctrl-n` / `Ctrl-p` / `Ctrl-w`. The status line shows `[2/4] name *`;
  `:tabclose` and `:e` refuse to drop unsaved changes unless forced with `!`.
- Layout profiles: `auto` is the default for new documents and imports. It reads the structure
  (components, cycle rank, tree defect, density) and picks `chain` for a path or a pure cycle,
  `tree` for a tree/forest, `layered` otherwise, `relax` for clique-like graphs (with a
  `dense_graph` warning). Disconnected graphs are packed block by block (`components_packed`).
  New `tree` (tidy, parents centred over their subtree) and `chain` (straight main line, spurs
  below, deterministic cycle break) layouts; `r` now cycles geo -> relax -> force -> layered ->
  tree -> chain. `LayoutReport` gained `profile` / `components`, exposed by the headless `layout`
  op; the status line shows `auto(tree)`.

### Changed

- Dragging boxes works at any zoom (it used to snap the view back to `1:1` and swallow the first
  move). The cursor and the selection rectangle follow the same canvas delta, the rectangle is
  hidden while dragging, and the whole drag stays one undo step.
- Opening a document (`graph-tui file`, `:e`, `:e!`) resets the view like pressing `0`: `1:1`,
  centred on the picture. The `zoom` / `center` stored in the `.gtui` file are still saved and are
  still used by `--dump` / image export, but they are no longer restored when opening interactively.
- Overlapping edges no longer merge into junction glyphs (`+`, `|-`, `T`): a cell shows one edge's
  own stroke and the edge underneath ends there, so a crossing reads as a vertical stroke over a
  horizontal one. The first drawn edge stays on top and selecting an edge (click cycling or
  `Ctrl-e`) raises it so the covered one comes forward. Shape ownership is per edge now, not per
  group.

## [0.2.0] - 2026-11-02

### Added

- Edge ports (`from_side` / `to_side`, format v8): `:fromside`, `:toside` and
  `:port from=… to=…` pin which side of a box an edge leaves from / arrives at; `auto` (the
  default, and what every older file gets) keeps the old centre-based choice. `.dot` round-trips
  the same attributes; point nodes ignore a pinned side.
- Mouse gestures: drag from a boxed node's border onto another box to create an edge, drag a
  selected edge's endpoint to reconnect it (other attributes kept), and drags auto-pan near the
  viewport edge. Dragging inside a box still moves it; `e` / `:link` are unchanged.
- Regions (`regions` in the `.gtui` file, format v7): a titled frame derived from its members'
  bounding box (plus padding, widened for the label), nested up to any depth, `collapse` hides the
  members and their edges, `:region new/add/rm/del/collapse/expand/label/color/style` edit them.
  `.dot` `subgraph cluster_*` imports as a region and exports back (colour/style/collapse lossy).
  Older files load with no regions; saving always writes v8.
- `--ascii`: a pure-ASCII glyph set (`- | + o @`) for terminals without box-drawing characters.
  A single `Glyphs` table now owns frames, junctions, corners and point glyphs; double/heavy
  frames collapse to single lines and the legend samples follow the same table. Also available as
  `[prefs] render = ascii` and as `ascii: true` on the headless `render` op; `--arrow arrows` /
  `triangles` falls back to ASCII arrows with a warning. SVG/PNG export honours it.
- `layered` grew dummy nodes for long edges, alternating barycentre sweeps, a transpose pass and a
  best-of-two choice against the old ordering, all scored by the final geometry; the report
  carries the resulting crossings. Spacing is configurable (`lane_gap`, `layer_gap`, `margin` in
  `[prefs]`, or `--lane-gap` / `--layer-gap` / `--layout-margin`, or the same fields on the
  headless `layout` op).
- Labels are no longer dropped silently: the renderer records every point-node name that had no
  free slot (`FrameHit::labels_skipped`), the status line says `N label(s) did not fit`, `--dump`
  prints one stderr line, and headless `render` exposes `labels_skipped` plus
  `warnings: [{code: "label_not_placed", box}]`.
- `layout::apply` returns a `LayoutReport` (crossings, reversed edges, warnings); headless `layout`
  returns those fields and `edges_reversed` is a warning with a stable code.
- Zoom is anchored: the wheel keeps the cell under the pointer, `+` / `-` keep the cursor cell
  (1.25 and 1.1 per step, snapping to `100%` inside 6%). Lower detail levels: below 60% no text
  is drawn, below 30% boxes are solid blocks, and the status line shows the percentage plus
  `LOD`. `--dump` / export ignore LOD.
- The source file is watched for external changes (size + mtime, one `stat` per idle poll): an
  unmodified document is reloaded automatically; a modified one gets a persistent warning,
  `R` reloads (a second press drops unsaved edits), `:e!` forces it, `:w` overwrites.
- Path hint while typing a `:` verb: the status line's right side shows the resolved absolute
  path, plus `(overwrite)` for a `.gtui` source or `(source .dot stays untouched)` for an
  imported one. Truncated from the left, so the file name stays visible.
- `Tab` after `:w` / `:wq` / `:save` with no argument fills the default save path (still
  editable); `Tab` after `:e` / `:w` / `:save` / `:export` completes real paths - subdirectories
  end in `/`, `~/` works, hidden entries need a typed `.`, and the filesystem is only scanned on
  `Tab`. `:e` lists just `.gtui` / `.dot` / `.canvas`.

### Changed

- Entering an edit from a zoomed view snaps back to `1:1` anchored on the cursor instead of
  re-centring on the box (the old behaviour made the picture jump). `ZOOM_MAX` is 16, not 64:
  glyphs do not grow with zoom, so 64 only emptied the screen.

- Inline text styles are markdown now: `**bold**` and `*italic*` (the old `/italic/` form is gone;
  a `/` in a label is a plain character again). Bold may contain italic; an unclosed marker is text.

### Fixed

- `relax` (and the final polish pass) measured every gap with one number - the largest box
  width - in both axes, so a stack of one-row boxes was pushed tens of rows apart and the two
  clusters of a star graph ended up hundreds of columns from each other. Spacing is now per
  axis (box height vertically, box width horizontally), the polish grid follows the same
  ratio, and the anchor no longer re-scales to the current bounding box (which let the picture
  ratchet outward every 20 iterations). `examples/real/cargo-deps.dot` drops from 1665x126 to
  321x27; `systemd.dot` from 408x511 to 319x32.
- Completion replaced only the last space-separated word, so a path with spaces was cut apart.
  It now replaces the whole argument (everything after the verb).
- The terminal cursor in the `:` command line, `/` search and the prompt line is placed by the
  raw character width. `:w /examples/` used to stop one cell short of the final `/` because the
  path was parsed as an italic span. Markup is only interpreted in node text.

## [0.1.2] - 2026-11-01

### Fixed

- The editor bridge's temporary file names are monotonic within the process: after `Drop` removes
  one, the number is not reused (parallel tests could otherwise collide with a file another call
  had just created).
- The editor bridge tests no longer write a `.sh` script and run it (which hit `Text file busy`
  when tests ran in parallel); the shell snippet goes straight into `edit_with`.

## [0.1.1] - 2026-11-01

### Added

- Key and preference config: `config.ini` takes `[prefs]` (arrow / history / lang / cursor / mouse)
  and `[keys]` (rebind in normal mode, `none` to unbind); `--print-config`, `--init-config
  [--force]`, `--config`, `--no-config`; a parse error reports `path:line` and exits non-zero.
- An English-first README and a `docs/` split (usage / format / headless / config / examples /
  limits); a demo GIF.

### Changed

- `--dump` / `--export` never draw a cursor; the help text no longer claims dump omits the legend
  (`--drawn-cursor` only affects the TUI).
- The crate package excludes `*.gif`.

### Fixed

- Wrong descriptions of `--dump` / `--drawn-cursor` in the help text and the docs.

## [0.1.0] - 2026-10-31

First release.

### Rendering

- Orthogonal routing (ports on the border, jogging, one edge breaking under another), `**bold**` /
  `/italic/` in box text, left / centre / right alignment.
- Six node styles: `point` / `none` (text only) / `single` / `rounded` / `double` / `heavy`; nodes
  and edges take their own colour, edges have solid / dashed / dotted lines, four directions,
  rounded or sharp corners and manual `via` points.
- One colour per group; a cell shared by two groups is resolved as "cursor's group > layer >
  draw order".
- Edge labels: a `none` text box bound to an edge, strictly one-to-one, deleted with the edge;
  `:edge-labels` shows or hides them, `:relabel` puts them back.
- Multi-line text: the box grows by a row per line and by the widest line, per-line alignment and
  bold/italic apply.
- Self-loops: a small hook that leaves one side of the box and comes back into a neighbouring side.
- Layouts: `geo` / `relax` / `force` / `layered` (Sugiyama-lite), overlap removal, edge labels
  pinned.
- View: infinite canvas, pan / zoom, fit (`f` / `F`), group focus, layers, neighbour highlight
  (`E`), block selection, a real terminal cursor or one drawn into the picture.

### Editing

- Create a box (`i` / `:new`), edit its text (`t` / `:text`), two-step linking (`e` / `:link`),
  clipboard (`d` / `x` / `p`), style and colour menus (`s` / `c`), undo / redo, `:w` / `:wq`.
- Mouse: click to move the cursor, double-click empty space for a new node, drag a box or a
  selection, Ctrl+drag or middle-drag to pan, the wheel to zoom.
- `Ctrl+G` in the bottom-line prompt hands the content to `$VISUAL` / `$EDITOR` (falling back to
  `vi`) and reads it back on exit.

### Format and tooling

- `.gtui` document format **v6** (JSON, integer cell coordinates; reads v1 through v6).
- `.dot` / `.canvas` are import-only; `.dot` exports as a best-effort, lossy view with `label` and
  escaped line breaks.
- `--dump` prints the picture as plain text or true-colour ANSI; `--export` writes `.svg` / `.png`
  (`rsvg-convert`) / `.canvas` / `.dot`.
- The `headless` subcommand: JSON in / JSON out, line protocol plus `--batch`, covering building,
  attributes, layout, rendering and export.
- No per-graph `.cfg` override layer: startup state comes from the command line (`--layout` /
  `--at` ...) or from the document's own `view`.

[0.23.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.23.0
[0.22.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.22.0
[0.21.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.21.0
[0.20.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.20.0
[0.19.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.19.0
[0.18.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.18.0
[0.17.2]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.17.2
[0.17.1]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.17.1
[0.17.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.17.0
[0.16.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.16.0
[0.15.1]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.15.1
[0.15.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.15.0
[0.14.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.14.0
[0.13.1]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.13.1
[0.13.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.13.0
[0.12.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.12.0
[0.11.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.11.0
[0.10.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.10.0
[0.9.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.9.0
[0.8.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.8.0
[0.7.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.7.0
[0.6.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.6.0
[0.5.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.5.0
[0.4.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.4.0
[0.3.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.3.0
[0.2.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.2.0
[0.1.2]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.1.2
[0.1.1]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.1.1
[0.1.0]: https://github.com/mixsoulgithub/graph-tui/releases/tag/v0.1.0
