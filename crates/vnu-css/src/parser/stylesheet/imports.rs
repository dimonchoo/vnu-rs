//! `@charset`, `@import` and `@namespace`.

use super::{is_at_rule_start, is_ident};
use crate::atrules::AtRuleMedia;
use crate::lexer::kind;
use crate::parser::{PErr, PResult, Parser};

/// The protocols `java.net.URL` has a handler for.
const KNOWN_PROTOCOLS: [&str; 8] = [
    "file", "ftp", "http", "https", "jar", "jmod", "jrt", "mailto",
];

/// The `MalformedURLException` message of `new URL(base, spec)` with a
/// `file:` base, `None` when the URL is fine.
fn malformed_url(spec: &str) -> Option<String> {
    let mut s = spec.trim_matches(|c: char| c <= ' ');
    if s.len() >= 4 && s[..4].eq_ignore_ascii_case("url:") {
        s = &s[4..];
    }
    if s.starts_with('#') {
        return None;
    }
    let colon = s.find(':')?;
    let scheme = &s[..colon];
    if s[..colon].contains('/') {
        return None;
    }
    let mut chars = scheme.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic()
        || !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    {
        return None;
    }
    let scheme = scheme.to_ascii_lowercase();
    if !KNOWN_PROTOCOLS.contains(&scheme.as_str()) {
        return Some(format!("unknown protocol: {scheme}"));
    }
    if scheme == "jar" && !s.contains("!/") {
        return Some("no !/ in spec".to_string());
    }
    None
}

impl Parser {
    /// `charset()`; its `catch (Exception e)` reports everything but a
    /// `TokenMgrError`.
    pub(super) fn charset(&mut self) -> PResult<()> {
        match self.charset_body() {
            Err(PErr::TokenMgr(m)) => Err(PErr::TokenMgr(m)),
            Err(e) => {
                self.add_error(e);
                Ok(())
            }
            Ok(()) => Ok(()),
        }
    }

    fn charset_body(&mut self) -> PResult<()> {
        let charset = self.consume(kind::CHARSET_SYM)?;
        let mut nb_s = 0;
        let mut space1 = None;
        while self.ntk()? == kind::S {
            space1 = Some(self.consume(kind::S)?);
            nb_s += 1;
        }
        let n = self.consume(kind::STRING)?;
        let mut space2 = None;
        while self.ntk()? == kind::S {
            space2 = Some(self.consume(kind::S)?);
        }
        let semicolon = self.consume(kind::SEMICOLON)?;
        if self.charset_declared && !self.reinited {
            return Err(Parser::parse_msg("parser.charset"));
        }
        let t = &self.slots[charset].tok;
        if t.begin_line != 1 || t.begin_column != 1 {
            return Err(Parser::parse_msg("parser.charset"));
        }
        let special = nb_s != 1
            || self.image(charset) != "@charset"
            || space1.is_none_or(|s| self.image(s) != " " || self.has_special(s))
            || space2.is_some_and(|s| !self.image(s).is_empty())
            || self.has_special(n)
            || self.has_special(semicolon)
            || !self.image(n).starts_with('"');
        if special {
            return Err(Parser::parse_msg("parser.charsetspecial"));
        }
        if !self.charset_declared {
            self.charset_declared = true;
        } else {
            self.reinited = false;
        }
        Ok(())
    }

    pub(super) fn after_import_declaration(&mut self) -> PResult<()> {
        loop {
            if self.jj2(1, Parser::jj_3_1)? {
                self.rule_set()?;
            } else if is_at_rule_start(self.ntk()?) {
                self.nested_at_rules()?;
            } else {
                let ret = self.skip_statement()?;
                let Some(ret) = ret.filter(|r| !r.is_empty()) else {
                    return Ok(());
                };
                if ret.starts_with("@charset") {
                    self.add_error(Parser::parse_msg("parser.charset"));
                } else if ret.starts_with("@import") {
                    self.add_error(Parser::parse_msg("parser.import_not_allowed"));
                } else if !ret.starts_with("/*") {
                    self.add_error(Parser::parse_msg("generator.unrecognize"));
                } else {
                    // An unterminated comment: read until the end.
                    let mut t = self.get_token(0)?;
                    while self.kind(t) != kind::EOF {
                        t = self.get_next_token()?;
                    }
                }
            }
            self.ignore_statement()?;
        }
    }

    pub(super) fn namespace_declaration(&mut self) -> PResult<()> {
        self.consume(kind::NAMESPACE_SYM)?;
        self.s_star()?;
        let mut prefix = None;
        if is_ident(self.ntk()?) {
            let n = self.ident()?;
            prefix = Some(self.convert_ident(self.image(n))?);
            self.s_star()?;
        }
        match self.ntk()? {
            kind::STRING => {
                self.consume(kind::STRING)?;
            }
            kind::URL => {
                let v = self.consume(kind::URL)?;
                let mut url = crate::values::CssURL::new();
                let image = self.image(v).to_string();
                url.set(&image, &self.ac, Some(&self.ac.fake_url.clone()))?;
            }
            _ => return self.fail(),
        }
        self.s_star()?;
        self.consume(kind::SEMICOLON)?;
        self.s_star()?;
        self.namespaces.push(prefix.unwrap_or_default());
        Ok(())
    }

    pub(super) fn import_declaration(&mut self) -> PResult<()> {
        match self.import_body() {
            Err(e) if e.is_parse() => self.recover(e),
            r => r,
        }
    }

    fn import_body(&mut self) -> PResult<()> {
        let mut media = AtRuleMedia::new();
        self.consume(kind::IMPORT_SYM)?;
        self.s_star()?;
        let import_file = match self.ntk()? {
            kind::STRING => {
                let n = self.consume(kind::STRING)?;
                let image: Vec<char> = self.image(n).chars().collect();
                image[1..image.len() - 1].iter().collect::<String>()
            }
            kind::URL => {
                let n = self.consume(kind::URL)?;
                let mut url = crate::values::CssURL::new();
                let image = self.image(n).to_string();
                url.set(&image, &self.ac, Some(&self.ac.fake_url.clone()))?;
                let mut f = url.get().to_string();
                if f.starts_with(['"', '\'']) {
                    let c: Vec<char> = f.chars().collect();
                    f = c[1..c.len() - 1].iter().collect();
                }
                f
            }
            _ => return self.fail(),
        };
        self.s_star()?;
        match self.ntk()? {
            kind::LAYER => {
                self.consume(kind::LAYER)?;
                self.s_star()?;
            }
            kind::FUNCTIONLAYER => {
                self.consume(kind::FUNCTIONLAYER)?;
                self.s_star()?;
                let n = self.consume(kind::IDENT)?;
                let image = self.image(n).to_string();
                self.convert_ident(&image)?;
                while self.ntk()? == kind::DOT {
                    self.consume(kind::DOT)?;
                    let n = self.consume(kind::IDENT)?;
                    let image = self.image(n).to_string();
                    self.convert_ident(&image)?;
                }
                self.s_star()?;
                self.consume(kind::RPAREN)?;
                self.s_star()?;
            }
            _ => {}
        }
        if matches!(
            self.ntk()?,
            kind::ONLY | kind::NOT | kind::IDENT | kind::LPAREN
        ) {
            self.mediaquerylist(&mut media)?;
        }
        self.consume(kind::SEMICOLON)?;
        self.s_star()?;
        // `handleImport`: only the URL resolution can fail.
        if let Some(m) = malformed_url(&import_file) {
            self.add_direct_error(Some(m));
        }
        Ok(())
    }
}
