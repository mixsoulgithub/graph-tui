# Document format `.gtui`

A native document is a JSON object; `type` is used for self-validation and `unit` is always `cell`:

```json
{
  "type": "graph-tui",
  "version": 11,
  "source": "graph-tui 0.23.0",
  "unit": "cell",
  "groups": [{"id": "g0", "label": "", "color": "#4c8ef8"}],
  "layers": [{"name": "", "order": 0}],
  "boxes": [
    {"id": "b1", "at": [10, 4], "size": [9, 3], "style": "rounded",
     "color": null, "fill": "#1b2440", "layer": "", "terms": ["central", "zx"],
     "edge": null},
    {"id": "b2", "at": [30, 4], "size": [8, 1], "style": "none",
     "color": null, "fill": null, "layer": "", "terms": [], "edge": "e1"}
  ],
  "texts": [
    {"id": "t1", "text": "Central\nsecond line", "at": [11, 5], "box": "b1", "color": null,
     "bg": null, "align": "center", "layer": ""}
  ],
  "edges": [
    {"id": "e1", "from": "b1", "to": "b2", "dir": "both", "group": "g0",
     "style": "solid", "color": null, "bg": null, "corner": "sharp",
     "from_side": "auto", "to_side": "auto", "head": "auto",
     "via": [[12, 5], [12, 9]], "layer": ""}
  ],
  "view": {"center": [20, 10], "zoom": 1.0, "layout": "layered", "cursor": [11, 5],
           "focus": [], "node_labels": false, "lang": "zh", "layer": null,
           "side": 2.0, "cycle": null, "orientation": "auto",
           "edge_labels": true},
  "regions": []
}
```

Key points:

- Boxes, texts and edges are three record types; boxes and texts are **strictly one-to-one** —
  a text always belongs to exactly one box.
- Coordinates are integer cells and `at` is the **top-left corner**. `style` has six values:
  `single` / `rounded` / `double` / `heavy` draw a frame; `point` occupies one cell and draws a
  node glyph; `none` **draws nothing** — the area holds text only (width follows the longest line,
  height follows the line count). Edges still route around it but never draw T-connectors or
  arrowheads on top of it — the arrowhead lands on the cell just outside.
  Ports still follow the border rules: several edges at one node each take their own entry/exit
  point (they are just not drawn), so they never pile onto the same cell.
  **`style` may be omitted and defaults to `none`**: a node with no style is just one line of text
  (`i` / `:new` create that by default).
- Text can be **multi-line**: `\n` splits lines; every other control character is rejected
  (imports included). A box grows with the line count (`none`: height = lines, width = longest
  line; framed: height = lines + 2, width = longest line + 2, at least 4 wide and 3 tall).
  Inline styles are Markdown's `**bold**`,
  `*italic*` and `~~strike~~` plus the HTML elements below (they nest, mixing `**` and tags is
  fine; an unclosed marker or tag is literal text and never swallows what follows); they and
  alignment apply per line. A point node has a single name; newlines are invalid there. The canonical form keeps no
  trailing blank line (the editor bridge strips exactly one trailing `\n`; interior blank lines are
  preserved); `"\n"` is two lines.
- Loading validates everything: unknown keys, duplicate keys, duplicate ids, dangling references,
  unknown layers, non-integer coordinates, two texts on one box, and text that does not fit the box
  (`lines > height - 2` or `longest line > width - 2`) are all rejected with a JSON path.
- **Inline markup: Markdown first, HTML where Markdown has no syntax.** Markdown gives
  `**bold**`, `*italic*`, `~~strike~~` and `[label](target)` links. The HTML inline elements give
  `<u>…</u>` underline and `<b>` / `<i>` / `<s>` (the same three meanings as the markers), plus
  `<span style="…">…</span>` for colours and the rest: `color`, `background-color` (or
  `background`), `opacity: <0..1>` (drawn dim), `font-weight: bold|normal`,
  `font-style: italic|normal`, and `text-decoration: underline|line-through|none`. Colour values
  are `#rrggbb`, `#rgb`, the 16 CSS basic names, `inherit` (back to the inherited colour) and
  `transparent`; declarations a terminal cannot draw are ignored. Tags nest by a stack, so
  `</u>` closes the innermost `<u>`, and an unknown, unclosed or out-of-order tag stays on screen
  as text. The markers take no width, so alignment, wrapping, search and hit-testing see the
  plain text. Write a literal `<` as `\<` (Markdown escape) or `&lt;` (`&gt;` and `&amp;` decode
  too), which is how `<|new box|>` stays ordinary text. The layer order is: box/text defaults,
  then inline, then the link underline, then transient UI (search highlight, cursor, dim) — the
  transient state always wins, so a red run still gets the search background when it matches.
- Colours are independent layers: `box.color` is the **border**, `box.fill` the **interior fill**
  (ignored for points and `none`), `text.color` the **glyphs**, `text.bg` the **text background**
  (only under the glyph cells, takes priority over `fill`), `edge.color` the **line**, and
  `edge.bg` the **line background** (only on cells the edge passes through). `text.bg` / `edge.bg`
  are optional (old files without the key still load) and accept `null`. `text.align` is
  `left|center|right`; the left/right padding is only visible when the box is wider than the text.
- Group colour comes from `groups[].color` and paints the edges in that group plus the boxes they
  touch. A document always has at least one group; a group **without a label** is structural
  (edges need a group to join) and takes the default ink, so linking two plain nodes leaves them
  white. Labelled groups keep their colour.
- `edge.dir` is four-state `none|forward|back|both` (no longer just directed/undirected);
  `edge.corner` is `rounded|sharp`. Defaults are `forward` and `rounded`.
- `edge.head` picks that edge's arrowhead glyphs: `auto`, `ascii` (`^ v < >`), `arrows`
  (`↑ ↓ ← →`) or `triangles` (`▲ ▼ ◀ ▶`). `auto` (what old files get, and the sane default)
  draws the `^ v < >` shape. Change one edge from the right-click menu (`arrowhead`) or with
  `:head triangles`; a new edge inherits the last chosen one like the other edge styles. ASCII
  output (`--ascii`, `[prefs] render = ascii`) always draws `^ v < >`, whatever the edge
  stores.
- An edge may **connect a node to itself** (`from` equals `to`): it is drawn as a small hook that
  leaves one side and comes back on an adjacent side, with the arrowhead on the returning end. It
  is not part of a "line" (it does not join series) and layouts do not layer it, but it can be
  selected, restyled with `:style` / `:text`, and exported like any other edge.
- `view` is view state only (centre, zoom, cursor cell, focus, layer, language, orientation…);
  it does not affect geometry, and **zoom is never multiplied into coordinates** when saving.
  `view.cursor` is a `[x, y]` cell; a box id in older files is converted to that box's text origin
  on save.
- An edge label is **a text box bound to an edge**: a box with `style: none` plus
  `"edge": "<edge id>"`. The text is the edge label and the box's own `at` is its position (no per-frame
  placement). It is strictly one-to-one: one edge has at most one edge-label box, one box binds to at
  most one edge. Deleting the edge deletes the edge-label box too (one undo step). Rendering never moves
  it; `i` on a selected edge creates it (suggested position = midpoint of the two centres shifted
  right by one cell, avoiding other boxes, computed once), and `:relabel [all]` re-anchors it.
  Its text colour follows the edge by default. `view.edge_labels` is the switch (missing key reads as
  `true`): when off the edge label is not drawn, is not an obstacle, takes no space, and cannot be hit.
- Saves write `.tmp` and rename; a failed validation never overwrites the original, and saving the
  same document twice produces identical bytes.

### Importing `.dot` / `.canvas`

- `.dot` is parsed as a Graphviz subset and converted to native: framed nodes get a box sized from
  their text (`widest + 2` by `lines + 2`), text-only nodes `widest` by `lines` (so a multi-line
  label needs no special case), point nodes become `1x1` points; metric `pos` is projected to cells
  once on this path (`geo` only makes sense there). Node style: `box=` wins; otherwise Graphviz
  `shape=point` (point) and `shape=none|plaintext` (text only) are recognised; with neither, the
  default is `none`. On export point nodes are written as `shape="point"` and other styles as the custom
  `box=` key. `.dot` escapes: `\n` / `\l` / `\r` all mean a line break, `\\` / `\"` are unescaped,
  and any other `\x` keeps its backslash (it used to be swallowed); export writes line breaks as
  `\n`. In a `.dot` read from elsewhere the node name goes into `terms` and `label` becomes the
  text; our own export writes the box id as the node name (`b1`, `b2`, ...), always writes
  `label=<text>` and marks the file `node_names="id"`, so two boxes with the same text stay two
  boxes and the ids do not become search aliases. A `.dot` without `pos` is laid out once on
  import (otherwise every node sits at the origin). Style attributes use custom
  keys Graphviz ignores: `fill`, `align=left|center|right`, `corner=rounded|sharp`, `size="WxH"`,
  `textcolor`, `textbg`, `edge_label=<edge number>`, `head=ascii|arrows|triangles`, `bg` (edge), plus
  cluster-level `color` / `box` / `padding` / `collapsed` / `layer` for regions. Edge direction
  understands `->` `<-` `--` and `dir=none|forward|back|both` (`dir=<name>` has priority).
- `.canvas` (Obsidian) converts at 8x16 pixels per cell; a canvas has no direction semantics, so
  every edge imports as `forward`.
- Both formats are **import only**: `.gtui` is the editable source, and after an import there is no
  native source path. **The first `w` writes `<stem>.gtui` next to the input**, leaving the
  original `.dot` untouched.
- `.dot` export happens only through an explicit `--export x.dot` / `:export x.dot`, and JSON
  Canvas through `--export x.canvas` / `:export-canvas x.canvas`; the `.dot` header says it is a
  lossy view and every lossy item is reported.
- The export writes `graph [pos_unit="cell"]` and puts `pos` in **cell units, y up** (Graphviz'
  convention), at the box centre, i.e. `pos="at.x + (w-1)/2, -(at.y + (h-1)/2)"`; `via` points are
  cell coordinates with `y` negated. Reading a `.dot` back with that marker restores the exact
  cells -- negative coordinates, even-width centres and box styles included -- instead of
  projecting onto the nominal canvas. A `.dot` without the marker (anything Graphviz or a human
  wrote) still gets the projection: scaled into the frame, y flipped. Graphviz itself only honours
  `pos` under `neato -n`.
- What the round trip keeps: box cells and sizes (explicitly resized ones included), style, border
  colour, fill, layer, terms, text with its colour/background/align (duplicate and empty texts
  included), edge direction, line style, corner style, forced ports, `via`, arrow head, edge colour
  (an edge that inherited its group colour comes back with that colour written out), the group
  colour (inferred from the edges), the layer list, and regions with their members, title, colour,
  border, padding, collapsed state and layer. What it cannot keep: the view (camera, zoom, cursor,
  visible layers, orientation), and the colour of a group that has no edges. A `.dot` written by
  hand or by Graphviz still merges same-named nodes, because there the name *is* the identity. Note
  boxes travel as nodes with `edge_label=N`, so the edge's `label` is not turned into a second edge
  label; a `.dot` from elsewhere still gets an edge-label box from its edge labels.
- All path arguments (`:w` / `:e` / `:export`, `--file` / `--export`) expand a leading `~`, and
  missing parent directories are **created automatically** (`:w ~/figs/a/b.gtui` makes the dirs).

Two version numbers, do not mix them:

- The **crate version** (`version` in `Cargo.toml`, `graph-tui --version`) versions the program
  itself; it is 0.23.0 now.
- The **`.gtui` format version** (`"version"` in the file) versions the document format; it is 11
  now. It only bumps on structural changes (v1 cursor as box id -> v2 cursor as cell -> v3 legend
  -> v4 edge labels -> v5 edge labels as bound boxes -> v6 multi-line text -> v7 regions -> v8
  explicit edge sides -> v9 legend removed -> v10 per-edge arrowheads -> v11 `node_labels` /
  `edge_labels`), and old versions are always read; saving always writes 11. The two are
  independent.

Migration details: v4 `edge.label` becomes a bound edge-label box; v10 files without `edge.head`
read it as `auto`; v11 still reads the old `view.labels` / `view.notes`. v9 dropped the legend:
old top-level `legend` / `view.legend` keys are read and discarded, never migrated (there is no
reliable mapping from a panel row to a box); saving writes neither key, so draw a key as content
(text-only boxes, a sample edge, group colours) instead.

## Regions (v7)

`regions` is a top-level array of cluster-like boxes. A region has no coordinates of its own: its
rectangle is the bounding box of its members plus `padding` (and it widens to fit `label`), so it
follows the boxes when they move.

```json
"regions": [
  {"id": "r1", "label": "connection setup", "color": "#22b46a", "style": "rounded",
   "layer": "", "padding": 1, "members": ["b1", "b2"], "collapsed": false}
]
```

- `members` are box ids or other region ids; a box may belong to at most one region, and nested
  regions must not form a cycle. Both are rejected on load.
- `style` must be a boxed style (`single` / `rounded` / `double` / `heavy`).
- A collapsed region draws as a small title bar with a `…` mark; its member boxes and the edges
  that touch them are not drawn (the data stays). Collapse is display-only.
- Regions are drawn under edges and boxes, so they never cover text; edges may cross a region
  border. The border and title are not picked by the cursor in v7 (commands address the region of
  the box under the cursor, or an explicit id).
- `.dot` `subgraph cluster_*` becomes a region on import and is written back on export; colour,
  style and collapse are lossy.
- Files before v7 have no `regions` key and load with an empty list.

## Edge ports (v8)

An edge may pin which side of a box it leaves from / arrives at:

```json
{"id": "e1", "from": "b1", "to": "b2", "from_side": "left", "to_side": "up"}
```

- Values: `auto` (the default, written explicitly) / `left` / `right` / `up` / `down`. `auto`
  keeps the previous behaviour: the side is chosen from the difference of the two centres.
- A forced side only affects that one endpoint; the other may stay `auto`.
- A forced side that faces **away** from the other box (the other box is entirely behind it, so the
  edge would have to wrap around) is ignored and that endpoint picks its side automatically. A
  pin that merely is not the shortest way (for example `up` when the target is below and to the
  right) is still honoured.
- Point nodes have no border, so a forced side is ignored for them (the TUI says so when you set
  one); `none` nodes do have a virtual border and honour it.
- Every edge endpoint takes its own cell on that side instead of sharing one or two anchors: the
  cell is chosen to line up with the other end (so two facing boxes line up on the same row or
  column) and to stay near the content centre. Edges are assigned in file order, so adding an edge
  never moves the ports of the edges before it.
- One side can run out of cells. A side with fewer than two cells (a `none` node one row high, or a
  three-row box looked at from the left/right) moves its whole group to a side that has room and
  points the right way; otherwise only the surplus endpoints move. A moved arrowhead picks the side
  whose outside cell is closest to the other box (a side facing away from it is the last choice),
  not simply the next one clockwise. An endpoint without an arrowhead may instead share the nearest
  existing junction, which the glyph draws as a `T`. When no side has a free cell at all, the port
  falls back to the side centre.
- The number of cells a side offers comes from the **border**, not from the text: an 18-row box
  whose label is one line still has 16 cells down its left and right edges.
- An edge that is short *relative to its two boxes* (`edge distance <= the largest box side`, both
  endpoints on `auto`) picks its two sides by trying all 16 pairs and preferring the one that can
  run straight, so a small box next to a wide one leaves and arrives along the same axis. Long
  edges keep the ordinary rule; a pinned `from_side` / `to_side` opts out.
- When a side is full the endpoints that move are chosen by how much the move gains, with a plain
  line preferred over an arrowhead (the arrowhead carries the edge's meaning, a line can also merge
  into a neighbouring one). Explicit `from_side` / `to_side` never move. A `none` node one row high
  keeps its one-cell left/right sides and lets several plain lines share them instead of moving
  them to the top or bottom.
- Several edges pinned to the same side fill the free cells of that side in order (the existing
  `border_slot` rule); arrow heads still get a cell of their own.
- In the TUI: select the edge and use `:fromside` / `:toside` / `:port from=… to=…`, or open the
  style menu (`s`, or right-click) → **ports** → start / end → side; the menu previews live and
  applies with one undo step.
- Files before v8 load with `auto` on every edge.
