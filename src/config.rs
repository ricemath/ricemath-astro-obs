//! Config text for the settings: a small subset of YAML 1.2 and the `.env` form.
//!
//! The core has no file access and does not read the environment. It parses text that the caller
//! gives it, and allocates nothing. The packages of the other languages read the file and the
//! environment and call these functions, so that all languages accept the same text.
//!
//! The grammar is the one in `docs/pages/settings.md`; the parser is written from that grammar
//! and no YAML library source was read. Citations: none (a design of this library).
//!
//! # Examples
//!
//! ```
//! use ricemath_astro_obs::settings::Settings;
//! let mut s = Settings::DEFAULT;
//! let n = s.apply_yaml("astroobs:\n  velocity_convention: radio  # a choice\n").unwrap();
//! assert_eq!(n, 1);
//! let bad = s.apply_yaml("astroobs:\n  no_such_key: 1\n").unwrap_err();
//! assert_eq!((bad.line, bad.start, bad.end), (2, 12, 23));
//! ```

use core::fmt;

use crate::settings::Settings;

/// The kind of a config error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigErrorKind {
    /// A key that this library does not have.
    UnknownKey,
    /// A name that the set field does not have.
    UnknownSet,
    /// A value that is not a finite number.
    BadNumber,
    /// A value outside the range of its key.
    OutOfRange,
    /// A standard deviation below 0.
    NegativeStdDev,
    /// Text that the grammar does not accept.
    BadSyntax,
    /// A block with more than two levels below the section name.
    TooDeep,
    /// A key that occurs two times.
    DuplicateKey,
    /// The section `astroobs` occurs two times.
    DuplicateSection,
    /// Correct YAML that is outside the subset (a list, an anchor).
    NotSupported,
}

impl ConfigErrorKind {
    /// The text of the kind.
    ///
    /// # Usage
    ///
    /// Call it on a kind to show the text of an error.
    ///
    /// # See also
    ///
    /// [`ConfigError`]: the error that holds the kind.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::config::ConfigErrorKind;
    /// assert_eq!(ConfigErrorKind::UnknownKey.text(), "unknown key");
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#configerrorkindtext` (kind: definition).
    /// - No source text was read for this function.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::UnknownKey => "unknown key",
            Self::UnknownSet => "unknown set name",
            Self::BadNumber => "not a finite number",
            Self::OutOfRange => "value outside its range",
            Self::NegativeStdDev => "negative standard deviation",
            Self::BadSyntax => "bad syntax",
            Self::TooDeep => "more than two levels below the section name",
            Self::DuplicateKey => "key occurs two times",
            Self::DuplicateSection => "section occurs two times",
            Self::NotSupported => "YAML outside the supported subset",
        }
    }
}

/// An error of config text: the kind, the line (first line 1; 0 for a call of `set`) and the byte
/// range of the key or value that is wrong (0 and 0 for a call of `set`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigError {
    /// What is wrong.
    pub kind: ConfigErrorKind,
    /// The line number, first line 1; 0 for a call of `set`.
    pub line: u32,
    /// Start byte of the key or value in the text.
    pub start: u32,
    /// End byte (excluded) of the key or value in the text.
    pub end: u32,
}

impl ConfigError {
    pub(crate) const fn call(kind: ConfigErrorKind) -> Self {
        Self {
            kind,
            line: 0,
            start: 0,
            end: 0,
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind.text())
    }
}

const PREFIX: &str = "RICEMATH_ASTROOBS_";
const SECTION: &str = "astroobs";

fn u(x: usize) -> u32 {
    u32::try_from(x).unwrap_or(u32::MAX)
}

fn off(outer: &str, inner: &str) -> usize {
    inner.as_ptr().addr().wrapping_sub(outer.as_ptr().addr())
}

/// A key on the stack.
#[derive(Clone, Copy)]
struct KeyBuf {
    buf: [u8; 64],
    len: usize,
}

impl KeyBuf {
    const fn new() -> Self {
        Self {
            buf: [0; 64],
            len: 0,
        }
    }

    fn push_str(&mut self, s: &str) -> bool {
        for b in s.bytes() {
            let Some(slot) = self.buf.get_mut(self.len) else {
                return false;
            };
            *slot = b;
            self.len += 1;
        }
        true
    }

    fn as_str(&self) -> &str {
        self.buf
            .get(..self.len)
            .and_then(|b| core::str::from_utf8(b).ok())
            .unwrap_or("")
    }
}

#[derive(Clone, Copy)]
struct Entry<'a> {
    key: KeyBuf,
    value: &'a str,
    line: u32,
    key_range: (u32, u32),
    value_range: (u32, u32),
    set_line: bool,
}

const fn err(kind: ConfigErrorKind, line: u32, range: (u32, u32)) -> ConfigError {
    ConfigError {
        kind,
        line,
        start: range.0,
        end: range.1,
    }
}

/// Cuts a comment (`#` at the start or after a space, outside quotes) and the trailing spaces.
fn strip_comment(s: &str) -> &str {
    let bytes = s.as_bytes();
    let mut quote: Option<u8> = None;
    let mut prev = b' ';
    let mut cut = bytes.len();
    for (i, &b) in bytes.iter().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            None if (b == b'\'' || b == b'"') && (prev == b' ' || prev == b':') => quote = Some(b),
            None if b == b'#' && prev == b' ' => {
                cut = i;
                break;
            }
            _ => {}
        }
        prev = b;
    }
    s.get(..cut).unwrap_or(s).trim_end_matches([' ', '\t'])
}

/// Checks and unquotes a value. The `NotSupported` forms are tested first.
fn parse_value(v: &str) -> Result<&str, ConfigErrorKind> {
    let Some(first) = v.chars().next() else {
        return Err(ConfigErrorKind::BadSyntax);
    };
    if matches!(
        first,
        '[' | '{' | '&' | '*' | '!' | '|' | '>' | '%' | '@' | '`'
    ) || v == "-"
    {
        return Err(ConfigErrorKind::NotSupported);
    }
    if v.starts_with("- ") {
        return Err(ConfigErrorKind::NotSupported);
    }
    if first == '\'' || first == '"' {
        let inner = v
            .strip_prefix(first)
            .and_then(|r| r.strip_suffix(first))
            .ok_or(ConfigErrorKind::BadSyntax)?;
        return if inner.contains(first) {
            Err(ConfigErrorKind::BadSyntax)
        } else {
            Ok(inner)
        };
    }
    // A text with a `/` may be a fraction `p/q`; the number parser refuses a bad one as BadNumber.
    let fraction_text = v.contains('/');
    if v.bytes().all(|b| {
        b.is_ascii_alphanumeric()
            || matches!(b, b'_' | b'.' | b'+' | b'-' | b'/')
            || (fraction_text && matches!(b, b' ' | b'\t'))
    }) {
        Ok(v)
    } else {
        Err(ConfigErrorKind::BadSyntax)
    }
}

/// A key with a character that a key cannot have: a flow, anchor or tag form, or bad syntax.
fn bad_key_kind(key: &str) -> ConfigErrorKind {
    if key.starts_with(['[', '{', '?', '&', '*', '!']) {
        ConfigErrorKind::NotSupported
    } else {
        ConfigErrorKind::BadSyntax
    }
}

fn valid_key(k: &str) -> bool {
    !k.is_empty()
        && k.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Outside,
    Mine,
    Other,
}

#[derive(Clone, Copy)]
struct Block {
    name: KeyBuf,
    header_line: u32,
    header_range: (u32, u32),
    indent: Option<usize>,
    members: usize,
    deeper_from: Option<(u32, (u32, u32))>,
}

/// Where a line is: its number, its indent and the byte ranges of its key and of the whole line.
struct Where {
    no: u32,
    indent: usize,
    key_range: (u32, u32),
    line_range: (u32, u32),
}

#[derive(Clone)]
struct YamlIter<'a> {
    text: &'a str,
    pos: usize,
    line_no: u32,
    started: bool,
    part: Part,
    seen_section: bool,
    sec_indent: Option<usize>,
    block: Option<Block>,
    done: bool,
}

impl<'a> YamlIter<'a> {
    const fn new(text: &'a str) -> Self {
        Self {
            text,
            pos: 0,
            line_no: 0,
            started: false,
            part: Part::Outside,
            seen_section: false,
            sec_indent: None,
            block: None,
            done: false,
        }
    }

    fn next_line(&mut self) -> Option<(&'a str, usize, u32)> {
        let rest = self.text.get(self.pos..)?;
        if rest.is_empty() {
            return None;
        }
        let (line, adv) = rest.find('\n').map_or((rest, rest.len()), |i| {
            (rest.get(..i).unwrap_or(rest), i + 1)
        });
        let start = self.pos;
        self.pos += adv;
        self.line_no += 1;
        Some((line.strip_suffix('\r').unwrap_or(line), start, self.line_no))
    }

    /// The error of a block that has a header and no member.
    fn close_block(&mut self) -> Option<ConfigError> {
        let b = self.block.take()?;
        (b.members == 0).then(|| err(ConfigErrorKind::BadSyntax, b.header_line, b.header_range))
    }

    fn fail(&mut self, e: ConfigError) -> Result<Entry<'a>, ConfigError> {
        self.done = true;
        Err(e)
    }

    /// A line at indent 0: the start of a section, or of a section that this library ignores.
    fn top_line(
        &mut self,
        body: &str,
        body_start: usize,
        no: u32,
        split: Option<usize>,
    ) -> Result<(), ConfigError> {
        let line_range = (u(body_start), u(body_start + body.len()));
        if let Some(e) = self.close_block() {
            return Err(e);
        }
        let Some(at) = split else {
            return Err(err(ConfigErrorKind::BadSyntax, no, line_range));
        };
        let name = body.get(..at).unwrap_or("").trim_end();
        if name != SECTION {
            self.part = Part::Other;
            return Ok(());
        }
        if self.seen_section {
            let range = (u(body_start), u(body_start + name.len()));
            return Err(err(ConfigErrorKind::DuplicateSection, no, range));
        }
        if !body.get(at + 1..).unwrap_or("").trim().is_empty() {
            return Err(err(ConfigErrorKind::BadSyntax, no, line_range));
        }
        self.seen_section = true;
        self.part = Part::Mine;
        self.sec_indent = None;
        Ok(())
    }

    /// The full key of a `key: value` line of the section, and whether it is a `set:` line.
    /// `None` for the header of a block (the line `key:`).
    fn member_target(
        &mut self,
        key: &str,
        value: &str,
        at: &Where,
    ) -> Result<Option<(KeyBuf, bool)>, ConfigError> {
        let (no, indent) = (at.no, at.indent);
        let sec_indent = *self.sec_indent.get_or_insert(indent);
        // A line after the header of a block member: the deeper level.
        if let Some(b) = self.block.as_ref() {
            if let Some((hl, hr)) = b.deeper_from {
                return Err(if indent > b.indent.unwrap_or(usize::MAX) {
                    err(ConfigErrorKind::TooDeep, no, at.key_range)
                } else {
                    err(ConfigErrorKind::BadSyntax, hl, hr)
                });
            }
        }
        if indent < sec_indent {
            return Err(err(ConfigErrorKind::BadSyntax, no, at.line_range));
        }
        let mut full = KeyBuf::new();
        let too_long = err(ConfigErrorKind::UnknownKey, no, at.key_range);
        if indent == sec_indent {
            if let Some(e) = self.close_block() {
                return Err(e);
            }
            if value.is_empty() {
                let mut name = KeyBuf::new();
                if !name.push_str(key) {
                    return Err(too_long);
                }
                self.block = Some(Block {
                    name,
                    header_line: no,
                    header_range: at.key_range,
                    indent: None,
                    members: 0,
                    deeper_from: None,
                });
                return Ok(None);
            }
            return if full.push_str(key) {
                Ok(Some((full, false)))
            } else {
                Err(too_long)
            };
        }
        let Some(b) = self.block.as_mut() else {
            return Err(err(ConfigErrorKind::BadSyntax, no, at.line_range));
        };
        let b_indent = *b.indent.get_or_insert(indent);
        if indent > b_indent {
            return Err(err(ConfigErrorKind::TooDeep, no, at.key_range));
        }
        if indent < b_indent {
            return Err(err(ConfigErrorKind::BadSyntax, no, at.line_range));
        }
        if value.is_empty() {
            b.deeper_from = Some((no, at.key_range));
            return Ok(None);
        }
        b.members += 1;
        let set_line = key == "set";
        let ok = full.push_str(b.name.as_str())
            && (set_line || (full.push_str(".") && full.push_str(key)));
        if ok {
            Ok(Some((full, set_line)))
        } else {
            Err(too_long)
        }
    }

    fn step(&mut self) -> Option<Result<Entry<'a>, ConfigError>> {
        loop {
            let Some((raw, start, no)) = self.next_line() else {
                self.done = true;
                return self.close_block().map(Err);
            };
            let indent = raw.bytes().take_while(|&b| b == b' ' || b == b'\t').count();
            let lead = raw.get(..indent).unwrap_or("");
            let body_full = raw.get(indent..).unwrap_or("");
            if lead.contains('\t') {
                return Some(self.fail(err(
                    ConfigErrorKind::BadSyntax,
                    no,
                    (u(start), u(start + indent)),
                )));
            }
            let body = strip_comment(body_full);
            if body.is_empty() {
                continue;
            }
            if indent == 0 && body == "---" {
                if self.started {
                    return Some(self.fail(err(
                        ConfigErrorKind::BadSyntax,
                        no,
                        (u(start), u(start + 3)),
                    )));
                }
                self.started = true;
                continue;
            }
            self.started = true;
            let body_start = start + indent;
            let line_range = (u(body_start), u(body_start + body.len()));
            // The split of `key: value`.
            let split = body
                .find(": ")
                .or_else(|| body.strip_suffix(':').map(str::len));
            if indent == 0 {
                if let Err(e) = self.top_line(body, body_start, no, split) {
                    return Some(self.fail(e));
                }
                continue;
            }
            match self.part {
                Part::Outside => {
                    return Some(self.fail(err(ConfigErrorKind::BadSyntax, no, line_range)));
                }
                Part::Other => continue,
                Part::Mine => {}
            }
            if body == "-" || body.starts_with("- ") {
                return Some(self.fail(err(ConfigErrorKind::NotSupported, no, line_range)));
            }
            let Some(at) = split else {
                return Some(self.fail(err(ConfigErrorKind::BadSyntax, no, line_range)));
            };
            let key = body.get(..at).unwrap_or("").trim_end();
            let value = body.get(at + 1..).unwrap_or("").trim_start();
            let key_range = (u(body_start), u(body_start + key.len()));
            if !valid_key(key) {
                return Some(self.fail(err(bad_key_kind(key), no, key_range)));
            }
            let at_line = Where {
                no,
                indent,
                key_range,
                line_range,
            };
            let (full, set_line) = match self.member_target(key, value, &at_line) {
                Ok(Some(t)) => t,
                Ok(None) => continue,
                Err(e) => return Some(self.fail(e)),
            };
            let value_at = body_start + off(body, value);
            return Some(
                match Self::make_entry(value, value_at, &at_line, full, set_line) {
                    Ok(e) => Ok(e),
                    Err(e) => self.fail(e),
                },
            );
        }
    }

    fn make_entry(
        value: &'a str,
        value_at: usize,
        at: &Where,
        key: KeyBuf,
        set_line: bool,
    ) -> Result<Entry<'a>, ConfigError> {
        let unquoted = parse_value(value)
            .map_err(|kind| err(kind, at.no, (u(value_at), u(value_at + value.len()))))?;
        let vs = value_at + off(value, unquoted);
        Ok(Entry {
            key,
            value: unquoted,
            line: at.no,
            key_range: at.key_range,
            value_range: (u(vs), u(vs + unquoted.len())),
            set_line,
        })
    }
}

impl<'a> Iterator for YamlIter<'a> {
    type Item = Result<Entry<'a>, ConfigError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        self.step()
    }
}

#[derive(Clone)]
struct EnvIter<'a> {
    text: &'a str,
    pos: usize,
    line_no: u32,
    done: bool,
}

/// The key of an environment name (the part after the prefix): lower case, `__` is a dot.
fn env_key(rest: &str) -> Option<KeyBuf> {
    let mut k = KeyBuf::new();
    let mut chars = rest.chars().peekable();
    let mut one = [0_u8; 4];
    while let Some(c) = chars.next() {
        if !c.is_ascii() {
            return None;
        }
        let out = if c == '_' && chars.peek() == Some(&'_') {
            chars.next();
            '.'
        } else {
            c.to_ascii_lowercase()
        };
        if !k.push_str(out.encode_utf8(&mut one)) {
            return None;
        }
    }
    Some(k)
}

fn env_entry<'a>(
    name: &'a str,
    value: &'a str,
    line: u32,
    name_off: usize,
    value_off: usize,
) -> Result<Entry<'a>, ConfigError> {
    let rest = name.strip_prefix(PREFIX).unwrap_or("");
    let key_start = name_off + PREFIX.len();
    let key_range = (u(key_start), u(name_off + name.len()));
    let Some(key) = env_key(rest) else {
        return Err(err(ConfigErrorKind::UnknownKey, line, key_range));
    };
    let (value, value_off) = match value.chars().next() {
        Some(q @ ('"' | '\'')) if value.len() >= 2 && value.ends_with(q) => (
            value.get(1..value.len() - 1).unwrap_or(value),
            value_off + 1,
        ),
        _ => (value, value_off),
    };
    Ok(Entry {
        key,
        value,
        line,
        key_range,
        value_range: (u(value_off), u(value_off + value.len())),
        set_line: false,
    })
}

impl<'a> Iterator for EnvIter<'a> {
    type Item = Result<Entry<'a>, ConfigError>;

    fn next(&mut self) -> Option<Self::Item> {
        while !self.done {
            let rest = self.text.get(self.pos..).filter(|r| !r.is_empty())?;
            let (line, adv) = rest.find('\n').map_or((rest, rest.len()), |i| {
                (rest.get(..i).unwrap_or(rest), i + 1)
            });
            let start = self.pos;
            self.pos += adv;
            self.line_no += 1;
            let line = line.strip_suffix('\r').unwrap_or(line);
            let mut body = line.trim();
            if body.is_empty() || body.starts_with('#') {
                continue;
            }
            if let Some(r) = body.strip_prefix("export ") {
                body = r.trim_start();
            }
            if !body.starts_with(PREFIX) {
                continue;
            }
            let body_off = start + off(line, body);
            let Some(eq) = body.find('=') else {
                self.done = true;
                return Some(Err(err(
                    ConfigErrorKind::BadSyntax,
                    self.line_no,
                    (u(body_off), u(body_off + body.len())),
                )));
            };
            let name = body.get(..eq).unwrap_or("").trim_end();
            let raw_value = body.get(eq + 1..).unwrap_or("");
            let value = raw_value.trim();
            let value_off = body_off + eq + 1 + off(raw_value, value);
            let e = env_entry(name, value, self.line_no, body_off, value_off);
            if e.is_err() {
                self.done = true;
            }
            return Some(e);
        }
        None
    }
}

/// The digits of a fraction part: at least one digit, at most 2^53.
fn fraction_digits(s: &str) -> Option<u64> {
    if s.is_empty() {
        return None;
    }
    let mut acc: u64 = 0;
    for b in s.bytes() {
        if !b.is_ascii_digit() {
            return None;
        }
        acc = acc * 10 + u64::from(b - b'0');
        if acc > (1 << 53) {
            return None;
        }
    }
    Some(acc)
}

/// The fraction form `p/q`: an optional sign, digits, `/`, digits; no space.
fn parse_fraction(s: &str) -> Result<f64, ConfigErrorKind> {
    let (negative, rest) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let (p, q) = rest.split_once('/').ok_or(ConfigErrorKind::BadNumber)?;
    let p = fraction_digits(p).ok_or(ConfigErrorKind::BadNumber)?;
    let q = fraction_digits(q).ok_or(ConfigErrorKind::BadNumber)?;
    crate::settings::fraction_parts(negative, p, q).ok_or(ConfigErrorKind::BadNumber)
}

fn parse_number(s: &str) -> Result<f64, ConfigErrorKind> {
    if s.contains('/') {
        return parse_fraction(s);
    }
    match s.parse::<f64>() {
        Ok(v) if v.is_finite() => Ok(v),
        _ => Err(ConfigErrorKind::BadNumber),
    }
}

/// The range of an error: the key for a key error, the value for a value error.
fn located(e: &Entry<'_>, kind: ConfigErrorKind) -> ConfigError {
    let range = match kind {
        ConfigErrorKind::UnknownKey | ConfigErrorKind::DuplicateKey => e.key_range,
        _ => e.value_range,
    };
    err(kind, e.line, range)
}

impl Settings {
    fn apply_entries<'a, I>(&mut self, entries: &I) -> Result<usize, ConfigError>
    where
        I: Iterator<Item = Result<Entry<'a>, ConfigError>> + Clone,
    {
        let mut count = 0;
        for (i, e) in entries.clone().enumerate() {
            let e = e?;
            for p in entries.clone().take(i).flatten() {
                if p.key.as_str() == e.key.as_str() {
                    return Err(located(&e, ConfigErrorKind::DuplicateKey));
                }
            }
            if e.set_line && !Self::is_set_key(e.key.as_str()) {
                return Err(located(&e, ConfigErrorKind::UnknownKey));
            }
            count += 1;
        }
        let mut t = *self;
        for phase in 0..3_u8 {
            for e in entries.clone() {
                let e = e?;
                let key = e.key.as_str();
                let r = match phase {
                    0 if Self::is_set_key(key) => t.set_named_kind(key, e.value),
                    1 if !Self::is_set_key(key) && !key.ends_with("_sd") => {
                        parse_number(e.value).and_then(|v| t.set_num_kind(key, v))
                    }
                    2 if !Self::is_set_key(key) && key.ends_with("_sd") => {
                        parse_number(e.value).and_then(|v| t.set_num_kind(key, v))
                    }
                    _ => Ok(()),
                };
                r.map_err(|kind| located(&e, kind))?;
            }
        }
        *self = t;
        Ok(count)
    }

    /// Applies `.yml` text: the lines of the section `astroobs`.
    ///
    /// The accepted text is a small subset of YAML 1.2; see `docs/pages/settings.md`. Returns the
    /// number of `key: value` lines that it applied. A named set is selected first, the numbers
    /// next, and the `_sd` lines last, in any order of the lines in the text. A number without a
    /// `_sd` line gets the standard deviation 0.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] with the kind, the line and the byte range of the key or value; the
    /// settings do not change.
    ///
    /// # Usage
    ///
    /// Pass the text of a `.yml` file; the result is the number of lines applied.
    ///
    /// # See also
    ///
    /// [`Settings::from_yaml`]: the defaults, then this.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert_eq!(s.apply_yaml("astroobs:\n  st_zero_point: 21.2\n"), Ok(1));
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#settingsapply_yaml` (kind: definition).
    /// - No source text was read for this function.
    pub fn apply_yaml(&mut self, text: &str) -> Result<usize, ConfigError> {
        self.apply_entries(&YamlIter::new(text))
    }

    /// Applies the text of a `.env` file: the lines `RICEMATH_ASTROOBS_<KEY>=value`.
    ///
    /// A line whose name does not start with `RICEMATH_ASTROOBS_` is ignored. Returns the number of
    /// lines that it applied.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`]; the settings do not change.
    ///
    /// # Usage
    ///
    /// Pass the text of a `.env` file.
    ///
    /// # See also
    ///
    /// [`Settings::apply_env_var`]: one variable.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert_eq!(s.apply_env_text("RICEMATH_ASTROOBS_ST_ZERO_POINT=21.2\n"), Ok(1));
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#settingsapply_env_text` (kind: definition).
    /// - No source text was read for this function.
    pub fn apply_env_text(&mut self, text: &str) -> Result<usize, ConfigError> {
        self.apply_entries(&EnvIter {
            text,
            pos: 0,
            line_no: 0,
            done: false,
        })
    }

    /// Applies one environment variable. Returns `false` when the name is not for this library.
    /// The ranges of an error are in `name` (key) and in `value`; the line is 0.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`]; the settings do not change.
    ///
    /// # Usage
    ///
    /// Pass the name and the value of one environment variable.
    ///
    /// # See also
    ///
    /// [`Settings::apply_env_text`]: a `.env` text.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert_eq!(s.apply_env_var("HOME", "x"), Ok(false));
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#settingsapply_env_var` (kind: definition).
    /// - No source text was read for this function.
    pub fn apply_env_var(&mut self, name: &str, value: &str) -> Result<bool, ConfigError> {
        if !name.starts_with(PREFIX) {
            return Ok(false);
        }
        let e = env_entry(name, value, 0, 0, 0)?;
        self.apply_entries(&core::iter::once(Ok(e)))?;
        Ok(true)
    }

    /// The defaults, then [`Settings::apply_yaml`].
    ///
    /// # Errors
    ///
    /// As [`Settings::apply_yaml`].
    ///
    /// # Usage
    ///
    /// Pass the text of a `.yml` file; the result starts from the defaults.
    ///
    /// # See also
    ///
    /// [`Settings::apply_yaml`]: applies to settings that exist.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_astro_obs::settings::Settings;
    /// assert_eq!(Settings::from_yaml("").unwrap(), Settings::DEFAULT);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#settingsfrom_yaml` (kind: definition).
    /// - No source text was read for this function.
    pub fn from_yaml(text: &str) -> Result<Self, ConfigError> {
        let mut s = Self::DEFAULT;
        s.apply_yaml(text)?;
        Ok(s)
    }
}
