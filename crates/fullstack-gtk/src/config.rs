use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;

use fullstack_core::lexer::{is_reserved_name, is_valid_ident, validate_block};
use fullstack_core::{AngleMode, FormatOptions, NumberBase, NumberFormat};

use crate::kdl::{self, KdlNode};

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
    pub macros: BTreeMap<String, String>,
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
        if let Some(size) = self.font.size
            && size > 0.0
        {
            font_rules.push_str(&format!("font-size: {size}pt; "));
        }
        if !font_rules.is_empty() {
            css.push_str(&format!("window, .command-entry {{ {font_rules}}}\n"));
        }
        css
    }

    /// Parse a KDL document (supporting both KDL v1 and v2 conventions) into `Config`.
    pub fn parse_kdl(src: &str) -> Result<Self, String> {
        let nodes = kdl::parse_nodes(src)?;
        let mut cfg = Self::default();
        for node in &nodes {
            cfg.apply_top_node(node)?;
        }
        Ok(cfg)
    }

    fn apply_top_node(&mut self, node: &KdlNode) -> Result<(), String> {
        match node.name.as_str() {
            "theme" => {
                node.reject_unknown_props(&[])?;
                let s = node.first_str().ok_or("`theme` expects a theme name")?;
                self.theme =
                    ThemePreset::parse(s).ok_or_else(|| format!("unknown theme preset `{s}`"))?;
            }
            "font" => {
                node.reject_unknown_props(&["family", "size"])?;
                if let Some(family) = node.prop_str("family").or_else(|| node.first_str()) {
                    self.font.family = Some(family.to_string());
                }
                if node.prop("size").is_some() {
                    let size = node
                        .prop_f64("size")
                        .ok_or("`font.size` expects a number")?;
                    self.font.size = Some(validate_font_size(size)?);
                }
                for child in &node.children {
                    match child.name.as_str() {
                        "family" => {
                            child.reject_unknown_props(&[])?;
                            let s = child.first_str().ok_or("`font.family` expects a string")?;
                            self.font.family = Some(s.to_string());
                        }
                        "size" => {
                            child.reject_unknown_props(&[])?;
                            let n = child.first_f64().ok_or("`font.size` expects a number")?;
                            self.font.size = Some(validate_font_size(n)?);
                        }
                        other => return Err(format!("unknown font option `{other}`")),
                    }
                }
            }
            "font-family" => {
                node.reject_unknown_props(&[])?;
                let s = node.first_str().ok_or("`font-family` expects a string")?;
                self.font.family = Some(s.to_string());
            }
            "font-size" => {
                node.reject_unknown_props(&[])?;
                let n = node.first_f64().ok_or("`font-size` expects a number")?;
                self.font.size = Some(validate_font_size(n)?);
            }
            "window" => {
                node.reject_unknown_props(&[
                    "decorations",
                    "width",
                    "height",
                    "min-width",
                    "min-height",
                ])?;
                if node.prop("decorations").is_some() {
                    self.window.decorations = node
                        .prop_bool("decorations")
                        .ok_or("`window.decorations` expects a boolean")?;
                }
                if node.prop("width").is_some() {
                    let w = node
                        .prop_i32("width")
                        .ok_or("`window.width` expects an integer")?;
                    self.window.width = w.max(100);
                }
                if node.prop("height").is_some() {
                    let h = node
                        .prop_i32("height")
                        .ok_or("`window.height` expects an integer")?;
                    self.window.height = h.max(100);
                }
                if node.prop("min-width").is_some() {
                    let mw = node
                        .prop_i32("min-width")
                        .ok_or("`window.min-width` expects an integer")?;
                    self.window.min_width = mw.max(100);
                }
                if node.prop("min-height").is_some() {
                    let mh = node
                        .prop_i32("min-height")
                        .ok_or("`window.min-height` expects an integer")?;
                    self.window.min_height = mh.max(100);
                }
                for child in &node.children {
                    match child.name.as_str() {
                        "decorations" => {
                            child.reject_unknown_props(&[])?;
                            self.window.decorations = child
                                .first_bool()
                                .ok_or("`window.decorations` expects a boolean")?;
                        }
                        "width" => {
                            child.reject_unknown_props(&[])?;
                            self.window.width = child
                                .first_i32()
                                .ok_or("`window.width` expects an integer")?
                                .max(100);
                        }
                        "height" => {
                            child.reject_unknown_props(&[])?;
                            self.window.height = child
                                .first_i32()
                                .ok_or("`window.height` expects an integer")?
                                .max(100);
                        }
                        "min-width" => {
                            child.reject_unknown_props(&[])?;
                            self.window.min_width = child
                                .first_i32()
                                .ok_or("`window.min-width` expects an integer")?
                                .max(100);
                        }
                        "min-height" => {
                            child.reject_unknown_props(&[])?;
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
                node.reject_unknown_props(&[])?;
                self.window.decorations =
                    node.first_bool().ok_or("`decorations` expects a boolean")?;
            }
            "defaults" => {
                node.reject_unknown_props(&[
                    "angle",
                    "format",
                    "precision",
                    "base",
                    "thousands-sep",
                ])?;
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
                if node.prop("thousands-sep").is_some() {
                    self.defaults.thousands_sep = node
                        .prop_bool("thousands-sep")
                        .ok_or("`defaults.thousands-sep` expects a boolean")?;
                }
                for child in &node.children {
                    self.apply_defaults_node(child)?;
                }
            }
            "angle" | "format" | "base" | "thousands-sep" => {
                self.apply_defaults_node(node)?;
            }
            "session" => {
                node.reject_unknown_props(&["persist", "max-history"])?;
                if node.prop("persist").is_some() {
                    self.session.persist = node
                        .prop_bool("persist")
                        .ok_or("`session.persist` expects a boolean")?;
                }
                if node.prop("max-history").is_some() {
                    let max_hist = node
                        .prop_i32("max-history")
                        .ok_or("`session.max-history` expects an integer")?;
                    self.session.max_history = max_hist.max(0) as usize;
                }
                for child in &node.children {
                    match child.name.as_str() {
                        "persist" => {
                            child.reject_unknown_props(&[])?;
                            self.session.persist = child
                                .first_bool()
                                .ok_or("`session.persist` expects a boolean")?;
                        }
                        "max-history" => {
                            child.reject_unknown_props(&[])?;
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
                node.reject_unknown_props(&[])?;
                self.session.persist = node.first_bool().ok_or("`persist` expects a boolean")?;
            }
            "macro" => {
                node.reject_unknown_props(&[])?;
                let name = node
                    .nth_str(0)
                    .ok_or("`macro` expects a macro name and body string")?;
                let body = node
                    .nth_str(1)
                    .ok_or("`macro` expects a macro name and body string")?;
                self.insert_macro(name, body)?;
            }
            "macros" => {
                node.reject_unknown_props(&[])?;
                for child in &node.children {
                    child.reject_unknown_props(&[])?;
                    let body = child
                        .first_str()
                        .ok_or_else(|| format!("macro `{}` expects a body string", child.name))?;
                    self.insert_macro(&child.name, body)?;
                }
            }
            other => return Err(format!("unknown config node `{other}`")),
        }
        Ok(())
    }

    fn insert_macro(&mut self, name: &str, body: &str) -> Result<(), String> {
        if !is_valid_ident(name) {
            return Err(format!("invalid macro name `{name}`"));
        }
        if is_reserved_name(name) {
            return Err(format!(
                "macro name `{name}` conflicts with a built-in command or unit"
            ));
        }
        let canonical = validate_block(body).map_err(|e| format!("macro `{name}`: {e}"))?;
        self.macros.insert(name.to_string(), canonical);
        Ok(())
    }

    fn apply_defaults_node(&mut self, node: &KdlNode) -> Result<(), String> {
        match node.name.as_str() {
            "angle" => {
                node.reject_unknown_props(&[])?;
                let s = node
                    .first_str()
                    .ok_or("`angle` expects `rad`, `deg`, or `grad`")?;
                self.defaults.angle = parse_angle(s)?;
            }
            "format" => {
                node.reject_unknown_props(&["precision", "denom"])?;
                let s = node
                    .first_str()
                    .ok_or("`format` expects `norm`, `fix`, `sci`, `eng`, `frac`, or `mixed`")?;
                let param = node
                    .prop_i32("precision")
                    .or_else(|| node.prop_i32("denom"))
                    .or_else(|| node.nth_i32(1));
                self.defaults.number_format = parse_number_format(s, param)?;
            }
            "base" => {
                node.reject_unknown_props(&[])?;
                let s = node
                    .first_str()
                    .ok_or("`base` expects `dec`, `hex`, `bin`, or `oct`")?;
                self.defaults.number_base = parse_base(s)?;
            }
            "thousands-sep" => {
                node.reject_unknown_props(&[])?;
                self.defaults.thousands_sep = node
                    .first_bool()
                    .ok_or("`thousands-sep` expects a boolean")?;
            }
            other => return Err(format!("unknown defaults option `{other}`")),
        }
        Ok(())
    }
}

fn validate_font_size(size: f64) -> Result<f64, String> {
    if !size.is_finite() || size <= 0.0 || size > 200.0 {
        return Err(format!("`font.size` must be between 0 and 200, got {size}"));
    }
    Ok(size)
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

fn parse_number_format(s: &str, param: Option<i32>) -> Result<NumberFormat, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "norm" | "normal" => Ok(NumberFormat::Normal),
        "sci" | "scientific" => Ok(NumberFormat::Scientific),
        "eng" | "engineering" => Ok(NumberFormat::Engineering),
        "fix" | "fixed" => {
            let dp = param.unwrap_or(2);
            if !(0..=15).contains(&dp) {
                return Err(format!("fixed precision must be 0..=15, got {dp}"));
            }
            Ok(NumberFormat::Fixed(dp as u32))
        }
        "frac" | "fraction" => {
            let d = param.unwrap_or(16);
            if !(2..=100_000).contains(&d) {
                return Err(format!("fraction denominator must be 2..=100000, got {d}"));
            }
            Ok(NumberFormat::Fraction(d as u32))
        }
        "mixed" => {
            let d = param.unwrap_or(16);
            if !(2..=100_000).contains(&d) {
                return Err(format!(
                    "mixed fraction denominator must be 2..=100000, got {d}"
                ));
            }
            Ok(NumberFormat::Mixed(d as u32))
        }
        "rat" | "rational" => Ok(NumberFormat::Rational),
        "mrat" | "mixed-rational" | "mixed_rational" => Ok(NumberFormat::MixedRational),
        _ => Err(format!(
            "invalid number format `{s}` (expected `norm`, `fix`, `sci`, `eng`, `frac`, `mixed`, `rat`, or `mrat`)"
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
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("fullstack"));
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
        assert!(Config::parse_kdl(r#"window widht=500"#).is_err());
        assert!(Config::parse_kdl(r#"font size=-5"#).is_err());
        assert!(Config::parse_kdl(r#"font size=0"#).is_err());
        assert!(Config::parse_kdl(r#"window width=420.5"#).is_err());
        assert!(Config::parse_kdl(r#"macro "sin" "1 +""#).is_err());
        assert!(Config::parse_kdl(r#"macro "km" "1 +""#).is_err());
        assert!(Config::parse_kdl(r#"macro "bad" "[1 +""#).is_err());
    }

    #[test]
    fn parses_config_macros_both_forms() {
        let kdl = r#"
            macro "par" "inv swap inv + inv"
            macros {
                c2f "degC * degF to"
                dbl "2 *"
            }
        "#;
        let cfg = Config::parse_kdl(kdl).unwrap();
        assert_eq!(
            cfg.macros.get("par").map(String::as_str),
            Some("inv swap inv + inv")
        );
        assert_eq!(
            cfg.macros.get("c2f").map(String::as_str),
            Some("degC * degF to")
        );
        assert_eq!(cfg.macros.get("dbl").map(String::as_str), Some("2 *"));
    }

    #[test]
    fn parses_fraction_and_mixed_formats() {
        let cfg = Config::parse_kdl(r#"defaults { format "mixed" denom=16 }"#).unwrap();
        assert_eq!(cfg.defaults.number_format, NumberFormat::Mixed(16));

        let cfg = Config::parse_kdl(r#"defaults { format "frac" 64 }"#).unwrap();
        assert_eq!(cfg.defaults.number_format, NumberFormat::Fraction(64));

        let cfg = Config::parse_kdl(r#"defaults { format "rat" }"#).unwrap();
        assert_eq!(cfg.defaults.number_format, NumberFormat::Rational);

        let cfg = Config::parse_kdl(r#"defaults { format "mrat" }"#).unwrap();
        assert_eq!(cfg.defaults.number_format, NumberFormat::MixedRational);

        assert!(Config::parse_kdl(r#"defaults { format "frac" denom=1 }"#).is_err());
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
