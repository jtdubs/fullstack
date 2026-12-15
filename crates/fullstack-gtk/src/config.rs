use std::env;
use std::fs;
use std::path::PathBuf;

use fullstack_core::{AngleMode, FormatOptions, NumberBase, NumberFormat};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemePreset {
    #[default]
    System,
    Dark,
    Light,
    CatppuccinMocha,
    GruvboxDark,
    Nord,
    SolarizedDark,
    SolarizedLight,
}

impl ThemePreset {
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "system" | "default" | "auto" => Some(Self::System),
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "catppuccin" | "catppuccin-mocha" | "mocha" => Some(Self::CatppuccinMocha),
            "gruvbox" | "gruvbox-dark" => Some(Self::GruvboxDark),
            "nord" => Some(Self::Nord),
            "solarized-dark" | "solarized" => Some(Self::SolarizedDark),
            "solarized-light" => Some(Self::SolarizedLight),
            _ => None,
        }
    }

    /// Returns `Some(true)` to force dark GTK theme, `Some(false)` to force light,
    /// or `None` to follow the desktop/portal preference.
    pub const fn prefer_dark(self) -> Option<bool> {
        match self {
            Self::System => None,
            Self::Light | Self::SolarizedLight => Some(false),
            Self::Dark
            | Self::CatppuccinMocha
            | Self::GruvboxDark
            | Self::Nord
            | Self::SolarizedDark => Some(true),
        }
    }

    /// Optional CSS palette override for named color themes.
    pub const fn palette_css(self) -> Option<&'static str> {
        match self {
            Self::System | Self::Dark | Self::Light => None,
            Self::CatppuccinMocha => Some(
                "@define-color window_bg_color #1e1e2e;\n\
                 @define-color window_fg_color #cdd6f4;\n\
                 @define-color view_bg_color #181825;\n\
                 @define-color view_fg_color #cdd6f4;\n\
                 @define-color accent_bg_color #89b4fa;\n\
                 @define-color accent_color #89b4fa;\n\
                 @define-color error_color #f38ba8;\n\
                 window { background-color: #1e1e2e; color: #cdd6f4; }\n\
                 entry.command-entry { background-color: #181825; color: #cdd6f4; }\n\
                 .help-card { background-color: #181825; color: #cdd6f4; border-color: #45475a; }\n",
            ),
            Self::GruvboxDark => Some(
                "@define-color window_bg_color #282828;\n\
                 @define-color window_fg_color #ebdbb2;\n\
                 @define-color view_bg_color #1d2021;\n\
                 @define-color view_fg_color #ebdbb2;\n\
                 @define-color accent_bg_color #fabd2f;\n\
                 @define-color accent_color #fabd2f;\n\
                 @define-color error_color #fb4934;\n\
                 window { background-color: #282828; color: #ebdbb2; }\n\
                 entry.command-entry { background-color: #1d2021; color: #ebdbb2; }\n\
                 .help-card { background-color: #1d2021; color: #ebdbb2; border-color: #504945; }\n",
            ),
            Self::Nord => Some(
                "@define-color window_bg_color #2e3440;\n\
                 @define-color window_fg_color #eceff4;\n\
                 @define-color view_bg_color #242933;\n\
                 @define-color view_fg_color #eceff4;\n\
                 @define-color accent_bg_color #88c0d0;\n\
                 @define-color accent_color #88c0d0;\n\
                 @define-color error_color #bf616a;\n\
                 window { background-color: #2e3440; color: #eceff4; }\n\
                 entry.command-entry { background-color: #242933; color: #eceff4; }\n\
                 .help-card { background-color: #242933; color: #eceff4; border-color: #4c566a; }\n",
            ),
            Self::SolarizedDark => Some(
                "@define-color window_bg_color #002b36;\n\
                 @define-color window_fg_color #93a1a1;\n\
                 @define-color view_bg_color #073642;\n\
                 @define-color view_fg_color #93a1a1;\n\
                 @define-color accent_bg_color #268bd2;\n\
                 @define-color accent_color #268bd2;\n\
                 @define-color error_color #dc322f;\n\
                 window { background-color: #002b36; color: #93a1a1; }\n\
                 entry.command-entry { background-color: #073642; color: #eee8d5; }\n\
                 .help-card { background-color: #073642; color: #93a1a1; border-color: #586e75; }\n",
            ),
            Self::SolarizedLight => Some(
                "@define-color window_bg_color #fdf6e3;\n\
                 @define-color window_fg_color #586e75;\n\
                 @define-color view_bg_color #eee8d5;\n\
                 @define-color view_fg_color #586e75;\n\
                 @define-color accent_bg_color #268bd2;\n\
                 @define-color accent_color #268bd2;\n\
                 @define-color error_color #dc322f;\n\
                 window { background-color: #fdf6e3; color: #586e75; }\n\
                 entry.command-entry { background-color: #eee8d5; color: #073642; }\n\
                 .help-card { background-color: #eee8d5; color: #586e75; border-color: #93a1a1; }\n",
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FontConfig {
    pub family: Option<String>,
    pub size: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowConfig {
    pub decorations: bool,
    pub width: i32,
    pub height: i32,
    pub min_width: i32,
    pub min_height: i32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            decorations: true,
            width: 420,
            height: 380,
            min_width: 280,
            min_height: 200,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DefaultsConfig {
    pub angle: AngleMode,
    pub number_format: NumberFormat,
    pub number_base: NumberBase,
    pub thousands_sep: bool,
}

impl DefaultsConfig {
    pub const fn format_options(self) -> FormatOptions {
        FormatOptions {
            number_format: self.number_format,
            number_base: self.number_base,
            thousands_sep: self.thousands_sep,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionConfig {
    pub persist: bool,
    pub max_history: usize,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            persist: true,
            max_history: 500,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Config {
    pub theme: ThemePreset,
    pub font: FontConfig,
    pub window: WindowConfig,
    pub defaults: DefaultsConfig,
    pub session: SessionConfig,
}

impl Config {
    /// Load configuration from `$XDG_CONFIG_HOME/fullstack/config.kdl` (or `~/.config/fullstack/config.kdl`).
    /// Returns defaults if the file does not exist, plus an optional warning message on parse/read errors.
    pub fn load() -> (Self, Option<String>) {
        let Some(path) = config_path() else {
            return (Self::default(), None);
        };
        if !path.exists() {
            return (Self::default(), None);
        }
        match fs::read_to_string(&path) {
            Ok(content) => match Self::parse_kdl(&content) {
                Ok(cfg) => (cfg, None),
                Err(err) => (
                    Self::default(),
                    Some(format!("config error in {}: {err}", path.display())),
                ),
            },
            Err(err) => (
                Self::default(),
                Some(format!("failed to read {}: {err}", path.display())),
            ),
        }
    }

    /// Generate dynamic CSS for the configured theme preset and font settings.
    pub fn dynamic_css(&self) -> String {
        let mut css = String::new();
        if let Some(palette) = self.theme.palette_css() {
            css.push_str(palette);
        }
        let mut font_rules = String::new();
        if let Some(family) = &self.font.family {
            let escaped = family.replace('\\', "\\\\").replace('"', "\\\"");
            font_rules.push_str(&format!("font-family: \"{escaped}\", monospace; "));
        }
        if let Some(size) = self.font.size {
            if size > 0.0 {
                font_rules.push_str(&format!("font-size: {size}pt; "));
            }
        }
        if !font_rules.is_empty() {
            css.push_str(&format!("window, .command-entry {{ {font_rules}}}\n"));
        }
        css
    }

    /// Parse a KDL document (supporting both KDL v1 and v2 conventions) into `Config`.
    pub fn parse_kdl(src: &str) -> Result<Self, String> {
        let nodes = parse_kdl_nodes(src)?;
        let mut cfg = Self::default();
        for node in &nodes {
            cfg.apply_top_node(node)?;
        }
        Ok(cfg)
    }

    fn apply_top_node(&mut self, node: &KdlNode) -> Result<(), String> {
        match node.name.as_str() {
            "theme" => {
                let s = node.first_str().ok_or("`theme` expects a theme name")?;
                self.theme =
                    ThemePreset::parse(s).ok_or_else(|| format!("unknown theme preset `{s}`"))?;
            }
            "font" => {
                if let Some(family) = node.prop_str("family").or_else(|| node.first_str()) {
                    self.font.family = Some(family.to_string());
                }
                if let Some(size) = node.prop_f64("size") {
                    self.font.size = Some(size);
                }
                for child in &node.children {
                    match child.name.as_str() {
                        "family" => {
                            let s = child.first_str().ok_or("`font.family` expects a string")?;
                            self.font.family = Some(s.to_string());
                        }
                        "size" => {
                            let n = child.first_f64().ok_or("`font.size` expects a number")?;
                            self.font.size = Some(n);
                        }
                        other => return Err(format!("unknown font option `{other}`")),
                    }
                }
            }
            "font-family" => {
                let s = node.first_str().ok_or("`font-family` expects a string")?;
                self.font.family = Some(s.to_string());
            }
            "font-size" => {
                let n = node.first_f64().ok_or("`font-size` expects a number")?;
                self.font.size = Some(n);
            }
            "window" => {
                if let Some(dec) = node.prop_bool("decorations") {
                    self.window.decorations = dec;
                }
                if let Some(w) = node.prop_i32("width") {
                    self.window.width = w.max(100);
                }
                if let Some(h) = node.prop_i32("height") {
                    self.window.height = h.max(100);
                }
                if let Some(mw) = node.prop_i32("min-width") {
                    self.window.min_width = mw.max(100);
                }
                if let Some(mh) = node.prop_i32("min-height") {
                    self.window.min_height = mh.max(100);
                }
                for child in &node.children {
                    match child.name.as_str() {
                        "decorations" => {
                            self.window.decorations = child
                                .first_bool()
                                .ok_or("`window.decorations` expects a boolean")?;
                        }
                        "width" => {
                            self.window.width = child
                                .first_i32()
                                .ok_or("`window.width` expects an integer")?
                                .max(100);
                        }
                        "height" => {
                            self.window.height = child
                                .first_i32()
                                .ok_or("`window.height` expects an integer")?
                                .max(100);
                        }
                        "min-width" => {
                            self.window.min_width = child
                                .first_i32()
                                .ok_or("`window.min-width` expects an integer")?
                                .max(100);
                        }
                        "min-height" => {
                            self.window.min_height = child
                                .first_i32()
                                .ok_or("`window.min-height` expects an integer")?
                                .max(100);
                        }
                        other => return Err(format!("unknown window option `{other}`")),
                    }
                }
            }
            "decorations" => {
                self.window.decorations =
                    node.first_bool().ok_or("`decorations` expects a boolean")?;
            }
            "defaults" => {
                if let Some(angle) = node.prop_str("angle") {
                    self.defaults.angle = parse_angle(angle)?;
                }
                if let Some(fmt) = node.prop_str("format") {
                    self.defaults.number_format =
                        parse_number_format(fmt, node.prop_i32("precision"))?;
                }
                if let Some(base) = node.prop_str("base") {
                    self.defaults.number_base = parse_base(base)?;
                }
                if let Some(sep) = node.prop_bool("thousands-sep") {
                    self.defaults.thousands_sep = sep;
                }
                for child in &node.children {
                    self.apply_defaults_node(child)?;
                }
            }
            "angle" | "format" | "base" | "thousands-sep" => {
                self.apply_defaults_node(node)?;
            }
            "session" => {
                if let Some(persist) = node.prop_bool("persist") {
                    self.session.persist = persist;
                }
                if let Some(max_hist) = node.prop_i32("max-history") {
                    self.session.max_history = max_hist.max(0) as usize;
                }
                for child in &node.children {
                    match child.name.as_str() {
                        "persist" => {
                            self.session.persist = child
                                .first_bool()
                                .ok_or("`session.persist` expects a boolean")?;
                        }
                        "max-history" => {
                            let n = child
                                .first_i32()
                                .ok_or("`session.max-history` expects an integer")?;
                            self.session.max_history = n.max(0) as usize;
                        }
                        other => return Err(format!("unknown session option `{other}`")),
                    }
                }
            }
            "persist" => {
                self.session.persist = node.first_bool().ok_or("`persist` expects a boolean")?;
            }
            other => return Err(format!("unknown config node `{other}`")),
        }
        Ok(())
    }

    fn apply_defaults_node(&mut self, node: &KdlNode) -> Result<(), String> {
        match node.name.as_str() {
            "angle" => {
                let s = node.first_str().ok_or("`angle` expects `rad` or `deg`")?;
                self.defaults.angle = parse_angle(s)?;
            }
            "format" => {
                let s = node
                    .first_str()
                    .ok_or("`format` expects `norm`, `fix`, `sci`, or `eng`")?;
                let prec = node.prop_i32("precision").or_else(|| node.nth_i32(1));
                self.defaults.number_format = parse_number_format(s, prec)?;
            }
            "base" => {
                let s = node
                    .first_str()
                    .ok_or("`base` expects `dec`, `hex`, `bin`, or `oct`")?;
                self.defaults.number_base = parse_base(s)?;
            }
            "thousands-sep" => {
                self.defaults.thousands_sep = node
                    .first_bool()
                    .ok_or("`thousands-sep` expects a boolean")?;
            }
            other => return Err(format!("unknown defaults option `{other}`")),
        }
        Ok(())
    }
}

fn parse_angle(s: &str) -> Result<AngleMode, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "rad" | "radians" => Ok(AngleMode::Radians),
        "deg" | "degrees" => Ok(AngleMode::Degrees),
        "grad" | "gradians" => Ok(AngleMode::Gradians),
        _ => Err(format!(
            "invalid angle mode `{s}` (expected `rad`, `deg`, or `grad`)"
        )),
    }
}

fn parse_number_format(s: &str, precision: Option<i32>) -> Result<NumberFormat, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "norm" | "normal" => Ok(NumberFormat::Normal),
        "sci" | "scientific" => Ok(NumberFormat::Scientific),
        "eng" | "engineering" => Ok(NumberFormat::Engineering),
        "fix" | "fixed" => {
            let dp = precision.unwrap_or(2);
            if !(0..=15).contains(&dp) {
                return Err(format!("fixed precision must be 0..=15, got {dp}"));
            }
            Ok(NumberFormat::Fixed(dp as u32))
        }
        _ => Err(format!(
            "invalid number format `{s}` (expected `norm`, `fix`, `sci`, or `eng`)"
        )),
    }
}

fn parse_base(s: &str) -> Result<NumberBase, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "dec" | "decimal" => Ok(NumberBase::Dec),
        "hex" | "hexadecimal" => Ok(NumberBase::Hex),
        "bin" | "binary" => Ok(NumberBase::Bin),
        "oct" | "octal" => Ok(NumberBase::Oct),
        _ => Err(format!(
            "invalid number base `{s}` (expected `dec`, `hex`, `bin`, or `oct`)"
        )),
    }
}

/// Resolve `$XDG_CONFIG_HOME/fullstack`, falling back to `$HOME/.config/fullstack`.
pub fn config_dir() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("fullstack"));
        }
    }
    env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".config").join("fullstack"))
}

pub fn config_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("config.kdl"))
}

pub fn user_css_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("style.css"))
}

// ---------------------------------------------------------------------------
// Minimal, self-contained KDL v1/v2 parser for configuration documents
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum KdlValue {
    Str(String),
    Num(f64),
    Bool(bool),
    Null,
}

#[derive(Debug, Clone)]
struct KdlNode {
    name: String,
    args: Vec<KdlValue>,
    props: Vec<(String, KdlValue)>,
    children: Vec<KdlNode>,
}

impl KdlNode {
    fn first_str(&self) -> Option<&str> {
        match self.args.first()? {
            KdlValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn first_bool(&self) -> Option<bool> {
        match self.args.first()? {
            KdlValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn first_f64(&self) -> Option<f64> {
        match self.args.first()? {
            KdlValue::Num(n) => Some(*n),
            _ => None,
        }
    }

    fn first_i32(&self) -> Option<i32> {
        self.nth_i32(0)
    }

    fn nth_i32(&self, idx: usize) -> Option<i32> {
        match self.args.get(idx)? {
            KdlValue::Num(n) if n.fract() == 0.0 => Some(*n as i32),
            _ => None,
        }
    }

    fn prop(&self, key: &str) -> Option<&KdlValue> {
        self.props
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    fn prop_str(&self, key: &str) -> Option<&str> {
        match self.prop(key)? {
            KdlValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn prop_bool(&self, key: &str) -> Option<bool> {
        match self.prop(key)? {
            KdlValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn prop_f64(&self, key: &str) -> Option<f64> {
        match self.prop(key)? {
            KdlValue::Num(n) => Some(*n),
            _ => None,
        }
    }

    fn prop_i32(&self, key: &str) -> Option<i32> {
        match self.prop(key)? {
            KdlValue::Num(n) if n.fract() == 0.0 => Some(*n as i32),
            _ => None,
        }
    }
}

struct KdlParser<'a> {
    bytes: &'a [u8],
    src: &'a str,
    pos: usize,
}

impl<'a> KdlParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            src,
            pos: 0,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.pos + offset).copied()
    }

    fn skip_hws_and_comments(&mut self) -> Result<(), String> {
        loop {
            while let Some(b) = self.peek() {
                if b == b' ' || b == b'\t' {
                    self.pos += 1;
                } else if b == b'\\' {
                    // Line continuation: `\` followed by optional horizontal whitespace and newline.
                    let saved = self.pos;
                    self.pos += 1;
                    while matches!(self.peek(), Some(b' ' | b'\t')) {
                        self.pos += 1;
                    }
                    if self.peek() == Some(b'\r') {
                        self.pos += 1;
                    }
                    if self.peek() == Some(b'\n') {
                        self.pos += 1;
                    } else {
                        self.pos = saved;
                        break;
                    }
                } else {
                    break;
                }
            }

            if self.peek() == Some(b'/') && self.peek_at(1) == Some(b'/') {
                while let Some(b) = self.peek() {
                    if b == b'\n' {
                        break;
                    }
                    self.pos += 1;
                }
                continue;
            }
            if self.peek() == Some(b'/') && self.peek_at(1) == Some(b'*') {
                self.skip_block_comment()?;
                continue;
            }
            break;
        }
        Ok(())
    }

    fn skip_ws_and_newlines(&mut self) -> Result<(), String> {
        loop {
            self.skip_hws_and_comments()?;
            if matches!(self.peek(), Some(b'\n' | b'\r' | b';')) {
                self.pos += 1;
            } else {
                break;
            }
        }
        Ok(())
    }

    fn skip_block_comment(&mut self) -> Result<(), String> {
        self.pos += 2; // skip `/*`
        let mut depth = 1usize;
        while self.pos < self.bytes.len() && depth > 0 {
            if self.peek() == Some(b'/') && self.peek_at(1) == Some(b'*') {
                depth += 1;
                self.pos += 2;
            } else if self.peek() == Some(b'*') && self.peek_at(1) == Some(b'/') {
                depth -= 1;
                self.pos += 2;
            } else {
                self.pos += 1;
            }
        }
        if depth > 0 {
            return Err("unterminated block comment".to_string());
        }
        Ok(())
    }

    fn parse_nodes(&mut self, stop_on_rbrace: bool) -> Result<Vec<KdlNode>, String> {
        let mut nodes = Vec::new();
        loop {
            self.skip_ws_and_newlines()?;
            match self.peek() {
                None => {
                    if stop_on_rbrace {
                        return Err("expected `}` before end of file".to_string());
                    }
                    break;
                }
                Some(b'}') => {
                    if stop_on_rbrace {
                        self.pos += 1;
                        break;
                    }
                    return Err("unexpected `}`".to_string());
                }
                _ => {}
            }

            let slashdashed = self.peek() == Some(b'/') && self.peek_at(1) == Some(b'-');
            if slashdashed {
                self.pos += 2;
                self.skip_ws_and_newlines()?;
            }

            let node = self.parse_node()?;
            if !slashdashed {
                nodes.push(node);
            }
        }
        Ok(nodes)
    }

    fn parse_node(&mut self) -> Result<KdlNode, String> {
        let name = self.parse_ident_or_string()?;
        let mut args = Vec::new();
        let mut props = Vec::new();
        let mut children = Vec::new();

        loop {
            self.skip_hws_and_comments()?;
            match self.peek() {
                None | Some(b'\n' | b'\r' | b';') => {
                    if matches!(self.peek(), Some(b'\n' | b'\r' | b';')) {
                        self.pos += 1;
                    }
                    break;
                }
                Some(b'}') => break,
                Some(b'{') => {
                    self.pos += 1;
                    children = self.parse_nodes(true)?;
                    break;
                }
                Some(b'/') if self.peek_at(1) == Some(b'-') => {
                    // Slashdash an argument, property, or child block.
                    self.pos += 2;
                    self.skip_hws_and_comments()?;
                    if self.peek() == Some(b'{') {
                        self.pos += 1;
                        let _ = self.parse_nodes(true)?;
                    } else {
                        let _ = self.parse_arg_or_prop()?;
                    }
                }
                _ => match self.parse_arg_or_prop()? {
                    ArgOrProp::Arg(v) => args.push(v),
                    ArgOrProp::Prop(k, v) => props.push((k, v)),
                },
            }
        }

        Ok(KdlNode {
            name,
            args,
            props,
            children,
        })
    }

    fn parse_arg_or_prop(&mut self) -> Result<ArgOrProp, String> {
        let saved = self.pos;
        if let Ok(key) = self.parse_ident_or_string() {
            if self.peek() == Some(b'=') {
                self.pos += 1;
                let val = self.parse_value()?;
                return Ok(ArgOrProp::Prop(key, val));
            }
        }
        self.pos = saved;
        let val = self.parse_value()?;
        Ok(ArgOrProp::Arg(val))
    }

    fn parse_ident_or_string(&mut self) -> Result<String, String> {
        if self.peek() == Some(b'"') {
            self.parse_quoted_string()
        } else {
            self.parse_bare_token()
        }
    }

    fn parse_value(&mut self) -> Result<KdlValue, String> {
        if self.peek() == Some(b'"') {
            return Ok(KdlValue::Str(self.parse_quoted_string()?));
        }
        let tok = self.parse_bare_token()?;
        match tok.as_str() {
            "true" | "#true" => Ok(KdlValue::Bool(true)),
            "false" | "#false" => Ok(KdlValue::Bool(false)),
            "null" | "#null" => Ok(KdlValue::Null),
            _ => {
                let cleaned = tok.replace('_', "");
                if let Ok(n) = cleaned.parse::<f64>() {
                    if n.is_finite() {
                        return Ok(KdlValue::Num(n));
                    }
                }
                Ok(KdlValue::Str(tok))
            }
        }
    }

    fn parse_quoted_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err("expected `\"`".to_string());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let ch = self.src[self.pos..].chars().next().unwrap();
            self.pos += ch.len_utf8();
            match ch {
                '"' => return Ok(out),
                '\\' => {
                    let esc = self.src[self.pos..]
                        .chars()
                        .next()
                        .ok_or("unterminated escape sequence")?;
                    self.pos += esc.len_utf8();
                    match esc {
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        '\\' => out.push('\\'),
                        '"' => out.push('"'),
                        '/' => out.push('/'),
                        other => out.push(other),
                    }
                }
                other => out.push(other),
            }
        }
        Err("unterminated quoted string".to_string())
    }

    fn parse_bare_token(&mut self) -> Result<String, String> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace()
                || matches!(
                    b,
                    b';' | b'{' | b'}' | b'=' | b'"' | b'(' | b')' | b'[' | b']'
                )
            {
                break;
            }
            if b == b'/' && matches!(self.peek_at(1), Some(b'/' | b'*')) {
                break;
            }
            self.pos += 1;
        }
        if self.pos == start {
            return Err(format!("unexpected character at byte {}", self.pos));
        }
        Ok(self.src[start..self.pos].to_string())
    }
}

enum ArgOrProp {
    Arg(KdlValue),
    Prop(String, KdlValue),
}

fn parse_kdl_nodes(src: &str) -> Result<Vec<KdlNode>, String> {
    let mut parser = KdlParser::new(src);
    parser.parse_nodes(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_kdl_config() {
        let kdl = r#"
            // User config
            theme "catppuccin-mocha"

            font {
                family "JetBrains Mono"
                size 13.5
            }

            window {
                decorations #false
                width 480
                height 420
                min-width 320
                min-height 240
            }

            defaults {
                angle "deg"
                format "fix" precision=3
                base "hex"
                thousands-sep true
            }

            session {
                persist #true
                max-history 250
            }

            /- ignored-node "should not error" {
                nested 123
            }
        "#;

        let cfg = Config::parse_kdl(kdl).unwrap();
        assert_eq!(cfg.theme, ThemePreset::CatppuccinMocha);
        assert_eq!(cfg.font.family.as_deref(), Some("JetBrains Mono"));
        assert_eq!(cfg.font.size, Some(13.5));
        assert!(!cfg.window.decorations);
        assert_eq!(cfg.window.width, 480);
        assert_eq!(cfg.window.height, 420);
        assert_eq!(cfg.window.min_width, 320);
        assert_eq!(cfg.window.min_height, 240);
        assert_eq!(cfg.defaults.angle, AngleMode::Degrees);
        assert_eq!(cfg.defaults.number_format, NumberFormat::Fixed(3));
        assert_eq!(cfg.defaults.number_base, NumberBase::Hex);
        assert!(cfg.defaults.thousands_sep);
        assert!(cfg.session.persist);
        assert_eq!(cfg.session.max_history, 250);
    }

    #[test]
    fn parses_flat_and_inline_properties() {
        let kdl = r#"
            /* block /* nested */ comment */
            theme nord
            font-family "Fira Code"; font-size 12
            decorations false
            defaults angle=deg format=eng thousands-sep=#true
            persist #false
        "#;

        let cfg = Config::parse_kdl(kdl).unwrap();
        assert_eq!(cfg.theme, ThemePreset::Nord);
        assert_eq!(cfg.font.family.as_deref(), Some("Fira Code"));
        assert_eq!(cfg.font.size, Some(12.0));
        assert!(!cfg.window.decorations);
        assert_eq!(cfg.defaults.angle, AngleMode::Degrees);
        assert_eq!(cfg.defaults.number_format, NumberFormat::Engineering);
        assert!(cfg.defaults.thousands_sep);
        assert!(!cfg.session.persist);
    }

    #[test]
    fn rejects_invalid_values() {
        assert!(Config::parse_kdl(r#"theme "unknown-theme""#).is_err());
        assert_eq!(
            Config::parse_kdl(r#"defaults { angle "gradians" }"#)
                .unwrap()
                .defaults
                .angle,
            AngleMode::Gradians
        );
        assert!(Config::parse_kdl(r#"defaults { angle "turns" }"#).is_err());
        assert!(Config::parse_kdl(r#"defaults { format "fix" 99 }"#).is_err());
        assert!(Config::parse_kdl(r#"unknown-key 123"#).is_err());
    }

    #[test]
    fn generates_dynamic_css() {
        let mut cfg = Config::default();
        assert!(cfg.dynamic_css().is_empty());

        cfg.theme = ThemePreset::GruvboxDark;
        cfg.font.family = Some("Iosevka".to_string());
        cfg.font.size = Some(14.0);
        let css = cfg.dynamic_css();
        assert!(css.contains("#282828"));
        assert!(css.contains("\"Iosevka\""));
        assert!(css.contains("14pt"));
    }

    #[test]
    fn parses_example_contrib_config() {
        let example = include_str!("../../../contrib/config.kdl");
        let cfg = Config::parse_kdl(example).expect("contrib/config.kdl must remain valid");
        assert_eq!(cfg.theme, ThemePreset::System);
        assert_eq!(cfg.defaults.angle, AngleMode::Radians);
        assert_eq!(cfg.defaults.number_base, NumberBase::Dec);
        assert_eq!(cfg.defaults.number_format, NumberFormat::Normal);
        assert!(!cfg.defaults.thousands_sep);
        assert!(cfg.session.persist);
    }
}
