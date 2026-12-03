//! Key bindings and preference config (`~/.config/graph-tui/config.ini`).
//!
//! Two sections: `[prefs]` holds program-level preferences, `[keys]` holds key
//! overrides (only normal-mode keys are overridden).
//! Hand-written INI subset with no third-party dependency; every parse error carries
//! `path:line` and the caller exits directly.
//!
//! The sole source of defaults is `Action::ALL` and `KeyMap::defaults` here;
//! `--print-config` generates the full snapshot from the same table, and the docs only
//! excerpt it, so documented defaults cannot go stale.

use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyModifiers};

use crate::lang::Lang;

/// Actions bindable in normal mode (keys in the prompt line, command line and menus
/// stay hard-coded).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    Escape,
    Help,
    Center,
    Fit,
    FitAll,
    Link,
    BlockSelect,
    CycleLayer,
    EgoToggle,
    ToggleEdgeLabels,
    CycleEdge,
    LeapDown,
    LeapUp,
    JumpBack,
    JumpForward,
    MoveLeft,
    MoveRight,
    MoveUp,
    MoveDown,
    NudgeLeft,
    NudgeRight,
    NudgeUp,
    NudgeDown,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToggleNodeLabels,
    /// Cast a ray forward; move the cursor to the first box/edge hit.
    JumpNext,
    /// Same as above, in the opposite direction.
    JumpPrev,
    Search,
    NextHit,
    PrevHit,
    CycleLayout,
    Undo,
    Redo,
    Cut,
    EditOrNew,
    Paste,
    ConfirmSelection,
    /// Open the link under the cursor; without a link, confirm a pending selection first.
    OpenLink,
    /// Edit the cursor box's text in an external editor (bypassing the bottom prompt line).
    EditTextExternal,
    /// Yank a picture region to the clipboard.
    Yank,
    /// Split the box between the cursor line and the next line.
    SplitBox,
    /// Merge the selected boxes into one.
    MergeBoxes,
    ColorMenu,
    StyleMenu,
    Command,
    QuitHint,
    Reload,
    TabNew,
    TabNext,
    TabPrev,
    TabClose,
}

impl Action {
    /// (action, config name, Chinese description, English description) -- the order is
    /// `--print-config`'s order.
    pub const ALL: &'static [(Action, &'static str, &'static str, &'static str)] = &[
        (
            Action::Escape,
            "escape",
            "退隔离 / 取消选区",
            "leave isolate / clear the selection",
        ),
        (Action::Help, "help", "键位速查", "key reference"),
        (
            Action::Center,
            "center",
            "把光标框挪到画面正中",
            "centre the cursor box",
        ),
        (
            Action::Fit,
            "fit",
            "铺满聚焦的分组",
            "fit the focused group",
        ),
        (
            Action::FitAll,
            "fit_all",
            "铺满整幅图",
            "fit the whole document",
        ),
        (
            Action::Link,
            "link",
            "两段式连边",
            "link boxes (source, then target)",
        ),
        (
            Action::BlockSelect,
            "block_select",
            "区块选择",
            "block select",
        ),
        (
            Action::CycleLayer,
            "cycle_layer",
            "切换图层",
            "cycle the layer",
        ),
        (
            Action::EgoToggle,
            "ego_toggle",
            "邻居隔离开关",
            "isolate the neighbours",
        ),
        (
            Action::ToggleEdgeLabels,
            "toggle_edge_labels",
            "边标签总开关",
            "edge labels on/off",
        ),
        (
            Action::CycleEdge,
            "cycle_edge",
            "在相邻边之间轮选",
            "cycle incident edges",
        ),
        (
            Action::LeapDown,
            "leap_down",
            "半屏往下跳一个节点",
            "jump half a screen down",
        ),
        (
            Action::LeapUp,
            "leap_up",
            "半屏往上跳一个节点",
            "jump half a screen up",
        ),
        (
            Action::JumpBack,
            "jump_back",
            "回到上一个跳过的节点",
            "jump back",
        ),
        (
            Action::JumpForward,
            "jump_forward",
            "跳到下一个节点",
            "jump forward",
        ),
        (
            Action::MoveLeft,
            "move_left",
            "光标左移一格(可带计数)",
            "cursor left",
        ),
        (
            Action::MoveRight,
            "move_right",
            "光标右移一格",
            "cursor right",
        ),
        (Action::MoveUp, "move_up", "光标上移一格", "cursor up"),
        (Action::MoveDown, "move_down", "光标下移一格", "cursor down"),
        (
            Action::NudgeLeft,
            "nudge_left",
            "把选中的框左移一格",
            "move boxes left",
        ),
        (
            Action::NudgeRight,
            "nudge_right",
            "把选中的框右移一格",
            "move boxes right",
        ),
        (
            Action::NudgeUp,
            "nudge_up",
            "把选中的框上移一格",
            "move boxes up",
        ),
        (
            Action::NudgeDown,
            "nudge_down",
            "把选中的框下移一格",
            "move boxes down",
        ),
        (Action::ZoomIn, "zoom_in", "放大", "zoom in"),
        (Action::ZoomOut, "zoom_out", "缩小", "zoom out"),
        (Action::ZoomReset, "zoom_reset", "回到 1:1", "back to 1:1"),
        (
            Action::JumpNext,
            "jump_next",
            "朝前跳到第一个框或边",
            "jump to the first box or edge ahead",
        ),
        (
            Action::JumpPrev,
            "jump_prev",
            "朝后跳到第一个框或边",
            "jump to the first box or edge behind",
        ),
        (
            Action::ToggleNodeLabels,
            "toggle_node_labels",
            "点节点名总开关(点节点的 label)",
            "node names (point-node labels) on/off",
        ),
        (
            Action::Search,
            "search",
            "搜索 / 聚焦分组",
            "search / focus a group",
        ),
        (Action::NextHit, "next_hit", "下一个命中", "next hit"),
        (Action::PrevHit, "prev_hit", "上一个命中", "previous hit"),
        (
            Action::CycleLayout,
            "cycle_layout",
            "换下一套布局",
            "cycle the layout",
        ),
        (Action::Undo, "undo", "撤销", "undo"),
        (Action::Redo, "redo", "重做", "redo"),
        (Action::Cut, "cut", "带边剪切", "cut with edges"),
        (
            Action::EditOrNew,
            "edit_or_new",
            "改文字 / 新建框 / 建注释",
            "edit text / new box / note",
        ),
        (Action::Paste, "paste", "粘贴", "paste"),
        (
            Action::ConfirmSelection,
            "confirm_selection",
            "确认选区",
            "confirm the selection",
        ),
        (
            Action::OpenLink,
            "open_link",
            "打开光标下的链接",
            "open the link under the cursor",
        ),
        (
            Action::Yank,
            "yank",
            "复制选中的框和边",
            "yank the selected boxes",
        ),
        (
            Action::SplitBox,
            "split_box",
            "在光标行处拆框",
            "split the box at the cursor line",
        ),
        (
            Action::MergeBoxes,
            "merge_boxes",
            "合并选中的框",
            "merge the selected boxes",
        ),
        (
            Action::EditTextExternal,
            "edit_text_external",
            "用 $EDITOR 改光标框的文字",
            "edit the cursor box text in $EDITOR",
        ),
        (Action::ColorMenu, "color_menu", "颜色菜单", "colour menu"),
        (Action::StyleMenu, "style_menu", "样式菜单", "style menu"),
        (Action::Command, "command", "命令行", "command line"),
        (Action::TabNew, "tab_new", "新开一个标签页", "new tab"),
        (Action::TabNext, "tab_next", "下一个标签页", "next tab"),
        (Action::TabPrev, "tab_prev", "上一个标签页", "previous tab"),
        (
            Action::TabClose,
            "tab_close",
            "关闭标签页(有改动要再确认)",
            "close tab (asks when dirty)",
        ),
        (
            Action::Reload,
            "reload",
            "从磁盘重新载入(再按一次丢弃改动)",
            "reload from disk (twice drops edits)",
        ),
        (
            Action::QuitHint,
            "quit_hint",
            "提示怎么退出(退出只认 :q)",
            "hint how to quit (only :q quits)",
        ),
    ];

    pub fn from_name(name: &str) -> Option<Action> {
        Self::ALL
            .iter()
            .find(|(_, n, _, _)| *n == name)
            .map(|(a, _, _, _)| *a)
    }

    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(a, _, _, _)| *a == self)
            .map(|(_, n, _, _)| *n)
            .unwrap_or("")
    }

    pub fn names() -> Vec<&'static str> {
        Self::ALL.iter().map(|(_, n, _, _)| *n).collect()
    }
}

/// One key: code + modifiers. Character keys ignore Shift (the produced character is
/// already uppercase/symbolic).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    pub code: KeyCode,
    pub ctrl: bool,
    pub alt: bool,
}

impl Key {
    pub fn from_event(code: KeyCode, mods: KeyModifiers) -> Key {
        let ctrl = mods.contains(KeyModifiers::CONTROL);
        let alt = mods.contains(KeyModifiers::ALT);
        Key { code, ctrl, alt }
    }

    /// `ctrl+g` / `E` / `left` / `space` / `f5`
    pub fn parse(spec: &str) -> Result<Key, String> {
        let raw = spec.trim();
        if raw.is_empty() {
            return Err("empty key name".to_string());
        }
        let mut ctrl = false;
        let mut alt = false;
        let mut rest = raw;
        loop {
            let low = rest.to_ascii_lowercase();
            if let Some(tail) = low.strip_prefix("ctrl+") {
                ctrl = true;
                rest = &rest[rest.len() - tail.len()..];
            } else if let Some(tail) = low.strip_prefix("alt+") {
                alt = true;
                rest = &rest[rest.len() - tail.len()..];
            } else if low.starts_with("shift+") {
                return Err(format!(
                    "{raw}: shift+ is not supported for single keys (write the shifted character, e.g. `E`)"
                ));
            } else {
                break;
            }
        }
        if rest.is_empty() {
            return Err(format!("{raw}: missing key after the modifier"));
        }
        let code = parse_code(rest).ok_or_else(|| format!("{raw}: unknown key {rest:?}"))?;
        if ctrl && alt {
            // Holding both is not rejected but is usually a typo; a hint is not an error
        }
        Ok(Key { code, ctrl, alt })
    }

    /// How it is written in the config (single-character keys omit shift).
    pub fn display(&self) -> String {
        let mut out = String::new();
        if self.ctrl {
            out.push_str("ctrl+");
        }
        if self.alt {
            out.push_str("alt+");
        }
        out.push_str(&code_name(&self.code));
        out
    }
}

fn parse_code(s: &str) -> Option<KeyCode> {
    let low = s.to_ascii_lowercase();
    let named = match low.as_str() {
        "left" => Some(KeyCode::Left),
        "right" => Some(KeyCode::Right),
        "up" => Some(KeyCode::Up),
        "down" => Some(KeyCode::Down),
        "home" => Some(KeyCode::Home),
        "end" => Some(KeyCode::End),
        "pageup" => Some(KeyCode::PageUp),
        "pagedown" => Some(KeyCode::PageDown),
        "insert" => Some(KeyCode::Insert),
        "delete" => Some(KeyCode::Delete),
        "enter" => Some(KeyCode::Enter),
        "esc" | "escape" => Some(KeyCode::Esc),
        "tab" => Some(KeyCode::Tab),
        "space" => Some(KeyCode::Char(' ')),
        "backspace" => Some(KeyCode::Backspace),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    if let Some(n) = low.strip_prefix('f').and_then(|d| d.parse::<u8>().ok()) {
        return (1..=12).contains(&n).then_some(KeyCode::F(n));
    }
    let mut chars = s.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return None;
    };
    if c.is_control() {
        return None;
    }
    Some(KeyCode::Char(c))
}

fn code_name(code: &KeyCode) -> String {
    match code {
        KeyCode::Left => "left".into(),
        KeyCode::Right => "right".into(),
        KeyCode::Up => "up".into(),
        KeyCode::Down => "down".into(),
        KeyCode::Home => "home".into(),
        KeyCode::End => "end".into(),
        KeyCode::PageUp => "pageup".into(),
        KeyCode::PageDown => "pagedown".into(),
        KeyCode::Insert => "insert".into(),
        KeyCode::Delete => "delete".into(),
        KeyCode::Enter => "enter".into(),
        KeyCode::Esc => "esc".into(),
        KeyCode::Tab => "tab".into(),
        KeyCode::Backspace => "backspace".into(),
        KeyCode::F(n) => format!("f{n}"),
        KeyCode::Char(' ') => "space".into(),
        KeyCode::Char(c) => c.to_string(),
        other => format!("{other:?}"),
    }
}

/// Key map: an action may have several keys, but a key maps to only one action.
#[derive(Clone, Debug, Default)]
pub struct KeyMap {
    map: HashMap<Key, Action>,
}

impl KeyMap {
    /// Default bindings: identical to 0.1.0 behaviour item by item (the existing key tests
    /// are the gold standard).
    pub fn defaults() -> KeyMap {
        let mut km = KeyMap::default();
        for (spec, action) in DEFAULT_BINDINGS {
            let key = Key::parse(spec).expect("default key spec");
            km.map.insert(key, *action);
        }
        km
    }

    pub fn get(&self, code: KeyCode, mods: KeyModifiers) -> Option<Action> {
        let key = Key::from_event(code, mods);
        // Apart from mouse/combination keys, unbound keys such as backspace simply have no action
        self.map.get(&key).copied()
    }

    /// `None` = unbind.
    pub fn bind(&mut self, key: Key, action: Option<Action>) {
        match action {
            Some(a) => {
                self.map.insert(key, a);
            }
            None => {
                self.map.remove(&key);
            }
        }
    }

    /// Current bindings sorted by (key, action), for `--print-config`.
    pub fn current(&self) -> Vec<(Key, Action)> {
        let mut out: Vec<(Key, Action)> = self.map.iter().map(|(k, a)| (k.clone(), *a)).collect();
        out.sort_by_key(|(k, _)| k.display());
        out
    }
}

/// Default binding table (`key = action`), also the source of `[keys]` in `--print-config`.
pub const DEFAULT_BINDINGS: &[(&str, Action)] = &[
    ("esc", Action::Escape),
    ("?", Action::Help),
    // Space confirms like Enter (open link / confirm selection): after clicking a target,
    // space is handier than Enter
    ("space", Action::OpenLink),
    // Centre is on z (same meaning as vim's zz)
    ("z", Action::Center),
    ("f", Action::Fit),
    ("F", Action::FitAll),
    ("e", Action::Link),
    ("v", Action::BlockSelect),
    ("L", Action::CycleLayer),
    ("E", Action::EgoToggle),
    ("ctrl+e", Action::CycleEdge),
    ("ctrl+d", Action::LeapDown),
    ("ctrl+u", Action::LeapUp),
    ("ctrl+o", Action::JumpBack),
    ("tab", Action::JumpForward),
    ("h", Action::MoveLeft),
    ("left", Action::MoveLeft),
    ("l", Action::MoveRight),
    ("right", Action::MoveRight),
    ("k", Action::MoveUp),
    ("up", Action::MoveUp),
    ("j", Action::MoveDown),
    ("down", Action::MoveDown),
    ("ctrl+h", Action::NudgeLeft),
    ("ctrl+l", Action::NudgeRight),
    ("ctrl+k", Action::NudgeUp),
    ("ctrl+j", Action::NudgeDown),
    ("+", Action::ZoomIn),
    ("-", Action::ZoomOut),
    ("0", Action::ZoomReset),
    ("w", Action::JumpNext),
    ("b", Action::JumpPrev),
    ("B", Action::ToggleNodeLabels),
    ("/", Action::Search),
    ("n", Action::NextHit),
    ("N", Action::PrevHit),
    ("r", Action::CycleLayout),
    ("u", Action::Undo),
    ("ctrl+z", Action::Undo),
    ("ctrl+r", Action::Redo),
    ("d", Action::Cut),
    ("i", Action::EditOrNew),
    ("y", Action::Yank),
    ("p", Action::Paste),
    ("S", Action::SplitBox),
    ("M", Action::MergeBoxes),
    ("enter", Action::OpenLink),
    ("ctrl+g", Action::EditTextExternal),
    ("c", Action::ColorMenu),
    ("s", Action::StyleMenu),
    (":", Action::Command),
    ("q", Action::QuitHint),
    ("R", Action::Reload),
    ("ctrl+t", Action::TabNew),
    ("ctrl+n", Action::TabNext),
    ("ctrl+p", Action::TabPrev),
    ("ctrl+w", Action::TabClose),
];

/// Program-level preferences (the document's `view` is not here, avoiding a second
/// source of truth).
#[derive(Clone, Debug, Default)]
pub struct Prefs {
    pub history: Option<usize>,
    pub lang: Option<Lang>,
    /// true = draw the cursor into the picture
    pub drawn: Option<bool>,
    pub mouse: Option<bool>,
    /// Whether right-drag between boxes creates a new edge (false = right-drag only pans).
    pub mouse_edges: Option<bool>,
    /// Layered layout: minimum column gap between adjacent boxes in a layer (cells).
    pub lane_gap: Option<f64>,
    /// Layered layout: minimum row gap between layers (cells).
    pub layer_gap: Option<f64>,
    /// Margin left around the canvas after layout (cells).
    pub margin: Option<f64>,
    /// Glyphs: unicode (default) or ascii
    pub render: Option<crate::glyphs::Glyphs>,
    /// Default edge ink: used by edges without a colour (auto = follow the group colour).
    pub edge_color: Option<Option<(u8, u8, u8)>>,
    /// Default text ink: used by text without a colour (auto = follow the
    /// box/edge/default bright colour).
    pub text_color: Option<Option<(u8, u8, u8)>>,
    /// Colours listed by the style menus (empty = only `custom…` and the tail item).
    pub menu_colors: Option<Vec<(u8, u8, u8)>>,
    /// Command used to open links (auto = try opener / $OPENER / system default in turn).
    pub opener: Option<String>,
}

/// Parsed config: preference overrides + key overrides (in file order).
#[derive(Clone, Debug, Default)]
pub struct Config {
    pub prefs: Prefs,
    pub keys: Vec<(Key, Option<Action>)>,
    /// `[links]`: custom scheme -> command. Stored in write order, looked up
    /// case-insensitively (stored lowercased).
    pub links: Vec<(String, String)>,
}

/// `#rrggbb` -> triple (all config-file colours go through here).
pub fn parse_hex_color(s: &str) -> Option<(u8, u8, u8)> {
    let hex = s.trim().trim_start_matches('#').as_bytes();
    if hex.len() != 6 || !hex.iter().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| -> Option<u8> {
        let text = std::str::from_utf8(&hex[i..i + 2]).ok()?;
        u8::from_str_radix(text, 16).ok()
    };
    Some((byte(0)?, byte(2)?, byte(4)?))
}

/// Colours the style menus list when `[prefs] menu_colors` is absent: white, two greys, then
/// the primaries and the accent. Order is fixed; the menu always appends `custom…` and the
/// tail item (`auto` / `none`).
/// `[prefs] menu_colors`: comma-separated `#rrggbb` entries. Empty means no colours at all;
/// more than 14 or a duplicate is an error, not something to silently clean up.
pub fn parse_menu_colors(v: &str) -> Result<Vec<(u8, u8, u8)>, String> {
    let mut out: Vec<(u8, u8, u8)> = Vec::new();
    if v.trim().is_empty() {
        return Ok(out);
    }
    for raw in v.split(',') {
        let item = raw.trim();
        let Some(c) = item.strip_prefix('#').and_then(parse_hex_color) else {
            return Err(format!(
                "menu_colors: #rrggbb entries separated by commas, not {item:?}"
            ));
        };
        if out.contains(&c) {
            return Err(format!("menu_colors: {item} is listed twice"));
        }
        out.push(c);
        if out.len() > 14 {
            return Err("menu_colors: at most 14 colours".to_string());
        }
    }
    Ok(out)
}

pub const DEFAULT_MENU_COLORS: [(u8, u8, u8); 7] = [
    (0xff, 0xff, 0xff),
    (0x7f, 0x7f, 0x7f),
    (0x41, 0x41, 0x41),
    (0xcd, 0x00, 0x00),
    (0x00, 0xcd, 0x00),
    (0x4c, 0x8e, 0xf8),
    (0xf0, 0xe4, 0x42),
];

pub const PREFS_KEYS: &[&str] = &[
    "history",
    "lang",
    "cursor",
    "mouse",
    "mouse_edges",
    "lane_gap",
    "layer_gap",
    "margin",
    "render",
    "edge_color",
    "text_color",
    "menu_colors",
    "opener",
];

/// Strip end-of-line comments. A `#` followed by exactly six hex digits (`#rrggbb`) is
/// treated as a colour value, not a comment.
fn strip_comment(line: &str) -> &str {
    for (i, ch) in line.char_indices() {
        if ch != '#' {
            continue;
        }
        if i == 0 {
            return ""; // whole-line comment
        }
        let rest = &line[i + 1..];
        let hex = rest.len() >= 6
            && rest.is_char_boundary(6)
            && rest[..6].bytes().all(|c| c.is_ascii_hexdigit());
        let ends = rest.len() == 6
            || rest
                .as_bytes()
                .get(6)
                .is_some_and(|c| c.is_ascii_whitespace() || *c == b',');
        if hex && ends {
            continue; // a colour; keep scanning for a comment
        }
        return &line[..i];
    }
    line
}

impl Config {
    /// Parse the INI subset. Errors carry `path:line:`.
    pub fn parse(text: &str, path: &str) -> Result<Config, String> {
        let mut cfg = Config::default();
        let mut section: Option<&str> = None;
        let mut seen: HashMap<Key, usize> = HashMap::new();
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let body = strip_comment(raw).trim();
            if body.is_empty() {
                continue;
            }
            let err = |m: String| format!("{path}:{line}: {m}");
            if let Some(name) = body.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                let name = name.trim();
                match name {
                    "prefs" | "keys" | "links" => section = Some(name),
                    other => {
                        return Err(err(format!(
                            "unknown section [{other}] (only [prefs], [keys] and [links])"
                        )))
                    }
                }
                continue;
            }
            // Split on the last `=`: the key itself may be `=` (zoom in) and action names
            // have no `=`
            let Some((k, v)) = body.rsplit_once('=') else {
                return Err(err("expected `key = value`".to_string()));
            };
            let (k, v) = (k.trim(), v.trim());
            match section {
                None => return Err(err("a line outside [prefs] / [keys] / [links]".to_string())),
                Some("prefs") => {
                    cfg.set_pref(k, v).map_err(err)?;
                }
                Some("links") => {
                    let scheme =
                        valid_scheme(k).ok_or_else(|| err(format!("invalid scheme name {k:?}")))?;
                    if cfg.links.iter().any(|(s, _)| s == &scheme) {
                        return Err(err(format!("duplicate scheme {scheme:?}")));
                    }
                    if v.trim().is_empty() {
                        return Err(err(format!("scheme {scheme:?} needs a command")));
                    }
                    cfg.links.push((scheme, v.to_string()));
                }
                Some(_) => {
                    let key = Key::parse(k).map_err(err)?;
                    if let Some(prev) = seen.insert(key.clone(), line) {
                        return Err(err(format!(
                            "duplicate key {k:?} (already bound on line {prev})"
                        )));
                    }
                    let action = if v.eq_ignore_ascii_case("none") {
                        None
                    } else {
                        Some(Action::from_name(v).ok_or_else(|| {
                            err(format!(
                                "unknown action {v:?}; known: {}",
                                Action::names().join(", ")
                            ))
                        })?)
                    };
                    cfg.keys.push((key, action));
                }
            }
        }
        Ok(cfg)
    }

    fn set_pref(&mut self, k: &str, v: &str) -> Result<(), String> {
        match k {
            "history" => {
                let n: usize = v
                    .parse()
                    .map_err(|_| format!("history: a positive integer, not {v:?}"))?;
                self.prefs.history = Some(n.clamp(1, 100_000));
            }
            "lang" => {
                self.prefs.lang =
                    Some(Lang::parse(v).ok_or_else(|| format!("lang: zh | en, not {v:?}"))?);
            }
            "cursor" => {
                self.prefs.drawn = Some(match v.to_ascii_lowercase().as_str() {
                    "drawn" => true,
                    "real" => false,
                    _ => return Err(format!("cursor: real | drawn, not {v:?}")),
                });
            }
            "mouse" => {
                self.prefs.mouse = Some(match v.to_ascii_lowercase().as_str() {
                    "true" | "on" | "1" => true,
                    "false" | "off" | "0" => false,
                    _ => return Err(format!("mouse: true | false, not {v:?}")),
                });
            }
            "mouse_edges" => {
                self.prefs.mouse_edges = Some(match v.to_ascii_lowercase().as_str() {
                    "true" | "on" | "1" => true,
                    "false" | "off" | "0" => false,
                    _ => return Err(format!("mouse_edges: true | false, not {v:?}")),
                });
            }
            "edge_color" | "text_color" => {
                // auto = keep as is (colour from group/box/edge), otherwise write #rrggbb
                let ink = if v.eq_ignore_ascii_case("auto") {
                    None
                } else {
                    Some(
                        crate::keys::parse_hex_color(v)
                            .ok_or_else(|| format!("{k}: auto | #rrggbb, not {v:?}"))?,
                    )
                };
                if k == "edge_color" {
                    self.prefs.edge_color = Some(ink);
                } else {
                    self.prefs.text_color = Some(ink);
                }
            }
            "menu_colors" => {
                self.prefs.menu_colors = Some(parse_menu_colors(v)?);
            }
            "opener" => {
                // auto = pick at runtime; anything else is used verbatim as command name/path
                self.prefs.opener = Some(if v.eq_ignore_ascii_case("auto") {
                    String::new()
                } else {
                    v.to_string()
                });
            }
            "render" => {
                self.prefs.render = Some(
                    crate::glyphs::Glyphs::parse(v)
                        .ok_or_else(|| format!("render: unicode | ascii, not {v:?}"))?,
                );
            }
            "lane_gap" | "layer_gap" | "margin" => {
                let n: f64 = v
                    .parse()
                    .map_err(|_| format!("{k}: a number of cells, not {v:?}"))?;
                if !n.is_finite() {
                    return Err(format!("{k}: a finite number, not {v:?}"));
                }
                let n = if k == "margin" {
                    n.clamp(0.0, 256.0)
                } else {
                    n.clamp(1.0, 64.0)
                };
                match k {
                    "lane_gap" => self.prefs.lane_gap = Some(n),
                    "layer_gap" => self.prefs.layer_gap = Some(n),
                    _ => self.prefs.margin = Some(n),
                }
            }
            other => {
                return Err(format!(
                    "unknown pref {other:?} (known: {})",
                    PREFS_KEYS.join(", ")
                ))
            }
        }
        Ok(())
    }
}

/// Default config path: `$XDG_CONFIG_HOME/graph-tui/config.ini`; on Windows fall back
/// to `%APPDATA%`, then `~/.config`.
pub fn default_config_path() -> String {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(std::path::PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    base.join("graph-tui")
        .join("config.ini")
        .to_string_lossy()
        .to_string()
}

/// Find and parse the config as `explicit > $GRAPH_TUI_CONFIG > XDG default`.
/// A missing explicitly given file is an error; a missing default path means no config.
pub fn load_config(explicit: Option<&str>) -> Result<Option<Config>, String> {
    let (path, required) = match explicit {
        Some(p) => (crate::paths::expand(p), true),
        None => match std::env::var("GRAPH_TUI_CONFIG") {
            Ok(v) if !v.trim().is_empty() => (crate::paths::expand(v.trim()), true),
            _ => (default_config_path(), false),
        },
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => Config::parse(&text, &path).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !required => Ok(None),
        Err(e) => Err(format!("cannot read {path}: {e}")),
    }
}

/// `[links]` key: `[A-Za-z][A-Za-z0-9+.-]*`, stored lowercased.
fn valid_scheme(s: &str) -> Option<String> {
    let mut chars = s.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic()
        || !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    {
        return None;
    }
    Some(s.to_ascii_lowercase())
}

/// Everything in the default config above the `[keys]` bindings.
const DEFAULT_HEAD: &str = "\
# graph-tui config
#
# This file only overrides the built-in defaults: keep the lines you want to change.
# --print-config prints the full snapshot; copy it verbatim for an explicit config.
# A parse error reports path:line and exits; start with --no-config if it is broken.

[prefs]
history = 200          # undo depth
lang = en              # zh | en
cursor = real          # real (terminal cursor) | drawn (painted into the picture)
mouse = true           # false = ignore every mouse event
mouse_edges = true     # false = a right-drag on a box pans instead of linking
lane_gap = 3           # layered layout: min columns between boxes of one layer
layer_gap = 3          # layered layout: min rows between layers
margin = 0             # blank cells left around the picture
render = unicode       # unicode (box drawing) | ascii (plain ASCII, ^ v < > heads)
edge_color = auto      # auto (group colour) | #rrggbb (one ink)
text_color = auto      # auto (box/edge colour) | #rrggbb (one ink)
# Style menus list these in order (0-14 entries; empty = none). They always end with
# the custom input and the tail item auto/none. Comma-separated, `#rrggbb`, no duplicates.
menu_colors = #ffffff,#7f7f7f,#414141,#cd0000,#00cd00,#4c8ef8,#f0e442

[links]
# Links whose scheme you invented. `custom = my-reader` opens a `custom://...`
# target with `my-reader`: the first word is the program, the rest are its
# options, and the target is appended as the last argument -- never through a
# shell. A scheme without a command only shows a hint in the status line and
# runs nothing. Example (commented out; replace `custom` / `my-reader` with
# your own):
# custom = my-reader

[keys]
# Overrides normal mode only; the edit prompt, command line, search and menus
# keep their keys. Syntax: `key = action`; write `none` to drop a default key.
";

/// Full default config (all prefs + all key bindings), for `--print-config` and
/// `--init-config`.
pub fn default_text() -> String {
    let mut out = String::from(DEFAULT_HEAD);
    for (spec, action) in DEFAULT_BINDINGS {
        out.push_str(&format!("{spec} = {}\n", action.name()));
    }
    out.push_str("\n# available actions:\n");
    for (_, name, _, en) in Action::ALL {
        out.push_str(&format!("#   {name:<18} {en}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn km() -> KeyMap {
        KeyMap::defaults()
    }

    #[test]
    fn default_key_table_parses_without_duplicates() {
        let mut seen: HashMap<Key, &str> = HashMap::new();
        for (spec, action) in DEFAULT_BINDINGS {
            let key = Key::parse(spec).unwrap_or_else(|e| panic!("{spec}: {e}"));
            if let Some(prev) = seen.insert(key.clone(), action.name()) {
                panic!("{spec} 绑了两次:{prev} 与 {}", action.name());
            }
        }
        for (a, _, _, _) in Action::ALL {
            // Actions deliberately given no default key:
            // - confirm_selection: Enter belongs to open_link; bind it yourself to change that
            // - toggle_edge_labels: `:edge-labels` handles it; the action remains for
            //   manual binding
            if matches!(a.name(), "confirm_selection" | "toggle_edge_labels") {
                continue;
            }
            assert!(
                DEFAULT_BINDINGS.iter().any(|(_, b)| *b == *a),
                "动作 {} 没有默认键",
                a.name()
            );
        }
    }

    #[test]
    fn lookup_respects_case_and_modifiers() {
        let km = km();
        let none = KeyModifiers::NONE;
        assert_eq!(km.get(KeyCode::Char('e'), none), Some(Action::Link));
        assert_eq!(km.get(KeyCode::Char('E'), none), Some(Action::EgoToggle));
        assert_eq!(
            km.get(KeyCode::Char('e'), KeyModifiers::CONTROL),
            Some(Action::CycleEdge)
        );
        assert_eq!(
            km.get(KeyCode::Char('d'), KeyModifiers::CONTROL),
            Some(Action::LeapDown)
        );
        // Uppercase letters with SHIFT are recognised too (that is how terminals report them)
        assert_eq!(
            km.get(KeyCode::Char('E'), KeyModifiers::SHIFT),
            Some(Action::EgoToggle)
        );
        assert_eq!(km.get(KeyCode::Char('Z'), none), None);
    }

    /// `edge_color` / `text_color`: auto keeps as is, #rrggbb sets one ink, bad values error.
    #[test]
    fn default_ink_config() {
        let cfg = Config::parse("[prefs]\nedge_color = #ffffff\n", "t.ini").unwrap();
        assert_eq!(cfg.prefs.edge_color, Some(Some((0xff, 0xff, 0xff))));
        // Bad colours must be reported, not silently treated as auto
        assert!(Config::parse("[prefs]\ntext_color = white\n", "t.ini").is_err());
        let cfg =
            Config::parse("[prefs]\nedge_color = auto\ntext_color = auto\n", "t.ini").unwrap();
        assert_eq!(cfg.prefs.edge_color, Some(None));
        assert_eq!(cfg.prefs.text_color, Some(None));
    }

    /// `[links]`: command table for custom schemes.
    #[test]
    fn link_config_parses_and_validates() {
        let cfg = Config::parse("[links]\nfoo = /bin/echo\nBAR = my-reader -x\n", "t.ini")
            .expect("合法配置");
        assert_eq!(
            cfg.links,
            vec![
                ("foo".to_string(), "/bin/echo".to_string()),
                ("bar".to_string(), "my-reader -x".to_string()),
            ],
            "scheme 名规范成小写,命令原样保留"
        );
        // Duplicates (differing case counts as a duplicate)
        let err = Config::parse("[links]\nfoo = a\nFOO = b\n", "t.ini").unwrap_err();
        assert!(
            err.contains("t.ini:3") && err.contains("duplicate"),
            "{err}"
        );
        // Invalid scheme names
        for bad in ["1foo", "fo o", "fo_o", ""] {
            let err = Config::parse(&format!("[links]\n{bad} = a\n"), "t.ini").unwrap_err();
            assert!(err.contains("invalid scheme"), "{bad}: {err}");
        }
        // Empty command
        let err = Config::parse("[links]\nfoo =\n", "t.ini").unwrap_err();
        assert!(err.contains("needs a command"), "{err}");
        // Defaults produce no links and mention no particular product
        let cfg = Config::default();
        assert!(cfg.links.is_empty());
        let text = default_text();
        assert!(text.contains("[links]"), "{text}");
        assert!(text.contains("# custom = my-reader"));
        // Look only at the vendor name itself: the "omp" in `prompt` does not count
        let names_vendor = |line: &str| {
            line.to_ascii_lowercase()
                .split(|c: char| !(c.is_alphanumeric() || c == '+'))
                .any(|w| w == "omp")
        };
        assert!(
            !text.lines().any(names_vendor),
            "默认配置里不该出现厂商专用 scheme"
        );
    }

    #[test]
    fn config_override_unbind_duplicate_and_unknown_action() {
        let cfg = Config::parse("[keys]\nh = move_down\n\nx = none\n", "cfg.ini").unwrap();
        let mut km = km();
        for (k, a) in &cfg.keys {
            km.bind(k.clone(), *a);
        }
        assert_eq!(
            km.get(KeyCode::Char('h'), KeyModifiers::NONE),
            Some(Action::MoveDown)
        );
        assert_eq!(km.get(KeyCode::Char('x'), KeyModifiers::NONE), None);

        let e = Config::parse("[keys]\nh = move_left\nh = move_right\n", "c.ini").unwrap_err();
        assert!(e.contains("c.ini:3") && e.contains("duplicate"), "{e}");

        let e = Config::parse("[keys]\nh = nope\n", "c.ini").unwrap_err();
        assert!(e.contains("unknown action"), "{e}");
        assert!(e.contains("move_left"), "错误里该列出合法动作:{e}");

        let e = Config::parse("[other]\nx = 1\n", "c.ini").unwrap_err();
        assert!(
            e.contains("c.ini:1") && e.contains("unknown section"),
            "{e}"
        );

        let e = Config::parse("[prefs]\nhistory = -3\n", "c.ini").unwrap_err();
        assert!(e.contains("c.ini:2"), "{e}");
    }

    #[test]
    fn prefs_parse() {
        let cfg = Config::parse(
            "[prefs]\nhistory = 50\nlang = en\ncursor = drawn\nmouse = false\nmouse_edges = off\nlane_gap = 5\nlayer_gap = 7\nmargin = 2\n",
            "c.ini",
        )
        .unwrap();
        assert_eq!(cfg.prefs.lane_gap, Some(5.0));
        assert_eq!(cfg.prefs.layer_gap, Some(7.0));
        assert_eq!(cfg.prefs.margin, Some(2.0));
        assert_eq!(cfg.prefs.history, Some(50));
        assert_eq!(cfg.prefs.lang, Some(Lang::En));
        assert_eq!(cfg.prefs.drawn, Some(true));
        assert_eq!(cfg.prefs.mouse, Some(false));
        assert_eq!(cfg.prefs.mouse_edges, Some(false));
    }

    #[test]
    fn printed_config_round_trips() {
        let text = default_text();
        let cfg = Config::parse(&text, "print").expect("默认配置该能读");
        assert_eq!(cfg.keys.len(), DEFAULT_BINDINGS.len());
        for (k, a) in cfg.keys {
            let expect = DEFAULT_BINDINGS
                .iter()
                .find(|(spec, _)| Key::parse(spec).unwrap() == k)
                .map(|(_, a)| *a);
            assert_eq!(Some(a.unwrap()), expect, "{} 的动作对不上", k.display());
        }
        assert_eq!(cfg.prefs.history, Some(200));
        // 生成的配置不改变默认语言,并且整份只有英文
        assert_eq!(cfg.prefs.lang, Some(Lang::En));
        // The colour menu list is printed and reads back unchanged
        assert_eq!(
            cfg.prefs.menu_colors.as_deref(),
            Some(&DEFAULT_MENU_COLORS[..])
        );
        assert!(text.contains("menu_colors = #ffffff,#7f7f7f,"));
        assert!(text.is_ascii(), "生成的配置里出现了非 ASCII 字符");
    }

    /// `menu_colors`: absent = built-in list, empty = no colours, 0-14 entries, no duplicates
    #[test]
    fn menu_colors_config() {
        let cfg = Config::parse("[prefs]\n", "t.ini").unwrap();
        assert_eq!(cfg.prefs.menu_colors, None, "不写就用内置 7 色");
        let cfg = Config::parse("[prefs]\nmenu_colors =\n", "t.ini").unwrap();
        assert_eq!(cfg.prefs.menu_colors, Some(Vec::new()), "空值 = 0 个颜色");
        let cfg = Config::parse(
            "[prefs]\nmenu_colors = #FFFFFF, #AbCdEf ,#123456\n",
            "t.ini",
        )
        .unwrap();
        assert_eq!(
            cfg.prefs.menu_colors,
            Some(vec![
                (0xff, 0xff, 0xff),
                (0xab, 0xcd, 0xef),
                (0x12, 0x34, 0x56)
            ]),
            "容许逗号后的空格,大小写不敏感"
        );
        // 14 ok, 15 too many
        let fourteen: Vec<String> = (0..14).map(|i| format!("#0000{i:02x}")).collect();
        let ok = format!("[prefs]\nmenu_colors = {}\n", fourteen.join(","));
        assert_eq!(
            Config::parse(&ok, "t.ini")
                .unwrap()
                .prefs
                .menu_colors
                .map(|v| v.len()),
            Some(14)
        );
        let mut fifteen = fourteen.clone();
        fifteen.push("#0000ff".into());
        let err = Config::parse(
            &format!("[prefs]\nmenu_colors = {}\n", fifteen.join(",")),
            "t.ini",
        )
        .unwrap_err();
        assert!(err.contains("at most 14"), "{err}");
        // Duplicates and bad entries are errors, not silently cleaned up
        let err = Config::parse("[prefs]\nmenu_colors = #ffffff,#FFFFFF\n", "t.ini").unwrap_err();
        assert!(err.contains("twice"), "{err}");
        let err = Config::parse("[prefs]\nmenu_colors = #ffffff,red\n", "t.ini").unwrap_err();
        assert!(err.contains("#rrggbb"), "{err}");
        let err = Config::parse("[prefs]\nmenu_colors = ffffff\n", "t.ini").unwrap_err();
        assert!(err.contains("#rrggbb"), "{err}");
        // A `#` list is not mistaken for an end-of-line comment
        let cfg = Config::parse(
            "[prefs]\nmenu_colors = #ffffff,#000000  # two greys\n",
            "t.ini",
        )
        .unwrap();
        assert_eq!(cfg.prefs.menu_colors.map(|v| v.len()), Some(2));
    }
}
