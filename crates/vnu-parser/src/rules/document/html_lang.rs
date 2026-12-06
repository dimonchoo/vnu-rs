use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::rules::datatypes::tokens::is_valid_bcp47_lang_tag;
use crate::treebuilder::Ns;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct HtmlLangRule;

impl Rule for HtmlLangRule {
    fn name(&self) -> &'static str {
        "html-lang"
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();

        // An XML parser puts `xml:lang` in the XML namespace: never in no namespace.
        if let Some(xml_lang) = tag.get_attr("xml:lang").filter(|_| !ctx.xml_schema) {
            let lang = tag.get_attr("lang");
            let is_foreign = ctx.is_descendant_of("svg") || ctx.is_descendant_of("math");
            if (!is_foreign && lang != Some(xml_lang))
                || (is_foreign && lang.is_some_and(|l| l != xml_lang))
            {
                msgs.push(VNuMessage::error(
                    "When the attribute “xml:lang” in no namespace is specified, the element must also have the attribute “lang” present with the same value.",
                    tag.line,
                    tag.col,
                ));
            }
        }

        // An XML parser puts `xml:lang` in the XML namespace on HTML elements.
        if ctx.xml_schema && tag.ns == Some(Ns::Html) {
            if let (Some(lang), Some(xml_lang)) = (tag.get_attr("lang"), tag.get_attr("xml:lang")) {
                if !lang.eq_ignore_ascii_case(xml_lang) {
                    msgs.push(VNuMessage::error(
                        "When the attribute “lang” in no namespace and the attribute “lang” in the XML namespace are both present, they must have the same value.",
                        tag.line,
                        tag.col,
                    ));
                }
            }
        }

        // The schema checks the value in HTML documents; XHTML skips it.
        if let Some(val) = tag.get_attr("lang").filter(|_| ctx.is_xhtml) {
            if !val.is_empty() && !is_valid_bcp47_lang_tag(val) {
                msgs.push(VNuMessage::error(
                    format!(
                        "Bad value “{}” for attribute “lang” on element “{}”.",
                        val,
                        tag.name.to_ascii_lowercase()
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }

        msgs
    }
}
