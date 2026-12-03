//! The selector productions of `CssParser.jj`: `selector_list`,
//! `complex_selector`, `compound_selector` and the simple selectors, with
//! `combinator`, `anplusb` and `property`.

use super::depth;
use super::skip::hex_escape_first;
use super::stylesheet::is_ident;
use super::{PErr, PResult, Parser};
use crate::lexer::kind;
use crate::selectors::{AttributeMatch, AttributeSelector, Combinator, CssSelectors, Selector};
use crate::values::{CssANPlusB, CssExpression, CssIdent};

/// The kinds a `subclass_selector` starts with.
fn is_subclass_start(k: u16) -> bool {
    matches!(
        k,
        kind::HASHIDENT
            | kind::HASH
            | kind::DOT
            | kind::LBRACKET
            | kind::COLON
            | kind::AMPERSAND
            | kind::RELFONTLENGTH
            | kind::RELVIEWLENGTH
            | kind::ABSOLUTLENGTH
            | kind::ANGLE
            | kind::TIME
            | kind::FREQ
            | kind::RESOLUTION
            | kind::DIMEN
    )
}

/// The kinds a `type_selector` starts with.
fn is_type_start(k: u16) -> bool {
    is_ident(k) || matches!(k, kind::ANY | kind::PIPE)
}

/// The hack characters `property()` accepts before the name.
fn is_property_hack(k: u16) -> bool {
    matches!(
        k,
        kind::EXCLAMATION
            ..=kind::PIPE
                | kind::ANY
                | kind::EQ
                | kind::RBRACKET
                | kind::LBRACKET
                | kind::RPAREN
                | kind::LPAREN
                | kind::COLON
                | kind::TILDE
                | kind::PLUS
                | kind::COMMA
                | kind::GREATER
                | kind::DIV
    )
}

/// The `Combinator` of a `combinator()` result.
fn combinator_of(comb: &str) -> Combinator {
    match comb {
        "+" => Combinator::NextSibling,
        ">" => Combinator::Child,
        "~" => Combinator::SubsequentSibling,
        "||" => Combinator::Column,
        _ => Combinator::Descendant,
    }
}

impl Parser {
    /// `combinator()`.
    fn combinator(&mut self) -> PResult<&'static str> {
        let k = self.ntk()?;
        let comb = match k {
            kind::PLUS => "+",
            kind::GREATER => ">",
            kind::TILDE => "~",
            kind::TWOPIPES => "||",
            kind::S => {
                self.s_plus()?;
                return Ok(" ");
            }
            _ => return self.fail(),
        };
        self.consume(k)?;
        self.s_star()?;
        Ok(comb)
    }

    /// `unaryOperator()`.
    pub(super) fn unary_operator(&mut self) -> PResult<char> {
        match self.ntk()? {
            kind::MINUS => {
                self.consume(kind::MINUS)?;
                Ok('-')
            }
            kind::PLUS => {
                self.consume(kind::PLUS)?;
                Ok('+')
            }
            _ => self.fail(),
        }
    }

    /// `anplusb()`.
    fn anplusb(&mut self) -> PResult<CssANPlusB> {
        let mut anpb = CssANPlusB::new();
        if is_ident(self.ntk()?) {
            let n = self.ident()?;
            let mut pb = ' ';
            let mut b = None;
            if self.jj2(2, Parser::jj_3_7)? {
                self.s_star()?;
                if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                    pb = self.unary_operator()?;
                    self.s_star()?;
                }
                b = Some(self.consume(kind::NUMBER)?);
            }
            let an = self.image(n).to_string();
            let bs = b.map(|b| self.image(b).to_string());
            anpb.set_an_op_b(&an, pb, bs.as_deref(), "An+B", &self.ac)?;
            return Ok(anpb);
        }
        if self.jj2(2, Parser::jj_3_10)? {
            let mut op = ' ';
            if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                op = self.unary_operator()?;
            }
            let b = self.consume(kind::NUMBER)?;
            let image = self.image(b).to_string();
            if op == ' ' {
                anpb.set(&image, &self.ac)?;
            } else {
                anpb.set(&format!("{op}{image}"), &self.ac)?;
            }
            return Ok(anpb);
        }
        let mut op = ' ';
        if self.jj2(2, Parser::jj_3_11)? {
            if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                op = self.unary_operator()?;
            }
            let n = self.consume(kind::AN)?;
            let mut pb = ' ';
            let mut b = None;
            if self.jj2(2, Parser::jj_3_8)? {
                self.s_star()?;
                if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                    pb = self.unary_operator()?;
                    self.s_star()?;
                }
                b = Some(self.consume(kind::NUMBER)?);
            }
            let an = self.image(n).to_string();
            let bs = b.map(|b| self.image(b).to_string());
            anpb.set_op_an_nop_b(op, Some(&an), pb, bs.as_deref(), "An+B", &self.ac)?;
            return Ok(anpb);
        }
        match self.ntk()? {
            kind::PLUS | kind::MINUS | kind::DIMEN => {
                if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                    op = self.unary_operator()?;
                }
                let n = self.consume(kind::DIMEN)?;
                let mut b = None;
                if self.jj2(2, Parser::jj_3_9)? {
                    self.s_star()?;
                    b = Some(self.consume(kind::NUMBER)?);
                }
                let an = self.image(n).to_string();
                let bs = b.map(|b| self.image(b).to_string());
                anpb.set_op_an_b(op, &an, bs.as_deref(), "An+B", &self.ac)?;
                Ok(anpb)
            }
            _ => self.fail(),
        }
    }

    /// `property()`: the property name, `None` for a CSS hack (a warning).
    pub(super) fn property(&mut self) -> PResult<Option<String>> {
        let k = self.ntk()?;
        if is_property_hack(k) || is_ident(k) || k == kind::DASHED_IDENT {
            let mut hack = false;
            let n = if k == kind::DASHED_IDENT {
                self.consume(kind::DASHED_IDENT)?
            } else {
                if is_property_hack(k) {
                    self.consume(k)?;
                    hack = true;
                }
                self.ident()?
            };
            self.s_star()?;
            let image = self.image(n).to_string();
            let name = self.convert_ident(&image)?;
            self.current_property = Some(name.clone());
            return Ok((!hack).then_some(name));
        }
        let n = match k {
            kind::HASHIDENT | kind::ATKEYWORD => self.consume(k)?,
            kind::DOT => {
                self.consume(kind::DOT)?;
                self.ident()?
            }
            _ => return self.fail(),
        };
        let image = self.image(n).to_string();
        let name = self.convert_ident(&image)?;
        self.current_property = Some(name.chars().skip(1).collect());
        Ok(None)
    }

    /// `selector_list()`.
    pub(super) fn selector_list(&mut self) -> PResult<Vec<CssSelectors>> {
        let mut list = Vec::new();
        list.extend(self.complex_selector(None)?);
        while self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            list.extend(self.complex_selector(None)?);
        }
        Ok(list)
    }

    /// `relative_selector_list()`.
    fn relative_selector_list(&mut self) -> PResult<Vec<CssSelectors>> {
        let mut list = Vec::new();
        list.extend(self.relative_selector()?);
        while self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            list.extend(self.relative_selector()?);
        }
        Ok(list)
    }

    /// `relative_selector()`.
    fn relative_selector(&mut self) -> PResult<Option<CssSelectors>> {
        let mut current = CssSelectors::new();
        if matches!(
            self.ntk()?,
            kind::PLUS | kind::GREATER | kind::TILDE | kind::TWOPIPES | kind::S
        ) {
            let comb = self.combinator()?;
            current.add_combinator(combinator_of(comb));
        }
        self.complex_selector(Some(current))
    }

    /// `nested_selector_list()`. The nesting selectors are not resolved.
    pub(super) fn nested_selector_list(&mut self) -> PResult<Vec<CssSelectors>> {
        let mut list = Vec::new();
        self.has_nesting_selector = false;
        list.extend(self.nested_relative_selector()?);
        while self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            self.has_nesting_selector = false;
            list.extend(self.nested_relative_selector()?);
        }
        Ok(list)
    }

    /// `nested_relative_selector()`.
    fn nested_relative_selector(&mut self) -> PResult<Option<CssSelectors>> {
        let mut current = CssSelectors::new();
        let k = self.ntk()?;
        if matches!(k, kind::PLUS | kind::GREATER | kind::TILDE | kind::TWOPIPES) {
            self.consume(k)?;
            current.add_combinator(combinator_of(match k {
                kind::PLUS => "+",
                kind::GREATER => ">",
                kind::TILDE => "~",
                _ => "||",
            }));
            self.s_star()?;
        }
        self.complex_selector(Some(current))
    }

    /// `complex_selector(sel)`: `None` when the selector is in error.
    pub(super) fn complex_selector(
        &mut self,
        sel: Option<CssSelectors>,
    ) -> PResult<Option<CssSelectors>> {
        match self.complex_selector_body(sel) {
            Ok(s) => Ok(Some(s)),
            Err(PErr::Invalid(e)) if !e.is_java_runtime() => {
                self.add_direct_error(Some(e.message));
                self.eat_selector()?;
                Ok(None)
            }
            Err(e) if e.is_parse() => {
                self.eat_selector()?;
                self.add_error(e);
                self.valid_selector = true;
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }

    fn complex_selector_body(&mut self, sel: Option<CssSelectors>) -> PResult<CssSelectors> {
        let mut current = self.compound_selector(sel)?;
        let mut combinators = 0;
        while self.jj2(2, Parser::jj_3_15)? {
            combinators += 1;
            if combinators > depth::MAX_COMBINATORS {
                return Err(depth::too_many_combinators());
            }
            let comb = self.combinator()?;
            current.add_combinator(combinator_of(comb));
            current = self.compound_selector(Some(current))?;
        }
        Ok(current)
    }

    /// Skip to the next `,`, `{` or the end of the input.
    fn eat_selector(&mut self) -> PResult<()> {
        loop {
            let t = self.get_token(1)?;
            if matches!(self.kind(t), kind::COMMA | kind::LBRACE | kind::EOF) {
                return Ok(());
            }
            self.get_next_token()?;
        }
    }

    /// `compound_selector(next)`.
    fn compound_selector(&mut self, next: Option<CssSelectors>) -> PResult<CssSelectors> {
        let mut s = match next {
            Some(n) => CssSelectors::with_next(n),
            None => CssSelectors::new(),
        };
        if self.jj2(4, Parser::jj_3_20)? {
            if is_type_start(self.ntk()?) {
                self.type_selector(&mut s)?;
            }
            loop {
                self.subclass_selector(&mut s)?;
                if !is_subclass_start(self.ntk()?) {
                    break;
                }
            }
            while self.ntk()? == kind::PSEUDOELEMENT_SYM {
                self.pseudo_element_selector(&mut s)?;
                while self.ntk()? == kind::COLON {
                    self.pseudo_class_selector(&mut s)?;
                }
            }
        } else if is_type_start(self.ntk()?) {
            self.type_selector(&mut s)?;
            while self.jj2(2, Parser::jj_3_16)? {
                self.pseudo_element_selector(&mut s)?;
                while self.jj2(2, Parser::jj_3_17)? {
                    self.pseudo_class_selector(&mut s)?;
                }
            }
        } else if self.ntk()? == kind::PSEUDOELEMENT_SYM {
            loop {
                self.pseudo_element_selector(&mut s)?;
                while self.jj2(2, Parser::jj_3_18)? {
                    self.pseudo_class_selector(&mut s)?;
                }
                if !self.jj2(2, Parser::jj_3_19)? {
                    break;
                }
            }
        } else {
            return self.fail();
        }
        Ok(s)
    }

    /// `subclass_selector(s)`.
    fn subclass_selector(&mut self, s: &mut CssSelectors) -> PResult<()> {
        match self.ntk()? {
            kind::HASHIDENT | kind::HASH => self.id_selector(s),
            kind::LBRACKET => self.attribute_selector(s),
            kind::COLON => self.pseudo_class_selector(s),
            kind::AMPERSAND => {
                self.consume(kind::AMPERSAND)?;
                s.add_selector(Selector::Nesting);
                self.has_nesting_selector = true;
                Ok(())
            }
            k if is_subclass_start(k) => self.class_selector(s),
            _ => self.fail(),
        }
    }

    /// `class_selector(s)`.
    fn class_selector(&mut self, s: &mut CssSelectors) -> PResult<()> {
        let k = self.ntk()?;
        if k == kind::DOT {
            self.consume(kind::DOT)?;
            let n = self.ident()?;
            let image = self.image(n).to_string();
            let name = self.convert_class_ident(&image)?;
            s.add_selector(Selector::Class(name));
            return Ok(());
        }
        // `deprecated_class()`: a dimension such as `.5em`.
        let n = self.consume(k)?;
        let image = self.image(n).to_string();
        match image.strip_prefix('.') {
            Some(name) => {
                let cl = format!(".{}", hex_escape_first(name));
                let msg = Some(crate::util::messages::get_string_with(
                    "parser.old_class",
                    &[name, &cl],
                ));
                Err(PErr::Parse(msg))
            }
            None => Err(PErr::Parse(Some("Unrecognized ".to_string()))),
        }
    }

    /// `type_selector(s)`.
    fn type_selector(&mut self, s: &mut CssSelectors) -> PResult<()> {
        let mut prefix = None;
        if self.jj2(2, Parser::jj_3_21)? {
            let k = self.ntk()?;
            let mut n = None;
            if is_ident(k) {
                n = Some(self.ident()?);
            } else if k == kind::ANY {
                n = Some(self.consume(kind::ANY)?);
            }
            self.consume(kind::PIPE)?;
            prefix = Some(match n {
                Some(n) => {
                    let image = self.image(n).to_string();
                    let p = self.convert_ident(&image)?;
                    if !self.namespaces.contains(&p) {
                        self.add_error(PErr::Parse(Some("Undefined namespace".to_string())));
                    }
                    p
                }
                None => String::new(),
            });
        }
        let k = self.ntk()?;
        if is_ident(k) {
            let n = self.ident()?;
            let image = self.image(n).to_string();
            let name = self.convert_ident(&image)?;
            s.add_selector(Selector::Type { prefix, name });
            Ok(())
        } else if k == kind::ANY {
            self.consume(kind::ANY)?;
            s.add_selector(Selector::Universal { prefix });
            Ok(())
        } else {
            self.fail()
        }
    }

    /// `attribute_selector(s)`.
    fn attribute_selector(&mut self, s: &mut CssSelectors) -> PResult<()> {
        self.consume(kind::LBRACKET)?;
        self.s_star()?;
        let mut pre = None;
        if self.jj2(2, Parser::jj_3_22)? {
            let k = self.ntk()?;
            if is_ident(k) {
                pre = Some(self.ident()?);
            } else if k == kind::ANY {
                pre = Some(self.consume(kind::ANY)?);
            }
            self.consume(kind::PIPE)?;
        }
        let att = self.ident()?;
        self.s_star()?;
        let mut match_kind = AttributeMatch::Any;
        let mut val = String::new();
        let mut modifier = None;
        let k = self.ntk()?;
        let op = match k {
            kind::EQ => Some(AttributeMatch::Exact),
            kind::INCLUDES => Some(AttributeMatch::OneOf),
            kind::DASHMATCH => Some(AttributeMatch::Begin),
            kind::PREFIXMATCH => Some(AttributeMatch::Start),
            kind::SUFFIXMATCH => Some(AttributeMatch::Suffix),
            kind::SUBSTRINGMATCH => Some(AttributeMatch::Substr),
            _ => None,
        };
        if let Some(op) = op {
            match_kind = op;
            self.consume(k)?;
            self.s_star()?;
            let vk = self.ntk()?;
            if is_ident(vk) {
                let v = self.ident()?;
                let image = self.image(v).to_string();
                val = self.convert_ident(&image)?;
            } else if vk == kind::STRING {
                let v = self.consume(kind::STRING)?;
                let image = self.image(v).to_string();
                let len = image.chars().count();
                val = self.convert_string_index(&image, 1, len - 1, false)?;
            } else {
                return self.fail();
            }
            if self.jj2(2, Parser::jj_3_23)? {
                self.s_star()?;
                modifier = Some(self.ident()?);
            }
            self.s_star()?;
        }
        self.consume(kind::RBRACKET)?;
        let name = self.image(att).to_lowercase();
        let pre = pre.map(|p| self.image(p).to_string());
        let mut a = AttributeSelector::new(match_kind, &name, pre.as_deref(), &val);
        if let Some(m) = modifier {
            let m = self.image(m).to_string();
            if let Err(e) = a.set_modifier(&m) {
                self.add_invalid_direct(e);
                return Ok(());
            }
        }
        s.add_selector(Selector::Attribute(a));
        Ok(())
    }

    /// The name of a functional pseudo-class or pseudo-element token.
    fn function_name(&self, n: usize) -> PResult<String> {
        let image = self.image(n).to_string();
        let len = image.chars().count();
        Ok(self
            .convert_string_index(&image, 0, len - 1, false)?
            .to_lowercase())
    }

    /// `pseudo_element_selector(s)`.
    fn pseudo_element_selector(&mut self, s: &mut CssSelectors) -> PResult<()> {
        self.consume(kind::PSEUDOELEMENT_SYM)?;
        let k = self.ntk()?;
        if is_ident(k) {
            let n = self.ident()?;
            let image = self.image(n).to_string();
            let name = self.convert_ident(&image)?.to_lowercase();
            if let Err(e) = s.add_pseudo_element(&name) {
                self.valid_selector = false;
                return Err(PErr::Parse(Some(e.message)));
            }
            return Ok(());
        }
        match k {
            kind::FUNCTIONSLOTTED => {
                let n = self.consume(kind::FUNCTIONSLOTTED)?;
                self.s_star()?;
                let sel = self.compound_selector(None)?;
                self.s_star()?;
                self.consume(kind::RPAREN)?;
                let name = self.function_name(n)?;
                if let Err(e) = s.set_pseudo_fun_list(&name, &[sel]) {
                    self.add_invalid_direct(e);
                }
                Ok(())
            }
            kind::FUNCTION => {
                let n = self.consume(kind::FUNCTION)?;
                let args = self.pseudo_element_args()?;
                self.consume(kind::RPAREN)?;
                let name = self.function_name(n)?;
                if let Err(e) = s.set_pseudo_element_fun(&name, &args) {
                    self.valid_selector = false;
                    return Err(PErr::Parse(Some(e.message)));
                }
                Ok(())
            }
            _ => self.fail(),
        }
    }

    /// `pseudo_class_selector(s)`.
    fn pseudo_class_selector(&mut self, s: &mut CssSelectors) -> PResult<()> {
        self.consume(kind::COLON)?;
        let k = self.ntk()?;
        if is_ident(k) {
            let n = self.ident()?;
            let image = self.image(n).to_string();
            let name = self.convert_ident(&image)?.to_lowercase();
            if let Err(e) = s.add_pseudo_class(&name) {
                self.add_invalid_direct(e);
            }
            return Ok(());
        }
        let r = match k {
            kind::FUNCTIONDIR | kind::FUNCTIONLANG => {
                let n = self.consume(k)?;
                self.s_star()?;
                let mut exp = CssExpression::new();
                self.term(&mut exp)?;
                let name = self.function_name(n)?;
                s.set_pseudo_fun_expression(&name, &mut exp)
            }
            kind::FUNCTIONIS | kind::FUNCTIONNOT => {
                let n = self.consume(k)?;
                self.s_star()?;
                let list = self.selector_list()?;
                self.s_star()?;
                let name = self.function_name(n)?;
                s.set_pseudo_fun_list(&name, &list)
            }
            kind::FUNCTIONWHERE => {
                let n = self.consume(k)?;
                self.s_star()?;
                let name = self.function_name(n)?;
                let list = match self.selector_list() {
                    Ok(list) => {
                        self.s_star()?;
                        Some(list)
                    }
                    Err(e) if e.is_parse() => {
                        let skipped = self.skip_to_matching_paren()?;
                        s.set_pseudo_fun_string(&name, &skipped)?;
                        None
                    }
                    Err(e) => return Err(e),
                };
                match list {
                    Some(list) => s.set_pseudo_fun_list(&name, &list),
                    None => Ok(()),
                }
            }
            kind::FUNCTIONHAS => {
                let n = self.consume(k)?;
                let list = self.relative_selector_list()?;
                self.s_star()?;
                let name = self.function_name(n)?;
                s.set_pseudo_fun_list(&name, &list)
            }
            kind::FUNCTIONHOST | kind::FUNCTIONHOSTCONTEXT => {
                let n = self.consume(k)?;
                self.s_star()?;
                let sel = self.compound_selector(None)?;
                self.s_star()?;
                let name = self.function_name(n)?;
                s.set_pseudo_fun_list(&name, &[sel])
            }
            kind::FUNCTIONNTHCHILD
            | kind::FUNCTIONNTHLASTCHILD
            | kind::FUNCTIONNTHOFTYPE
            | kind::FUNCTIONNTHLASTOFTYPE => {
                let n = self.consume(k)?;
                self.s_star()?;
                let mut exp = CssExpression::new();
                let mut list = None;
                if self.is_anplusb_start()? {
                    let anpb = self.anplusb()?;
                    self.s_star()?;
                    exp.add_value(anpb);
                    if is_ident(self.ntk()?) {
                        let id = self.ident()?;
                        self.s_star()?;
                        list = Some(self.selector_list()?);
                        self.s_star()?;
                        let image = self.image(id).to_string();
                        let ident = self.convert_ident(&image)?;
                        exp.add_value(CssIdent::with_value(&ident));
                    }
                } else {
                    // Java adds a null value here.
                    self.skip_to_matching_paren()?;
                }
                let name = self.function_name(n)?;
                s.set_pseudo_fun_nth(&name, Some(&mut exp), list.as_deref())
            }
            kind::FUNCTIONNTHCOL | kind::FUNCTIONNTHLASTCOL => {
                let n = self.consume(k)?;
                self.s_star()?;
                let mut exp = CssExpression::new();
                if self.is_anplusb_start()? {
                    let anpb = self.anplusb()?;
                    self.s_star()?;
                    exp.add_value(anpb);
                } else {
                    self.skip_to_matching_paren()?;
                }
                let name = self.function_name(n)?;
                s.set_pseudo_fun_expression(&name, &mut exp)
            }
            kind::FUNCTION => {
                let n = self.consume(k)?;
                self.s_star()?;
                let param = self.expression()?;
                let name = self.function_name(n)?;
                s.set_pseudo_fun_string(&name, &param.to_string())
            }
            _ => return self.fail(),
        };
        if let Err(e) = r {
            self.add_invalid_direct(e);
        }
        self.consume(kind::RPAREN)?;
        Ok(())
    }

    /// The kinds `anplusb()` starts with.
    fn is_anplusb_start(&mut self) -> PResult<bool> {
        let k = self.ntk()?;
        Ok(is_ident(k)
            || matches!(
                k,
                kind::PLUS | kind::MINUS | kind::AN | kind::DIMEN | kind::NUMBER
            ))
    }

    /// `id_selector(s)`.
    fn id_selector(&mut self, s: &mut CssSelectors) -> PResult<()> {
        match self.ntk()? {
            kind::HASHIDENT => {
                let n = self.consume(kind::HASHIDENT)?;
                let name: String = self.image(n).chars().skip(1).collect();
                s.add_selector(Selector::Id(name));
                Ok(())
            }
            kind::HASH => {
                self.consume(kind::HASH)?;
                Err(Parser::parse_msg("parser.invalid_id_selector"))
            }
            _ => self.fail(),
        }
    }

    /// `expression()`: the argument of an unknown functional pseudo-class.
    fn expression(&mut self) -> PResult<CssExpression> {
        let mut exp = CssExpression::new();
        let mut op = ' ';
        let mut first = true;
        loop {
            let k = self.ntk()?;
            let known = is_ident(k)
                || matches!(
                    k,
                    kind::PLUS
                        | kind::MINUS
                        | kind::NUMBER
                        | kind::PERCENTAGE
                        | kind::DIMEN
                        | kind::STRING
                );
            if !known {
                if first {
                    return self.fail();
                }
                return Ok(exp);
            }
            first = false;
            match k {
                kind::PLUS => {
                    self.consume(k)?;
                    op = '+';
                }
                kind::MINUS => {
                    self.consume(k)?;
                    op = '-';
                }
                kind::NUMBER | kind::PERCENTAGE | kind::DIMEN | kind::STRING => {
                    let n = self.consume(k)?;
                    let tk = if k == kind::DIMEN { kind::IDENT } else { k };
                    self.set_value_token(&mut exp, op, n, tk)?;
                }
                _ => {
                    let n = self.ident()?;
                    self.set_value_token(&mut exp, op, n, kind::IDENT)?;
                }
            }
            self.s_star()?;
        }
    }
}
