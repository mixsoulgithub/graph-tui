# Keys and interaction

Every key, mouse action and `:` verb. `?` shows the short list; this is the full one.
Keys can be rebound: [config.md](config.md) has the file format, and `graph-tui --print-config` lists the action names.

- All coordinates are terminal cells; the cursor is a **cell**, not "the nth box".
- What sits under the cursor cell is what is selected: a box, an edge, or nothing.
- Verbs that change geometry or attributes need `1:1`: when zoomed in/out they first switch
  back to `1:1` anchored on the cursor, then run; the status line shows `VIEW` (`VIEW 150%` when
  zoomed, plus `LOD` when detail is reduced). `:layout` / `r` is the exception and runs at any
  zoom.

## Who eats a key first

Top to bottom; while a higher layer is open the lower ones get nothing:

1. Overlays: `?` help, the `:e` file picker, the right-click menu.
2. Bottom-line input: the prompt (`:text` opens it), the `:` command line, `/` search.
3. Normal keys.

`Ctrl` / `Alt` combinations only exist for the ones listed below; anything else is swallowed
(it never degrades into the bare key).

## Moving and selecting

| Key | What it does |
| --- | --- |
| `h j k l` / arrows | move the cursor **one cell**; a count prefix is the number of cells, `5l` = five to the right |
| `gg` | cursor to the origin cell `0,0` |
| `{x},{y}G` / `{n}G` | jump to that cell (`100,100G`; the pair is read as `x,y`, like the status line) / to row `n` with the column unchanged (`40G`); the view centres on the landing cell, and the jump goes into the jump list |
| `Ctrl-d` / `Ctrl-u` | jump half a screen down / up to the nearest node |
| `Ctrl-o` / `Tab` | back / forward in the jump list (cells, not boxes; it also switches tabs, so `Ctrl-o` right after `gf` opened another file comes back to where you were). A jump is recorded whenever you *do* something — create a box, edit text, change a style, search (`/`, `n` / `N`), click — and plain cursor moves are not, so `Ctrl-o` from anywhere returns to the last place you worked |
| `v` | start a block selection: the anchor is the cursor cell (empty space works too), moving the cursor grows it; boxes are judged by rectangle intersection, edges by their visible cells |
| `Enter` | open the **link** under the cursor; with an unconfirmed block selection it **confirms** the selection first instead (the far end is pinned, later cursor moves no longer change it). Bind `enter = confirm_selection` to get the old meaning back |
| `gf` | open the link under the cursor (same as `Enter`); with no link it says `no link under cursor` and does **not** fall back to the `F` fit |
| `Esc` | clear the selection if there is one, otherwise nothing (quitting is `:q` / `:wq` only) |
| `E` | isolate: show **only the cursor node**, its neighbours and the edges that touch it — every other box, edge, edge label, point label and region is gone, not dimmed. Nodes are drawn by the same ports and along the same routes as before, so the picture does not jump. Move onto a visible neighbour and the centre follows; hidden elements cannot be clicked, selected or picked. `E` or `Esc` exits and everything comes back; with no node under the cursor it just says so. The status line keeps `isolate <name>` while it is on |
| `Ctrl-e` | pick an edge: on a node it cycles the edges incident to that node; with stacked boxes it cycles the boxes first; off a node it cycles the edge candidates on that cell |
| `L` | cycle the layer filter (all → each layer → all); other layers are dimmed |
| `Ctrl-h j k l` | move the selected boxes (or the cursor box) by one cell; a count works (`10` + `Ctrl-l` = ten cells, one undo step). Cursor and selection follow; the view follows when the cursor leaves the margin |

## View

| Key | What it does |
| --- | --- |
| `+` / `-` / `0` | zoom in / out (anchored on the cursor, 1.25 per press, snapping to `100%` within 6%) / back to `1:1` **without moving the picture** — to go to the origin use `gg` (the canvas is infinite, panning has no bounds) |
| `f` | fit the focused group (or the cursor node's group) to the screen |
| `F` | fit the whole document (zoom caps at `1:1`, it never magnifies) |
| `space` | confirm, exactly like `Enter`: opens the link under the cursor, or confirms an unconfirmed block selection (`space` is easier than `Enter` when the other hand is on the mouse) |
| `z` | centre the cursor cell |
| `B` | point-node name labels on/off |
| `w` / `b` | cast a **horizontal** ray from the cursor — right for `w`, left for `b` — across the whole **picture** (not just the window) and move to the first **box or edge** it meets, scrolling the view there. Inside the window an edge counts as a stop; beyond it, where the strokes are not measured, the first box does. If that row is empty (vertical columns, table-like layouts) it falls back to the nearest box in the forward half-plane (right **or** below) or backward half-plane (left **or** above), measured to the box border — that is how a vertical stack is walked with `w` / `b`, and how a box hanging off to the side is reached. Nothing there only prints a message and leaves the cursor alone |
| `/` | search **text**: node labels, aliases and initials, group names, region titles (a group or region hit also collects the boxes inside it); the matched characters get a highlight background -- blue for the rest, orange for the one the cursor is on -- so only the word is painted, not the whole box; a hit that came from an alias or initials (the label has no such word) highlights the whole label. The rest of the picture keeps its colours. A bare number focuses that group instead |
| `n` / `N` | next / previous search hit (matches hidden by the `E` isolate are skipped; when every match is hidden the status line says so) |
| `r` | cycle the six concrete layouts `geo -> relax -> force -> layered -> tree -> chain` (this is one undo step; `auto` is not in the cycle) |
| `?` | key reference (any key closes it) |
| `:q` / `:wq` | quit / save and quit (`q` / `Esc` / `Ctrl-c` do not quit; a failing `:wq` keeps you in). Unsaved changes refuse both (any tab counts) and the status line names the way out: `:q!` discards, `:w` / `:wa` save, `:wq!` saves this buffer and drops the others, `:wqa` saves everything and quits |

## Building and editing

| Key | What it does |
| --- | --- |
| `i` | edits **one box: the one under the cursor**. With a box under the cursor: **edit its text in the box itself** — the caret starts on the character the cursor is on (the end only when the cursor is outside the text), the frame grows as you type, `Enter` inserts a newline, `Esc` commits (one undo step) and `Ctrl-C` drops the draft, no prompt line is involved; with edges selected: create an **edge label** and open the prompt (an empty box is dropped on `Esc` or empty `Enter`); with nothing there: create a box on the cursor cell (shifted right if it would collide) and start editing it right away — `Esc` on an untouched new box removes it again. A `point` node has no room for a draft, so it keeps the prompt. A confirmed block selection is refused (`select one box to edit`) instead of writing one text into several boxes |
| `:edge-labels` | edge labels on/off (there is no default key for it any more). Hidden edge labels are not drawn, not obstacles, take no space and cannot be clicked; edges re-route |
| `s` | style menu: boxes get box style / border colour / fill / text colour / text background / alignment / layer; edges get line style / direction / ports (from / to side) / corner / colour / group / waypoints / layer. It reopens where you last picked |
| `c` | colour menu: the box's border colour or the edge colour. Rows are `[prefs] menu_colors` in order (`01 #rrggbb` … with a swatch, the current one marked `*`), then `custom…`, then `auto`. `custom…` opens the bottom line (`nodecolor #`): the picture previews as soon as the text is a valid `#rrggbb`, `Enter` applies it as one undo step, an invalid `Enter` keeps the line open, `Esc` restores |
| `S` | split the cursor box between the cursor line and the next one: the first part stays, the rest moves into a new box on the right (same style / colours / alignment / layer); edges and edge labels stay with the original. Refused on the last line (`nothing after this line`), a `point` node and an edge label |
| `M` | merge the selected boxes into one: the box under the cursor (else the first in reading order) keeps its id / position / style, the texts are joined with `\n` in reading order, internal edges are dropped, boundary edges are re-pointed at it; one undo step. Needs two boxes |
| `y` | yank the picture fragment (boxes, texts, the edges with **both** ends inside the selection, plus any explicitly selected edge) into the clipboard; the document is untouched |
| `Ctrl+G` | edit the cursor box in `$VISUAL` / `$EDITOR` and write the result straight into it on exit — one undo step, no prompt line (`edit_text_external`) |
| `d` | cut: the boxes, their texts and every edge touching them are removed; the clipboard keeps the texts plus the edges with both ends inside the selection (boundary edges are removed from the document but stay out of the clipboard, so a paste never creates a dangling edge). Refused if the whole document would disappear. The cursor stays put. Status: `cut N boxes, removed M edges (clipboard: K)` |
| `p` | paste at the cursor (new ids, groups and layers reused); collisions move right / down / down-right, up to 32 tries before stacking |
| `e` | two-phase link: source (selection or cursor box) → pick a target → `Enter` (or `space`) creates, `Esc` cancels; source and target may be the same box (self-loop). A new edge copies group / line style / corner / colour of the edge you last had selected (again, a block selection does not count) |
| `u` / `Ctrl-z` / `Ctrl-r` | undo (either key) / redo |
| `Ctrl-t` / `Ctrl-n` / `Ctrl-p` / `Ctrl-w` | new tab / next tab / previous tab / close tab |
| `R` | reload the source file from disk (see *External changes*); with unsaved edits the first press only warns, the second drops them |
| `:` | command line (verbs below) |

The prompt line (`box: ` / `text: ` / `link: `) takes the whole line like `:`, starts at the
far left and covers the mode marker and node name. It is opened by `:text` (or `:new` for a box);
in-place editing with `i` starts on the character under the cursor, so renaming means editing
instead of retyping.

All three editable lines — the prompt, the `:` command line and the `/` search — share one line
editor with the usual emacs keys and word motion:

| Keys | Action |
| --- | --- |
| `←` `→` / `Ctrl-B` `Ctrl-F` | one character left / right |
| `Alt-←` `Alt-→` / `Alt-B` `Alt-F` | one word left / right (`M-b`/`M-f`; a word is a run of non-space, so `out/x.gtui` moves in one step) |
| `Home` `End` / `Ctrl-A` `Ctrl-E` | line start / end |
| `Backspace` `Delete` `Ctrl-D` | delete before / at / at the cursor |
| `Ctrl-K` / `Ctrl-U` | kill to end / to start of line |
| `Ctrl-W` / `Alt-Backspace` | kill the word before the cursor |
| `Ctrl-G` | hand the prompt to `$EDITOR` (prompt only) |

Typing inserts at the cursor; `Enter` submits, `Esc` discards.

Editing in place (`i`) keeps the same word keys: `Alt-←` / `Alt-→` move a word at a time,
`Alt-Backspace` kills the word before the caret. `Enter` breaks the line, `Up` / `Down` move by
column within the draft, `Esc` commits and `Ctrl-C` drops it. There is exactly one cursor: the
terminal cursor, moved onto the draft's current cell; the picture never paints a second one.

### Splitting one box into several

Typing `<|new box|>` in the text prompt splits the box: the text before the marker stays where it
was, every following segment becomes a new box. New boxes sit to the right of the previous one,
top aligned, one cell apart, and slide right (then down a row) when the space is taken; they copy
the source box's style, border colour, fill, text colour, text background, alignment and layer.
The cursor stays on the original box, edges and edge-label bindings do not move, and the split is a
single undo step. Empty segments are dropped, so `<|new box|>a` and `a<|new box|>` just do not
produce an extra box; with fewer than two non-empty segments the text is kept **as typed** (the
marker stays on screen as a literal) and the status line says `nothing to split`. Write
`\<|new box|>` for a literal marker (the backslash stays in the text, so it can never be taken for
a split). A box that **already** contains an unescaped marker is never split again: editing it (in
place or through the prompt) writes the text as it is, so a document that quotes the marker stays
editable. Only a single plain box splits: a block selection, an edge label and a `point` node keep
the marker as ordinary text, and `:text` never splits.

While a link is being dragged (right drag from a box, left drag from a border, or `e` mode) a
dashed preview follows the pointer: with a box under it the line runs to that box (which is
highlighted), otherwise it runs to the cursor cell, so you always see where the edge would go. The
preview never touches the document, never writes over a box and never costs an undo step.

`Ctrl+G` hands text to `$VISUAL` / `$EDITOR` (falling back to `vi`). Two places use it, and in
both the editor's result is **applied immediately** — there is no extra `Enter`:

- **Normal mode** (`edit_text_external`): the cursor box (or the whole selection) is written to a
  temp file. Save and quit, and the text is written straight into the box as one undo step — no
  prompt line is involved. `<|new box|>` works here too, so the split rule above applies.
- **In the prompt** (`:text` / `e`): the prompt's content is handed over, and on exit it is
  committed the same way `Enter` would (a `link:` target rejects newlines and keeps the line).
  Not changed (`:q!`, plain exit) counts as cancelled; a non-zero exit code or non-UTF-8 / CR /
  NUL keeps everything as it was and says why.

The `:` line and the `/` query are single-line: `Ctrl+G` only prints a hint there. The editor must
**block** — GUI editors need `--wait` (`code -w`), otherwise identical content is treated as a
cancel. A `$EDITOR` of `true` / `false` / `:` counts as unset (tools use those as placeholders).

Text may be multi-line and use markdown / GTUI inline styles; [format.md](format.md) has the full
list. A point node holds one name, drawn in the free slot next to it. Text may also carry links:
`[label](target)` shows just `label`, underlined, and the target takes no width — `Enter` / `gf`
on it opens the target.
Known targets are `http://`, `https://`, `mailto:`, `file://`, `self`, `~/…`, `./…`, `../…`, `/…`
and any other `scheme://` you invent -- the config file calls the example one `custom` and maps
it in `[links]`, see `config.md` (a scheme without a command only reports `no handler for scheme
…` and runs nothing); anything else (`[x](notes.md)`, `javascript:…`) stays ordinary text. Links do not
nest, and there is no link-specific colour (only the underline) so the search highlight and selection
still read. A local `.gtui` link opens as another tab inside graph-tui (or is jumped to when that
file is already open); `.dot` links open a tab too. Other locals go through the opener; see
[config.md](config.md#opening-links).

A target may end in a **position**, `right:line,column`:

| target | meaning |
|---|---|
| `[code](./src/app.rs:10,4)` | local text: line 10, column 4 (1-based, like nvim's `gf`) — opened in `$VISUAL` / `$EDITOR` directly, not through the opener, so the cursor lands on the position; a non-vim editor gets the line only and the status line says so |
| `[here](self:10,4)` | this document: the cursor jumps to cell `10,4` (0-based, like the status line), no new tab |
| `[other](./other.gtui:10,4)` | a `.gtui`: switch to its tab (open one if needed) and jump to cell `10,4`; `self`/the current path never opens a second tab |
| `[x](https://host/a:10,4)` | URLs never take a position: the `:10,4` is part of the URL |

A `.dot` link ignores the position (imported files have no stable cell coordinates). Every jump
from a link is recorded in the jump list, so `Ctrl-o` goes back to where you were, across tabs.

## Status line and the session tip

The lower status row says what just happened: a `note`, the "file changed on disk" prompt, or how
many labels did not fit. When it has nothing to say it shows one **tip** for the session — a short
line about a key or feature, in the language of the UI (`--lang`). One tip is picked per session;
`?` advances to the next one, and the key reference prints it on its own row above
`any key closes this` (the row is dropped when the key table does not fit). Saves, searches,
prompts, menus and link mode always take precedence, and a one-row status line never shows it.

Markup is only interpreted in **node text**: the `:` line, `/` search and the prompt line are
raw text, so `/examples/` or `*a*b*` there never lose characters (the cursor counts the raw width).

## Command-line completion

While typing a `:`, `Tab` completes and `Shift-Tab` goes back; a candidate popup appears above
the status line with the current one highlighted.

- Before the first space: complete the **verb** (`fi` + Tab → `fill`).
- After a verb: complete its **value** — `box` (6 styles), `style` (3), `dir` (4), `corner`,
  `head`, `textalign`, `layout`, `lang`, `edge-labels`, `node-labels`, `rotate`, `cycle`.
- `layer` / `tolayer` complete layer names; `link` completes box ids and texts.
- `e` / `w` / `save` / `export` complete **real paths**: the argument is the whole rest of the
  line, so a name with spaces survives (`:w /tmp/a b.gtui` + Tab keeps both words). Directories
  come first and end in `/`, so `Tab` steps into a subdirectory; `~/` works. `e` only lists
  `.gtui` / `.dot` / `.canvas`, `w` / `export` list everything. Hidden entries need a typed `.`.
  The filesystem is scanned on `Tab` only, never while rendering.
- `:w` / `:wq` / `:save` with no argument: `Tab` fills the default save path (absolute) so you
  can keep editing it. A scratch buffer gets "no default path" instead of a guess.
- Free text (`text …`) is never completed. Typing narrows the popup; `Tab` re-filters for the
  current prefix.

The right side of the status line shows where a `:w` / `:e` / `:export` is heading while you
type — the resolved absolute path, `(overwrite)` for a `.gtui` source and
`(source .dot stays untouched)` for an imported one. It is truncated from the left, keeping the
file name, and never touches the input or the cursor.

## Selections and group operations

`v` pulls out a rectangle and `Enter` confirms it; after that, moving the cursor
no longer changes it and commands apply to **every** box and edge inside.

- Status line: `selection N boxes M edges · Enter to confirm` / `· confirmed`.
- Selected boxes and edges blink in the same red/white breathing phase as the cursor, with a
  continuous grey border around the rectangle. Nothing is filled.
- If everything in the selection disappears (deleted, undone), the selection is dropped, exactly
  as if you had clicked outside it.
- While unconfirmed, every document-changing command (`d` / `p` / style verbs /
  `Ctrl-hjkl`) is refused with "press Enter to confirm the selection" and no undo step.
- Once confirmed:
  - `d` / `:del` remove all selected boxes and edges as one undo step, and fill the clipboard;
  - `box` / `nodecolor` / `fill` / `textcolor` / `textalign` / `text` apply to every selected box;
  - `style` / `edgecolor` / `dir` / `corner` / `via` apply to every selected edge;
  - `Ctrl-hjkl` moves only the selected boxes (with only edges it says there is nothing to move);
  - every group operation costs **one** undo step.
- Deleting clears the selection; undo/redo clear it too.

## Clipboard

- One slot, alive for this session only: not the system clipboard, not saved into `.gtui`,
  not shared between processes.
- Only a successful cut replaces it; refused cuts, empty cuts and pasting an empty clipboard
  leave it alone.
- `p` pastes offset by `cursor - clipboard origin` (the origin uses boxes and texts, not edges);
  boxes, texts and edges all get new ids. Collisions try "shift one full copy right +1",
  "down +1", "down-right", then keep stepping, up to 32 candidates. The cursor lands on the
  first pasted box and the selection points at it. Groups and layers are reused by id/label
  (created when missing); an edge whose both ends were pasted is re-pointed, one whose other end
  still exists is kept, a dangling one is skipped and counted.
- Undo/redo never touch the clipboard.

## Undo and redo

Snapshot-based: each step stores the document as it was before the change.

- Depth defaults to 200 (`--history N`).
- Setting the same value twice is not a step; a whole drag is one step; each `Ctrl-hjkl` is one;
- Zoom, pan, focus, search, layer and label toggles are **view-only** and never enter the stack;
- A new change after an undo clears the redo stack; `:e` clears both;
- Undo/redo do not require `1:1` (they restore the model, not geometry editing).

## Mouse

| Action | What it does |
| --- | --- |
| left double-click (empty) | same as `i`: open the "new box" prompt and create it there on `Enter` (default style `none`) |
| left click | the cursor lands **immediately** on the clicked cell (no snapping to a node's corner); a box selects the box, an edge selects the edge; several edges on one cell cycle on repeated clicks. With a selection: clicking **inside** keeps it, clicking **outside** drops it |
| left drag on a node's **border** | link: drop on another box to create the edge (`Enter`-free; one undo step; dropping on empty space cancels; a plain click still just places the cursor). Only boxed nodes have a border, `none` / point nodes still use `e` |
| left drag on a node's **interior** | move those boxes (the whole selection if there is one) at **any zoom** (no switch to `1:1`); the cursor and the selection rectangle move by the same canvas delta, the rectangle is hidden until you release, and the whole drag is **one** undo step. At 2x one canvas cell takes two mouse cells, at 0.5x one mouse cell moves two cells |
| left drag on a selected edge's **endpoint** | reconnect that end: drop on another box to move `from` / `to`; colour, group, style and the edge label stay; empty space cancels |
| drag near the viewport edge | auto-pan while dragging (wider drags scroll faster, up to 3 cells per event) |
| left drag on empty space | **block selection**: the pressed cell is the anchor, the grey border follows, and **releasing the button confirms** (the status line reports boxes/edges). A plain click is not a drag, and an empty rectangle is dropped. Dragging again replaces the previous selection |
| `Ctrl` + left drag / middle drag / right drag on empty space or an edge | pan (right drag needs 2 cells of movement; a right click that stays put is a menu) |
| right drag **from a box** | link that box to the box you release on (any box style, including `point` / `none` and its text). Releasing on empty space cancels; releasing on the source itself makes a self-loop; under two cells of movement it is the usual menu click. `mouse_edges = false` in the config turns the gesture off — a right drag then pans everywhere, which is the way out when one-row `none` nodes keep getting linked by accident |
| wheel | zoom anchored on the pointer (1.1 per notch); `Ctrl` + wheel pans |
| right click | action menu at the cell you **pressed** on — it opens when the button is released without dragging, so pressing never pops a menu |

Overlapping edges are drawn one over the other (no `┼` junction): the cell shows the topmost edge's
own stroke and the covered one ends there. The first drawn edge is on top; picking an edge (clicking
a cell it covers again cycles the candidates, or `Ctrl-e`) raises it above the rest.

A right press is ambiguous until the button moves: under two cells it is a click and the menu opens
on release at the pressed cell. Two cells or more and it does whatever the pressed cell allows —
a box starts an edge from it, anything else (empty space, an edge) pans the view — and no menu
appears, even if you drag back. With a menu already open, a right press only cancels it and
leaves the view alone.

The menu is a **preview**: the first item is applied to the element the moment it opens, and
hovering / arrow keys re-preview live. One left click (or `Enter`) actually applies it, costing a
single undo step; cancelling or clicking outside rolls the document back exactly.

- Left click on an item = apply; outside the menu = close and roll back; right click = close and roll back;
- `↑ ↓` (or `j k`) move within the current level;
- `l` / `→` enter the next level (no-op when the item has no submenu); `h` / `←` / `Esc` go back one level, and close at the top;
- `Enter` applies (or enters a submenu); a digit applies item n directly;
- The menu **remembers its stack** per kind (box / edge / colour): opening `s` again lands straight
  back down the path you took, with the cursor on the item you picked last, and `h` goes back to the
  item you came from at each level (it no longer resets to the first). So a repeat colour change is
  `s` then `l`/`Enter` — the current colour is marked `*` (and previewed);
- Previews never enter the undo stack and never move the cursor (applying uses the position from when the menu opened).

The menu contents depend on what is under the cursor:

- box: box style (6), border colour, fill, text colour, text background, alignment, layer, delete;
- edge: line style, direction, ports (`from_side` / `to_side`: auto / left / right / up / down), corner,
  colour, clear waypoints, delete;
- empty: new box…, centre.

Every item runs the matching `:` verb, so a mouse-only workflow covers "pick an element →
change a style → save".

## Verbs

Open with `:`, run with `Enter`. Document-changing verbs cost one undo step.

| Verb | Effect |
| --- | --- |
| `:new <text>` | create a box on the cursor cell (no text → the new box id); it copies the style, colours and alignment of the box you last had selected **or styled** (a `s`-menu / `:box` / colour change counts as selecting it, and survives moving the cursor away), unless a block selection is active |
| `:link <target>` | link from the cursor box to the target (id or unique text); the keyboard entry is `e`, this one is for naming a target exactly |
| `:del` | delete the cursor box (with text and edges); with an edge selected it deletes that edge (= `d`, clipboard keeps the edges) |
| `:box point\|none\|single\|rounded\|double\|heavy` | box style (`none` draws no frame and no node glyph, only text — it is the default). A switch keeps the **text** in place and reshapes the box around it: `none` becomes a real text node (same picture as if it had always been one), `point` puts the glyph on the first character, a frame grows around the text. A **new** box copies the style, colours and alignment of the box you last had selected or just restyled with `s` / `:box` / colour verbs (a block selection does not count) |
| `:nodecolor <#rrggbb\|auto>` | border colour |
| `:fill <#rrggbb\|none>` | box fill |
| `:textbg <#rrggbb\|none>` | text background (only under the glyphs; independent of the box fill and the edge background) |
| `:edgebg <#rrggbb\|none>` | edge background (only on the cells the edge crosses) |
| `:textcolor <#rrggbb\|auto>` | text colour |
| `:textalign <left\|center\|right>` | alignment inside the box |
| `:text <rest of line>` | the cursor box's text (taken verbatim, `**bold**` / `*italic*` included); on an edge it edits that edge's **edge-label box**, an empty string removes the box |
| `:style <solid\|dashed\|dotted>` | line style of the selected edges |
| `:dir <none\|forward\|back\|both>` | direction |
| `:corner <rounded\|sharp>` | corner shape |
| `:head <auto\|ascii\|arrows\|triangles>` | arrowhead glyphs for the selected edges (`auto` = the default `^ v < >` shape; ASCII output draws that shape for every head) |
| `:edgecolor <#rrggbb\|auto>` | edge colour |
| `:group <id>` | move the selected edges to that group id |
| `:via <x,y x,y\|off>` | manual waypoints (canvas coordinates); a point that would make the edge double back on a row or column it just travelled is skipped |
| `:layer <name\|all>` | view and edit only this layer |
| `:tolayer <name>` | move the selected nodes to that layer |
| `:edge-labels [on\|off]` | edge labels on/off (on by default; bare toggles; no default key, bind `toggle_edge_labels` if you want one) |
| `:relabel [all]` | put edge-label boxes back next to their edge (bare = only the selected edge labels) |
| `:rotate [auto\|0\|90\|180\|270]` | rotate: bare = 90° clockwise; `auto` returns control to the layout (next `r`) |
| `:layout <auto\|geo\|relax\|force\|layered\|tree\|chain>` | switch layout (`auto` picks by structure; `r` cycles the six concrete ones) |
| `:side <factor>` / `:cycle <factor\|auto>` | the two tuning knobs for direction choice (the cell cursor no longer takes part in movement) |
| `:lang <zh\|en>` | UI language |
| `:w [path]` / `:save [path]` | save; without a path it writes the current document, a `.dot` source writes `<stem>.gtui` next to it |
| `:e <path>` / `:e` | open another document (a missing `.gtui` opens as a new file, like `nvim newfile`) / show the picker (type to filter, `↑↓` to choose, `Enter`, `Esc` cancels) |
| `:fromside [auto\|left\|right\|up\|down]` | pin the side the selected edge leaves from |
| `:toside [...]` | pin the side it arrives at |
| `:port from=<side> to=<side>` | set both at once (either key may be omitted) |
| `:tabnew [path]` / `:tabs` | open a tab (scratch, or the given file) / list tabs with `>` on the current one |
| `:tab <n>` / `:tabnext` / `:tabprev` | switch tab by number / next / previous |
| `:tabclose [!]` | close the current tab; refuses when it has unsaved changes, `!` discards |
| `:region new [label]` | create a region around the selected boxes (or the box under the cursor) |
| `:region add [id]` / `:region rm [id]` | add / remove the selected boxes from a region |
| `:region del [id]` | delete the region, keeping its boxes |
| `:region collapse [id]` / `:region expand [id]` | hide / show the members (display only) |
| `:region label <text>` / `:region color <c\|auto>` / `:region style <s>` | edit the region of the box under the cursor |
| `:region` | list regions and their member counts |
| `:e! [path]` | force a reload from disk, dropping local edits (`R` does the same after its confirmation) |
| `:export <path>` | export `.svg` / `.png` / `.canvas` / `.dot` (lossy) |
| `:export-canvas <path>` | same, writing JSON Canvas |
| `:undo` / `:redo` / `:history` | undo / redo / report the remaining steps |
| `:q` / `:quit` / `:qa` | quit (no save); refuses while any buffer is dirty |
| `:q!` / `:quit!` / `:qa!` | quit and discard unsaved changes |
| `:wa` | write every dirty buffer and stay |
| `:wq!` | write the current buffer and quit, discarding the others |
| `:wqa` | write every dirty buffer, then quit |
| `:wq [path]` | save as `.gtui` and quit; a failing save (no name / not `.gtui`) keeps you in |

A leading `~` in a path is expanded; parent directories are created before writing.

### External changes

The source file is checked on every idle poll (a single `stat`, ~4 times a second). If its size
or mtime moved:

- **no local edits** - the document is replaced with the version on disk and the status line says
  so. A file that fails to parse (being written right now) is not retried in a loop; it falls back
  to the warning below.
- **local edits** - nothing is replaced. The right side of the status line keeps
  `file changed on disk: R reloads (drops edits), :w overwrites` until you act: `R` (twice, the
  first press only warns) or `:e!` reloads, `:w` overwrites the file, and an edit of your own
  clears nothing but keeps the warning.
- **file deleted** - the warning says the source is gone: `R` will fail, `:w` recreates it.

## Overlays

| Overlay | Open | Keys |
| --- | --- | --- |
| Key reference | `?` | any key closes it |
| File picker | `:e` | type to filter, `↑ ↓` to choose (`j k` are filter text), `Enter` opens, `Esc` cancels |
| Right-click menu | right mouse button | see above |
| Prompt line | `:text` | `Enter` applies, `Esc` cancels, backspace deletes; `Ctrl+G` hands over to the external editor and applies its result directly (multi-line content shows as `first line [+N lines]` while typing) |

## Cursor and status line

- Moving the cursor with the keyboard works like nvim: the view stays put until the cursor reaches
  a two-cell margin, and from then on every further step scrolls the picture by exactly one cell
  **at once** (no easing) while the cursor stays **pinned on its screen line** — the logical cell
  keeps advancing, nothing visibly moves under the cursor. A jump (search, `n` / `N`, mouse click,
  `Ctrl-o` / `Tab`) is still animated; mouse drag, `Ctrl`-drag panning and the drag autopan are
  unchanged.
- Scrolling and panning only **translate** the picture: edges are routed against the whole
  document (every node is an obstacle, and the "this cell already holds a stroke" state is kept for
  cells outside the viewport too), so a stroke keeps its shape when its node leaves the screen and
  the part that is still on screen keeps being drawn.
- Interactive mode uses the **real terminal cursor**: it sits on the cursor cell (even without a box); with `:`, `/` or a prompt open it goes to the end of the input; overlays hide it.
- `--drawn-cursor` / `cursor = drawn` paints the cursor into the buffer instead of using the terminal cursor: the point node under it becomes solid (`●` / `◉`, `#` / `@` in ASCII), a framed node gets a breathing border, the glyph of a text-only node is drawn in reverse video, and the terminal cursor is not positioned on the map at all (it still appears on the bottom input line). Every tab inherits the mode the app was started with. Dumps and exports never draw a cursor either way.
- Where an edge meets a framed node: the start border gets a `┬ ┴ ├ ┤` connector, the arrowhead is embedded in the border cell; for point nodes the arrow sits one cell before the node.
- Arrowheads (`> < ^ v`) are always drawn **above** everything else that is not a node: an arrow keeps its own colour even when another edge passes through that cell, and one cell holds at most one arrow (the first edge wins, unless a raised edge — the selected edge or one lit by `E` — claims it). A raised edge also **wins the glyph** on its own cells: if another edge's arrowhead happens to sit where the selected edge runs, that cell shows the selected edge's stroke instead, so a selected edge never looks bidirectional.
- Edge ports are **fixed anchors**: measured from the node's text, a side that carries one edge (or
  three and more) uses the middle anchor, two edges get the two anchors nearest that middle, and a
  side never uses more than two. Adding an edge, changing the box style or zooming therefore leaves
  the other edges where they are.
- One cell shows one edge's stroke; a raised edge (the selected edge, or every edge lit by `E`) re-claims its cells, so a highlighted edge stays continuous where other edges cross it.
- The selected element blinks **red/white**, without a background: framed nodes blink their border, point nodes blink their name/glyph.
- A block selection also gets a continuous grey border; elements inside it are shown in reverse video.
- Keys that are still waiting (`12`, `100,100`, `g`) show up on the **right end of the bottom
  line**, like nvim's `showcmd`; `Esc` or any unrelated key drops the sequence.
- The bottom is **two lines** on terminals with at least 8 rows (shorter terminals fall back to
  one): the upper line is the status — `[2/5] ~/proj/x.gtui *   NORMAL   100%` on the left, the
  working directory and the cursor cell `x,y` (`~/proj | 1,4`) on the right — and the lower line is
  the command/input line, the last message or error, and the `:` path hint on its right. Errors stay
  until the next action. The mode tag is `NORMAL` / `SELECT` / `LINK` / `COMMAND` / `SEARCH`.
  While typing, the upper line keeps showing the file (and switches to `COMMAND` / `SEARCH`). A
  path that does not fit is truncated from the left so the file name survives; then the working
  directory is dropped, then the mode. The picture and exports never reserve these rows.
