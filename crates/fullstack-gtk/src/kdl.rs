//! Minimal, self-contained KDL v1/v2 parser for configuration documents.

#[derive(Debug, Clone, PartialEq)]
pub enum KdlValue {
    Str(String),
    Num(f64),
    Bool(bool),
    Null,
}

#[derive(Debug, Clone)]
pub struct KdlNode {
    pub name: String,
    pub args: Vec<KdlValue>,
    pub props: Vec<(String, KdlValue)>,
    pub children: Vec<KdlNode>,
}

impl KdlNode {
    pub fn first_str(&self) -> Option<&str> {
        self.nth_str(0)
    }

    pub fn nth_str(&self, idx: usize) -> Option<&str> {
        match self.args.get(idx)? {
            KdlValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn first_bool(&self) -> Option<bool> {
        match self.args.first()? {
            KdlValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn first_f64(&self) -> Option<f64> {
        match self.args.first()? {
            KdlValue::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn first_i32(&self) -> Option<i32> {
        self.nth_i32(0)
    }

    pub fn nth_i32(&self, idx: usize) -> Option<i32> {
        match self.args.get(idx)? {
            KdlValue::Num(n) => f64_to_exact_i32(*n),
            _ => None,
        }
    }

    pub fn prop(&self, key: &str) -> Option<&KdlValue> {
        self.props
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn prop_str(&self, key: &str) -> Option<&str> {
        match self.prop(key)? {
            KdlValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn prop_bool(&self, key: &str) -> Option<bool> {
        match self.prop(key)? {
            KdlValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn prop_f64(&self, key: &str) -> Option<f64> {
        match self.prop(key)? {
            KdlValue::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn prop_i32(&self, key: &str) -> Option<i32> {
        match self.prop(key)? {
            KdlValue::Num(n) => f64_to_exact_i32(*n),
            _ => None,
        }
    }

    pub fn reject_unknown_props(&self, allowed: &[&str]) -> Result<(), String> {
        for (key, _) in &self.props {
            if !allowed.contains(&key.as_str()) {
                return Err(format!("unknown `{}` property `{key}`", self.name));
            }
        }
        Ok(())
    }
}

fn f64_to_exact_i32(n: f64) -> Option<i32> {
    if n.is_finite() && n.fract() == 0.0 && n >= f64::from(i32::MIN) && n <= f64::from(i32::MAX) {
        Some(n as i32)
    } else {
        None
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
        if let Ok(key) = self.parse_ident_or_string()
            && self.peek() == Some(b'=')
        {
            self.pos += 1;
            let val = self.parse_value()?;
            return Ok(ArgOrProp::Prop(key, val));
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
                if let Ok(n) = cleaned.parse::<f64>()
                    && n.is_finite()
                {
                    return Ok(KdlValue::Num(n));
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

pub fn parse_nodes(src: &str) -> Result<Vec<KdlNode>, String> {
    let mut parser = KdlParser::new(src);
    parser.parse_nodes(false)
}
