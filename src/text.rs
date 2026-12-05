//! Inline styles inside labels: Markdown where it can say it, HTML where it cannot.
//!
//! - Markdown: `**bold**` / `*italic*` / `~~strikethrough~~` / `[text](target)`;
//! - HTML inline elements: `<b>`, `<i>`, `<u>`, `<s>`, and `<span style="...">` closed with
//!   `</b>` `</i>` `</u>` `</s>` `</span>`. The `style` attribute takes CSS declarations
//!   (`;`-separated): `color` / `background-color` (or `background`), `opacity: 0<v<1` for
//!   dim, `font-weight: bold|normal`, `font-style: italic|normal`,
//!   `text-decoration: underline|line-through|none`;
//! - colour values: `#rrggbb`, `#rgb`, the 16 CSS basic names, `inherit` (back to the
//!   inherited colour) and `transparent` (no background);
//! - markup takes no display width: layout, align, wide glyphs and search are unaffected;
//! - unknown and unclosed tags are plain text; `<` is written `\<` (Markdown escape) or
//!   `&lt;`, and `&gt;` / `&amp;` decode too.
//!
//! Input lines (command line / search / prompt line) bypass this: they are raw text.

use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// A run of text with one style
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    /// Inline foreground / background (None = follow the base style)
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    /// Inline modifiers (bold / italic / strikethrough / underline / dim)
    pub modifiers: Modifier,
    /// Target of `[text](target)`; None for plain text. The target takes no display width
    pub link: Option<String>,
}

impl Span {
    /// Plain-text span with no inline style
    pub fn plain(text: impl Into<String>) -> Span {
        Span {
            text: text.into(),
            fg: None,
            bg: None,
            modifiers: Modifier::empty(),
            link: None,
        }
    }

    fn with(state: State, text: String) -> Span {
        Span {
            text,
            fg: state.fg,
            bg: state.bg,
            modifiers: state.modifiers,
            link: None,
        }
    }
}

/// Transient UI state (search hit / selection / cursor pulse): applied last, so
/// inline colours cannot override it
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextOverlay {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub modifiers: Modifier,
}

impl TextOverlay {
    /// Override the foreground only (cursor pulse colour and the like)
    pub fn fg(c: Color) -> TextOverlay {
        TextOverlay {
            fg: Some(c),
            ..TextOverlay::default()
        }
    }
}

/// Inline style currently in effect (what the tag stack stores)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct State {
    fg: Option<Color>,
    bg: Option<Color>,
    modifiers: Modifier,
}

/// Parse into runs of uniform style
pub fn parse(s: &str) -> Vec<Span> {
    let chars: Vec<char> = s.chars().collect();
    parse_inner(&chars, true, State::default())
}

/// Inline tag
enum Tag {
    /// Open: the name recorded on the stack plus the style it switches on
    Open(String, Patch),
    /// Close: the name
    Close(String),
}

/// The declarations of one open tag: what they override, add and clear
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Patch {
    /// Some(None) = back to the inherited colour
    fg: Option<Option<Color>>,
    bg: Option<Option<Color>>,
    set: Modifier,
    clear: Modifier,
}

impl Patch {
    fn apply(&self, mut st: State) -> State {
        if let Some(fg) = self.fg {
            st.fg = fg;
        }
        if let Some(bg) = self.bg {
            st.bg = bg;
        }
        st.modifiers = (st.modifiers | self.set) & !self.clear;
        st
    }
}

/// CSS colour value: `#rrggbb`, `#rgb`, a CSS basic name, `inherit` (Some(None)) or
/// `transparent` (also Some(None): the inherited background shows again)
fn css_color(v: &str) -> Option<Option<Color>> {
    let v = v.trim();
    if v.eq_ignore_ascii_case("inherit") || v.eq_ignore_ascii_case("transparent") {
        return Some(None);
    }
    if let Some(hex) = v.strip_prefix('#') {
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |k: usize| u8::from_str_radix(&hex[k..k + 2], 16).ok();
        return match hex.len() {
            6 => Some(Some(Color::Rgb(byte(0)?, byte(2)?, byte(4)?))),
            3 => {
                let nib = |k: usize| u8::from_str_radix(&hex[k..k + 1], 16).ok().map(|n| n * 17);
                Some(Some(Color::Rgb(nib(0)?, nib(1)?, nib(2)?)))
            }
            _ => None,
        };
    }
    let rgb = match v.to_ascii_lowercase().as_str() {
        "black" => (0x00, 0x00, 0x00),
        "silver" => (0xc0, 0xc0, 0xc0),
        "gray" | "grey" => (0x80, 0x80, 0x80),
        "white" => (0xff, 0xff, 0xff),
        "maroon" => (0x80, 0x00, 0x00),
        "red" => (0xff, 0x00, 0x00),
        "purple" => (0x80, 0x00, 0x80),
        "fuchsia" | "magenta" => (0xff, 0x00, 0xff),
        "green" => (0x00, 0x80, 0x00),
        "lime" => (0x00, 0xff, 0x00),
        "olive" => (0x80, 0x80, 0x00),
        "yellow" => (0xff, 0xff, 0x00),
        "navy" => (0x00, 0x00, 0x80),
        "blue" => (0x00, 0x00, 0xff),
        "teal" => (0x00, 0x80, 0x80),
        "aqua" | "cyan" => (0x00, 0xff, 0xff),
        _ => return None,
    };
    Some(Some(Color::Rgb(rgb.0, rgb.1, rgb.2)))
}

/// The `style` attribute of an open tag (empty when absent). Attributes are
/// `name="value"` / `name='value'` / bare `name=value`; everything but `style` is ignored,
/// as CSS would ignore what a terminal cannot render
fn style_attr(attrs: &str) -> String {
    let mut out = String::new();
    let mut rest = attrs.trim();
    while !rest.is_empty() {
        let Some((name, tail)) = rest.split_once('=') else {
            break;
        };
        let name = name.trim();
        let tail = tail.trim_start();
        let (value, tail) = if let Some(r) = tail.strip_prefix('"') {
            let Some((v, t)) = r.split_once('"') else {
                break;
            };
            (v, t)
        } else if let Some(r) = tail.strip_prefix('\'') {
            let Some((v, t)) = r.split_once('\'') else {
                break;
            };
            (v, t)
        } else {
            match tail.split_once(char::is_whitespace) {
                Some((v, t)) => (v, t),
                None => (tail, ""),
            }
        };
        if name.eq_ignore_ascii_case("style") {
            out.push_str(value);
            out.push(';');
        }
        rest = tail.trim_start();
    }
    out
}

/// Declarations of a `style` attribute. Unknown properties are dropped (CSS behaviour,
/// and a terminal cannot draw them anyway)
fn style_patch(css: &str) -> Patch {
    let mut p = Patch::default();
    for decl in css.split(';') {
        let Some((prop, value)) = decl.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match prop.trim().to_ascii_lowercase().as_str() {
            "color" => {
                if let Some(c) = css_color(value) {
                    p.fg = Some(c);
                }
            }
            "background-color" | "background" => {
                if let Some(c) = css_color(value) {
                    p.bg = Some(c);
                }
            }
            "opacity" => {
                if let Ok(f) = value.parse::<f64>() {
                    if f < 1.0 {
                        p.set |= Modifier::DIM;
                    } else {
                        p.clear |= Modifier::DIM;
                    }
                }
            }
            "font-weight" => match value.to_ascii_lowercase().as_str() {
                "bold" => p.set |= Modifier::BOLD,
                "normal" => p.clear |= Modifier::BOLD,
                _ => {}
            },
            "font-style" => match value.to_ascii_lowercase().as_str() {
                "italic" => p.set |= Modifier::ITALIC,
                "normal" => p.clear |= Modifier::ITALIC,
                _ => {}
            },
            "text-decoration" | "text-decoration-line" => {
                match value.to_ascii_lowercase().as_str() {
                    "underline" => p.set |= Modifier::UNDERLINED,
                    "line-through" => p.set |= Modifier::CROSSED_OUT,
                    "none" => p.clear |= Modifier::UNDERLINED | Modifier::CROSSED_OUT,
                    _ => {}
                }
            }
            _ => {}
        }
    }
    p
}

/// Recognise a whitelisted tag at `<`: returns (tag, next position). Unknown and
/// unclosed tags are plain text
fn tag_at(chars: &[char], i: usize) -> Option<(Tag, usize)> {
    let limit = (i + 200).min(chars.len());
    let close = (i + 1..limit).find(|&k| chars[k] == '>')?;
    if chars[i + 1..close].contains(&'<') {
        return None;
    }
    let body: String = chars[i + 1..close].iter().collect::<String>();
    let body = body.trim().to_ascii_lowercase();
    if let Some(rest) = body.strip_prefix('/') {
        let name = rest.trim();
        return match name {
            "b" | "i" | "u" | "s" | "span" => Some((Tag::Close(name.to_string()), close + 1)),
            _ => None,
        };
    }
    let (name, attrs) = match body.split_once(char::is_whitespace) {
        Some((n, a)) => (n, a.trim()),
        None => (body.as_str(), ""),
    };
    let patch = match name {
        "b" => Patch {
            set: Modifier::BOLD,
            ..Patch::default()
        },
        "i" => Patch {
            set: Modifier::ITALIC,
            ..Patch::default()
        },
        "u" => Patch {
            set: Modifier::UNDERLINED,
            ..Patch::default()
        },
        "s" => Patch {
            set: Modifier::CROSSED_OUT,
            ..Patch::default()
        },
        "span" => style_patch(&style_attr(attrs)),
        _ => return None,
    };
    Some((Tag::Open(name.to_string(), patch), close + 1))
}

/// HTML entity at `&`: `&lt;`, `&gt;`, `&amp;`
fn entity_at(chars: &[char], i: usize) -> Option<(char, usize)> {
    let rest: String = chars[i..(i + 5).min(chars.len())].iter().collect();
    for (ent, ch) in [("&lt;", '<'), ("&gt;", '>'), ("&amp;", '&')] {
        if rest.starts_with(ent) {
            return Some((ch, i + ent.chars().count()));
        }
    }
    None
}

/// Is there a matching `</name>` further on? Without one the open tag is plain text
fn has_close(chars: &[char], from: usize, name: &str) -> bool {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == '<' {
            if let Some((Tag::Close(n), _)) = tag_at(chars, i) {
                if n == name {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// With `links = false`, `[x](y)` is plain text (this is how nested links behave)
fn parse_inner(chars: &[char], links: bool, state: State) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut cur = Span::with(state, String::new());
    // which tags are open, with the state from before each; stack-matched, no crossing
    let mut stack: Vec<(String, State)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // escape: `\<` is a literal `<`
        if chars[i] == '\\' && chars.get(i + 1) == Some(&'<') {
            cur.text.push('<');
            i += 2;
            continue;
        }
        // HTML entities for literal `<`, `>` and `&`
        if chars[i] == '&' {
            if let Some((ch, next)) = entity_at(chars, i) {
                cur.text.push(ch);
                i = next;
                continue;
            }
        }
        // inline tag
        if chars[i] == '<' {
            if let Some((tag, next)) = tag_at(chars, i) {
                match tag {
                    Tag::Open(name, patch) => {
                        // an unclosed tag is plain text and swallows nothing
                        if !has_close(chars, next, &name) {
                            cur.text.extend(chars[i..next].iter());
                            i = next;
                            continue;
                        }
                        flush(&mut out, &mut cur);
                        stack.push((
                            name,
                            State {
                                fg: cur.fg,
                                bg: cur.bg,
                                modifiers: cur.modifiers,
                            },
                        ));
                        let st = patch.apply(State {
                            fg: cur.fg,
                            bg: cur.bg,
                            modifiers: cur.modifiers,
                        });
                        cur = Span::with(st, String::new());
                        i = next;
                        continue;
                    }
                    Tag::Close(name) => {
                        if stack.last().is_some_and(|(n, _)| *n == name) {
                            flush(&mut out, &mut cur);
                            let st = stack.pop().map(|(_, st)| st).unwrap_or(state);
                            cur = Span::with(st, String::new());
                            i = next;
                            continue;
                        }
                        // does not match the stack top (crossed/redundant): plain text
                    }
                }
            }
        }
        // link: [label](target). If the target is not recognised, all of it is plain text
        if links && chars[i] == '[' {
            if let Some((label, target, next)) = link_at(chars, i) {
                flush(&mut out, &mut cur);
                let st = State {
                    fg: cur.fg,
                    bg: cur.bg,
                    modifiers: cur.modifiers,
                };
                // the label may carry other markup, but links never nest
                let inner: Vec<char> = label.chars().collect();
                for mut sp in parse_inner(&inner, false, st) {
                    sp.link = Some(target.clone());
                    out.push(sp);
                }
                i = next;
                continue;
            }
        }
        // strikethrough: ~~...~~
        if chars[i] == '~' && chars.get(i + 1) == Some(&'~') {
            if let Some(close) = find(chars, i + 2, &['~', '~']) {
                if close > i + 2 {
                    flush(&mut out, &mut cur);
                    let mut st = State {
                        fg: cur.fg,
                        bg: cur.bg,
                        modifiers: cur.modifiers,
                    };
                    st.modifiers |= Modifier::CROSSED_OUT;
                    out.extend(parse_inner(&chars[i + 2..close], links, st));
                    i = close + 2;
                    continue;
                }
            }
        }
        // bold: **...**
        if chars[i] == '*' && chars.get(i + 1) == Some(&'*') {
            if let Some(close) = find(chars, i + 2, &['*', '*']) {
                if close > i + 2 {
                    flush(&mut out, &mut cur);
                    let mut st = State {
                        fg: cur.fg,
                        bg: cur.bg,
                        modifiers: cur.modifiers,
                    };
                    st.modifiers |= Modifier::BOLD;
                    out.extend(parse_inner(&chars[i + 2..close], links, st));
                    i = close + 2;
                    continue;
                }
            }
        }
        // italic: *...* (markdown): the opening `*` must not be followed by whitespace
        // or another `*`, and the closing `*` must not follow a `*` (that is bold's
        // tail) nor swallow whitespace
        if chars[i] == '*'
            && chars
                .get(i + 1)
                .is_some_and(|c| !c.is_whitespace() && *c != '*')
        {
            let mut close = None;
            let mut j = i + 2;
            while j < chars.len() {
                if chars[j] == '*'
                    && chars[j - 1] != '*'
                    && chars.get(j + 1) != Some(&'*')
                    && !chars[j - 1].is_whitespace()
                {
                    close = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(close) = close {
                flush(&mut out, &mut cur);
                let mut st = State {
                    fg: cur.fg,
                    bg: cur.bg,
                    modifiers: cur.modifiers,
                };
                st.modifiers |= Modifier::ITALIC;
                out.extend(parse_inner(&chars[i + 1..close], links, st));
                i = close + 1;
                continue;
            }
        }
        cur.text.push(chars[i]);
        i += 1;
    }
    flush(&mut out, &mut cur);
    out
}

/// Try to parse a link at `[`: returns (label, target, next position)
fn link_at(chars: &[char], i: usize) -> Option<(String, String, usize)> {
    let close = matching(chars, i, '[', ']')?;
    if close == i + 1 || chars.get(close + 1) != Some(&'(') {
        return None;
    }
    let end = matching(chars, close + 1, '(', ')')?;
    let label: String = chars[i + 1..close].iter().collect();
    let target: String = chars[close + 2..end].iter().collect();
    if label.trim().is_empty() || target.trim().is_empty() {
        return None;
    }
    crate::link::classify(&target)?;
    Some((label, target, end + 1))
}

/// Find the matching close bracket from an open one (by depth, so balanced
/// parentheses in the target survive)
fn matching(chars: &[char], open: usize, o: char, c: char) -> Option<usize> {
    let mut depth = 0usize;
    for (k, ch) in chars.iter().enumerate().skip(open) {
        if *ch == o {
            depth += 1;
        } else if *ch == c {
            depth -= 1;
            if depth == 0 {
                return Some(k);
            }
        }
    }
    None
}

/// Find pat (length 1 or 2) starting at from, returning its start index
fn find(chars: &[char], from: usize, pat: &[char]) -> Option<usize> {
    let n = pat.len();
    if chars.len() < n {
        return None;
    }
    (from..=chars.len() - n).find(|&i| &chars[i..i + n] == pat)
}

fn flush(out: &mut Vec<Span>, cur: &mut Span) {
    if !cur.text.is_empty() {
        let state = State {
            fg: cur.fg,
            bg: cur.bg,
            modifiers: cur.modifiers,
        };
        out.push(cur.clone());
        *cur = Span::with(state, String::new());
    }
}

/// Plain text with markup removed (used by search, status line and file writing)
pub fn plain(s: &str) -> String {
    parse(s).into_iter().map(|x| x.text).collect()
}

/// Positions of the query within a line ([start, end) in chars). Matching rules are
/// those of `Document::search`: visible text with inline markup removed, case-insensitive;
/// if case folding changes the char count, give up (it would not line up with cells)
pub fn find_ranges(line: &str, query: &str) -> Vec<(usize, usize)> {
    let visible = plain(line);
    let needle: Vec<char> = query.trim().to_lowercase().chars().collect();
    let hay: Vec<char> = visible.to_lowercase().chars().collect();
    if needle.is_empty() || hay.len() != visible.chars().count() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + needle.len() <= hay.len() {
        if hay[i..i + needle.len()] == needle[..] {
            out.push((i, i + needle.len()));
            i += needle.len();
        } else {
            i += 1;
        }
    }
    out
}

/// Columns taken by the first `n` display chars (wide glyphs count two): hit positions
/// go from char index to cell offset
pub fn width_of_chars(s: &str, n: usize) -> usize {
    s.chars()
        .take(n)
        .map(|c| UnicodeWidthChar::width(c).unwrap_or(1).max(1))
        .sum()
}

/// Display width (wide glyphs count two), measured after markup is removed
pub fn plain_width(s: &str) -> usize {
    UnicodeWidthStr::width(plain(s).as_str())
}

/// Display width of a set of spans
pub fn width_of(spans: &[Span]) -> usize {
    spans
        .iter()
        .map(|x| UnicodeWidthStr::width(x.text.as_str()))
        .sum()
}

/// Resolve a span onto the base style: base -> inline -> link underline -> overlay
/// (overlay wins)
pub fn style_of(base: Style, sp: &Span, overlay: &TextOverlay) -> Style {
    let mut st = base;
    st = st.add_modifier(sp.modifiers);
    if let Some(c) = sp.fg {
        st = st.fg(c);
    }
    if let Some(c) = sp.bg {
        st = st.bg(c);
    }
    if sp.link.is_some() {
        // links only add an underline, never a colour, so they do not fight the search
        // background or the selection pulse
        st = st.add_modifier(Modifier::UNDERLINED);
    }
    st = st.add_modifier(overlay.modifiers);
    if let Some(c) = overlay.fg {
        st = st.fg(c);
    }
    if let Some(c) = overlay.bg {
        st = st.bg(c);
    }
    st
}

/// Write a set of spans at (x, y); at most max_w columns, truncated on whole chars.
/// Returns the number of columns written
pub fn put(
    buf: &mut Buffer,
    x: u16,
    y: u16,
    spans: &[Span],
    base: Style,
    overlay: &TextOverlay,
    max_w: usize,
) -> u16 {
    put_link(buf, x, y, spans, base, overlay, max_w, |_, _, _| {})
}

/// Same as above, but report every cell a link covers (screen cells): the caller maps
/// them to canvas cells for its hit table. The second cell of a wide glyph counts too
/// (clicking it opens the link as well)
#[allow(clippy::too_many_arguments)] // position, content, base style, overlay, width, callback
pub fn put_link<F: FnMut(u16, u16, &str)>(
    buf: &mut Buffer,
    x: u16,
    y: u16,
    spans: &[Span],
    base: Style,
    overlay: &TextOverlay,
    max_w: usize,
    on_cell: F,
) -> u16 {
    let clip = (0, buf.area.width as i32);
    put_link_clip(
        buf, x as i32, y as i32, spans, base, overlay, max_w, clip, on_cell,
    )
}

/// Like `put_link`, but writes only cells inside `clip` (column range [min, max)).
/// When a box or text is cropped by the screen edge, the visible part is still drawn
/// instead of vanishing as a whole.
#[allow(clippy::too_many_arguments)] // position, content and clip range are inherently separate
pub fn put_link_clip<F: FnMut(u16, u16, &str)>(
    buf: &mut Buffer,
    x: i32,
    y: i32,
    spans: &[Span],
    base: Style,
    overlay: &TextOverlay,
    max_w: usize,
    clip: (i32, i32),
    mut on_cell: F,
) -> u16 {
    let mut col = 0usize;
    let rows = buf.area.height as i32;
    if y < 0 || y >= rows {
        return 0;
    }
    for sp in spans {
        let st = style_of(base, sp, overlay);
        let mut pw = 0usize;
        for c in sp.text.chars() {
            let w = UnicodeWidthStr::width(c.to_string().as_str()).max(1);
            if col + pw + w > max_w {
                break;
            }
            let cx = x + (col + pw) as i32;
            let inside = cx >= clip.0 && cx + w as i32 <= clip.1;
            if inside {
                let mut one = [0u8; 4];
                let sym = c.encode_utf8(&mut one);
                if let Some(cell) = buf.cell_mut((cx as u16, y as u16)) {
                    cell.set_symbol(sym);
                    cell.set_style(st);
                }
                // continuation cells of a wide glyph: set_symbol leaves them "empty",
                // so the background is filled here
                for k in 1..w as i32 {
                    if let Some(cell) = buf.cell_mut(((cx + k) as u16, y as u16)) {
                        // continuation cells get a space (as set_string does): an empty
                        // string breaks the "has content" check
                        cell.set_symbol(" ");
                        cell.set_style(st);
                    }
                }
                if let Some(t) = &sp.link {
                    for k in 0..w as i32 {
                        on_cell((cx + k) as u16, y as u16, t);
                    }
                }
            }
            pw += w;
        }
        col += pw;
        if col >= max_w {
            break;
        }
    }
    col as u16
}

/// Like `put_link_clip`, but with a table of cells that already hold text: cells claimed
/// by another box's text are left alone (not even the space of a wide glyph's
/// continuation cell, which would erase the other glyph), and cells written here are
/// recorded so later boxes cannot erase them.
#[allow(clippy::too_many_arguments)]
pub fn put_link_clip_kept<F: FnMut(u16, u16, &str)>(
    buf: &mut Buffer,
    x: i32,
    y: i32,
    spans: &[Span],
    base: Style,
    overlay: &TextOverlay,
    max_w: usize,
    clip: (i32, i32),
    kept: &mut std::collections::HashSet<(i32, i32)>,
    mut on_cell: F,
) -> u16 {
    let mut col = 0usize;
    let rows = buf.area.height as i32;
    if y < 0 || y >= rows {
        return 0;
    }
    for sp in spans {
        let st = style_of(base, sp, overlay);
        let mut pw = 0usize;
        for c in sp.text.chars() {
            let w = UnicodeWidthStr::width(c.to_string().as_str()).max(1);
            if col + pw + w > max_w {
                break;
            }
            let cx = x + (col + pw) as i32;
            let inside = cx >= clip.0 && cx + w as i32 <= clip.1;
            // the cells we need are already taken: give up the whole glyph, never half
            let taken = (0..w as i32).any(|k| kept.contains(&(cx + k, y)));
            if inside && !taken {
                let mut one = [0u8; 4];
                let sym = c.encode_utf8(&mut one);
                if let Some(cell) = buf.cell_mut((cx as u16, y as u16)) {
                    cell.set_symbol(sym);
                    cell.set_style(st);
                }
                for k in 1..w as i32 {
                    if let Some(cell) = buf.cell_mut(((cx + k) as u16, y as u16)) {
                        cell.set_symbol(" ");
                        cell.set_style(st);
                    }
                }
                for k in 0..w as i32 {
                    kept.insert((cx + k, y));
                }
                if let Some(t) = &sp.link {
                    for k in 0..w as i32 {
                        on_cell((cx + k) as u16, y as u16, t);
                    }
                }
            }
            pw += w;
        }
        col += pw;
        if col >= max_w {
            break;
        }
    }
    col as u16
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)] // tests tweak a default; clearer than a long literal
mod tests {
    use super::*;

    fn texts(spans: &[Span]) -> Vec<(String, bool, bool)> {
        spans
            .iter()
            .map(|s| {
                (
                    s.text.clone(),
                    s.modifiers.contains(Modifier::BOLD),
                    s.modifiers.contains(Modifier::ITALIC),
                )
            })
            .collect()
    }

    #[test]
    fn bold_and_italic() {
        assert_eq!(
            texts(&parse("a **b** c *d* e")),
            vec![
                ("a ".to_string(), false, false),
                ("b".to_string(), true, false),
                (" c ".to_string(), false, false),
                ("d".to_string(), false, true),
                (" e".to_string(), false, false),
            ]
        );
        assert_eq!(texts(&parse("**b**")), vec![("b".to_string(), true, false)]);
        assert_eq!(texts(&parse("*d*")), vec![("d".to_string(), false, true)]);
    }

    #[test]
    fn italic_nested_in_bold() {
        assert_eq!(
            texts(&parse("**a *b* c**")),
            vec![
                ("a ".to_string(), true, false),
                ("b".to_string(), true, true),
                (" c".to_string(), true, false),
            ]
        );
    }

    #[test]
    fn unclosed_markup_and_lone_stars_are_plain() {
        for s in ["**未闭合", "*未闭合", "a*b", "2*3", "**", "*", "a * b"] {
            assert_eq!(texts(&parse(s)), vec![(s.to_string(), false, false)], "{s}");
        }
        // italic next to CJK is common, so adjacent CJK still counts
        assert_eq!(texts(&parse("中文*斜体*中文")).len(), 3);
    }

    #[test]
    fn link_parsing() {
        let sp = parse("[site](https://example.com)");
        assert_eq!(sp.len(), 1);
        assert_eq!(sp[0].text, "site");
        assert_eq!(sp[0].link.as_deref(), Some("https://example.com"));
        // bold + link
        let sp = parse("[**文档**](./a.md)");
        assert_eq!(sp.len(), 1);
        assert!(sp[0].modifiers.contains(Modifier::BOLD));
        assert_eq!(sp[0].link.as_deref(), Some("./a.md"));
        // balanced parentheses in the target survive
        let sp = parse("[x](./a(b).md)");
        assert_eq!(sp[0].link.as_deref(), Some("./a(b).md"));
        // targets outside the whitelist and unclosed brackets stay plain text
        for s in [
            "[x](notes.md)",
            "[x](javascript:alert(1))",
            "[x](https://a",
            "[x] (https://a)",
            "[](https://a)",
        ] {
            assert!(
                parse(s).iter().all(|x| x.link.is_none()),
                "{s} 不该变成链接"
            );
        }
        // display and width count the text only
        assert_eq!(plain("[site](https://example.com)!"), "site!");
        assert_eq!(plain_width("[site](https://example.com)"), 4);
        // a link inside a link: the inner one stays plain text
        let sp = parse("[a [b](https://x) c](./y.md)");
        assert_eq!(plain("[a [b](https://x) c](./y.md)"), "a [b](https://x) c");
        assert!(sp.iter().all(|x| x.link.as_deref() == Some("./y.md")));
    }

    #[test]
    fn link_inside_italic() {
        let sp = parse("*[it](/tmp)*");
        assert_eq!(sp.len(), 1);
        assert!(sp[0].modifiers.contains(Modifier::ITALIC));
        assert_eq!(sp[0].link.as_deref(), Some("/tmp"));
        assert_eq!(plain("*[it](/tmp)*"), "it");
    }

    #[test]
    fn links_are_underlined() {
        let sp = parse("[a](https://x)");
        let st = style_of(Style::default(), &sp[0], &TextOverlay::default());
        assert!(
            st.add_modifier == Modifier::UNDERLINED
                || st.add_modifier.contains(Modifier::UNDERLINED)
        );
        let plain_st = style_of(Style::default(), &parse("a")[0], &TextOverlay::default());
        assert!(!plain_st.add_modifier.contains(Modifier::UNDERLINED));
    }

    fn mods(s: &str) -> Vec<Modifier> {
        parse(s).into_iter().map(|x| x.modifiers).collect()
    }

    #[test]
    fn strike_underline_and_dim() {
        assert_eq!(mods("~~x~~"), vec![Modifier::CROSSED_OUT]);
        assert_eq!(mods("<u>x</u>"), vec![Modifier::UNDERLINED]);
        assert_eq!(
            mods("<span style=\"opacity:0.5\">x</span>"),
            vec![Modifier::DIM]
        );
        assert_eq!(
            mods("<u>~~x~~</u>"),
            vec![Modifier::UNDERLINED | Modifier::CROSSED_OUT],
            "标签可以叠加"
        );
        // The HTML elements mirror the Markdown markers
        assert_eq!(mods("<b>x</b>"), vec![Modifier::BOLD]);
        assert_eq!(mods("<i>x</i>"), vec![Modifier::ITALIC]);
        assert_eq!(mods("<s>x</s>"), vec![Modifier::CROSSED_OUT]);
        assert_eq!(plain("a<u>b</u>c"), "abc");
        assert_eq!(plain_width("<u>中文</u>"), 4);
        // A span with no declarations takes no width either
        assert_eq!(plain_width("<span>ab</span>"), 2);
    }

    #[test]
    fn html_span_colours() {
        let sp = parse(
            "<span style=\"color:#ff0000\">红</span><span style=\"background-color:#001122\">底</span>",
        );
        assert_eq!(sp[0].fg, Some(Color::Rgb(255, 0, 0)));
        assert_eq!(sp[0].bg, None);
        assert_eq!(sp[1].fg, None);
        assert_eq!(sp[1].bg, Some(Color::Rgb(0, 17, 34)));
        // several declarations in one attribute, short hex and a CSS name
        let sp = parse("<span style=\"color: #f00; background: blue\">x</span>");
        assert_eq!(sp[0].fg, Some(Color::Rgb(255, 0, 0)));
        assert_eq!(sp[0].bg, Some(Color::Rgb(0, 0, 255)));
        // inherits goes back to the outer colour; closing the inner span does too
        let sp =
            parse("<span style=\"color:#ff0000\">a<span style=\"color:inherit\">b</span>c</span>");
        let by = |t: &str| sp.iter().find(|x| x.text == t).expect("有这一段").clone();
        assert_eq!(by("a").fg, Some(Color::Rgb(255, 0, 0)));
        assert_eq!(by("b").fg, None, "color:inherit 把颜色还回去");
        assert_eq!(by("c").fg, Some(Color::Rgb(255, 0, 0)), "关掉内层回到外层");
        // font-weight / font-style / text-decoration carry the Markdown meanings
        let sp = parse(
            "<span style=\"font-weight:bold; font-style:italic; text-decoration:line-through\">x</span>",
        );
        assert_eq!(
            sp[0].modifiers,
            Modifier::BOLD | Modifier::ITALIC | Modifier::CROSSED_OUT
        );
        let sp = parse("<span style=\"text-decoration:underline\">x</span>");
        assert_eq!(sp[0].modifiers, Modifier::UNDERLINED);
        // Unknown properties are ignored, the rest of the tag still applies
        let sp = parse("<span style=\"font-family: monospace; color: red\">x</span>");
        assert_eq!(sp[0].fg, Some(Color::Rgb(255, 0, 0)));
        // A value that is not a colour leaves the inherited one alone
        let sp = parse("<span style=\"color: notacolour\">x</span>");
        assert_eq!(sp[0].fg, None);
        // Quote style does not matter, attributes other than style are ignored
        let sp = parse("<span class=\"x\" style='color:#00ff00'>x</span>");
        assert_eq!(sp[0].fg, Some(Color::Rgb(0, 255, 0)));
    }

    #[test]
    fn old_gtui_tags_are_plain_text_now() {
        for raw in [
            "<fg=#ff0000>x</fg>",
            "<bg=#001122>x</bg>",
            "<dim>x</dim>",
            "<color=red>x</color>",
        ] {
            assert_eq!(plain(raw), raw, "整段按普通文字:{raw}");
        }
    }

    #[test]
    fn unknown_unclosed_crossed_and_escaped() {
        // unknown tags are text
        assert_eq!(
            plain("<blockquote>x</blockquote>"),
            "<blockquote>x</blockquote>"
        );
        assert_eq!(plain("<|new box|>"), "<|new box|>");
        // unclosed tags swallow nothing
        assert_eq!(plain("<u>x"), "<u>x");
        assert_eq!(
            plain("a<span style=\"color:#ff0000\">b"),
            "a<span style=\"color:#ff0000\">b"
        );
        // crossing does not parse: the second close is text, the first still applies
        let sp = parse("<u>a<i>b</u>");
        assert_eq!(plain("<u>a<i>b</u>"), "a<i>b");
        assert_eq!(sp.len(), 1, "没闭合的 <i> 只是文字,不切段");
        assert_eq!(sp[0].text, "a<i>b");
        assert_eq!(sp[0].modifiers, Modifier::UNDERLINED);
        // escaping: Markdown backslash and HTML entities
        assert_eq!(plain("\\<u>x\\</u>"), "<u>x</u>");
        assert_eq!(parse("\\<u>").len(), 1);
        assert!(parse("\\<u>x</u>")[0].modifiers.is_empty());
        assert_eq!(plain("&lt;u>x"), "<u>x");
        assert_eq!(plain("a &amp; b &gt; c"), "a & b > c");
        assert_eq!(plain("&nbsp;"), "&nbsp;", "unknown entities stay");
        // an unclosed ~~ is plain text
        assert_eq!(plain("~~x"), "~~x");
    }

    #[test]
    fn tags_and_links_mixed() {
        // link nested in a span: the link text carries the inline colour
        let sp = parse("<span style=\"color:#ff0000\">[a](https://x)</span>");
        assert_eq!(sp[0].link.as_deref(), Some("https://x"));
        assert_eq!(sp[0].fg, Some(Color::Rgb(255, 0, 0)));
        // tag nested in a link
        let sp = parse("[<u>a</u>](https://x)");
        assert_eq!(plain("[<u>a</u>](https://x)"), "a");
        assert_eq!(sp[0].modifiers, Modifier::UNDERLINED);
        assert_eq!(sp[0].link.as_deref(), Some("https://x"));
    }

    #[test]
    fn overlay_beats_inline_color() {
        let sp = parse("<span style=\"color:#ff0000\">红</span>")[0].clone();
        let base = Style::default().fg(Color::Rgb(1, 2, 3));
        let plain_st = style_of(base, &sp, &TextOverlay::default());
        assert_eq!(plain_st.fg, Some(Color::Rgb(255, 0, 0)), "内联颜色盖基准");
        let hit = TextOverlay {
            fg: Some(Color::Rgb(255, 255, 0)),
            bg: None,
            modifiers: Modifier::BOLD,
        };
        let st = style_of(base, &sp, &hit);
        assert_eq!(st.fg, Some(Color::Rgb(255, 255, 0)), "搜索命中压过内联颜色");
        assert!(st.add_modifier.contains(Modifier::BOLD));
        // link underline and <u> coexist: adding the same modifier twice is a no-op
        let sp = parse("<u>[a](https://x)</u>")[0].clone();
        let st = style_of(Style::default(), &sp, &TextOverlay::default());
        assert!(st.add_modifier.contains(Modifier::UNDERLINED));
    }

    #[test]
    fn links_with_position_suffix_parse() {
        for raw in [
            "[a](self:10,10)",
            "[a](./x.md:3,4)",
            "[a](./x.gtui:1,2)",
            "[a](custom://y:1,2)",
        ] {
            let sp = parse(raw);
            assert_eq!(plain(raw), "a");
            assert_eq!(sp[0].link.as_deref(), sp[0].link.as_deref());
            assert!(sp[0].link.is_some(), "{raw} 该是链接:{:?}", sp[0].link);
        }
    }

    #[test]
    fn markup_has_no_display_width() {
        assert_eq!(plain("**粗***斜*体"), "粗斜体");
        assert_eq!(plain_width("**粗***斜*体"), 6, "三个全角字");
        assert_eq!(plain_width("**abc**"), 3);
        assert_eq!(width_of(&parse("**ab**c")), 3);
    }
}
