//! RELAX NG validation of HTML documents like Java v.Nu: the compiled
//! `http://s.validator.nu/html5.rnc` schema (built from `schema/` by `build.rs`), fed
//! with the elements and text the tree builder emits.
//!
//! Between the parser and Jing, v.Nu puts the same filters as here, in this order:
//! nu htmlparser's attribute naming (`AttributeName`, with `lang` mapped to `xml:lang`),
//! `AttributesPermutingXMLReaderWrapper`, then the schema wrappers set up in
//! `VerifierServletTransaction` (outermost first): `NamespaceChangingSchemaWrapper`,
//! `TemplateElementDroppingSchemaWrapper`, `RoleAttributeFilteringSchemaWrapper`,
//! `XmlLangAttributeDroppingSchemaWrapper`, `AriaAttributeDroppingSchemaWrapper` and
//! `DataAttributeDroppingSchemaWrapper`. The errors those wrappers report themselves
//! (bad `data-*` names, `xml:lang` without `lang`, unknown roles) come from the
//! hand-written rules.

mod attributes;
pub mod datatypes;
pub mod messages;
mod namespaces;
mod validator;

pub use validator::{Preset, SchemaValidator};

use crate::treebuilder::Ns;
use std::sync::OnceLock;
use vnu_relaxng::Schema;

pub const XHTML_NS: &str = "http://www.w3.org/1999/xhtml";
pub const SVG_NS: &str = "http://www.w3.org/2000/svg";
pub const MATHML_NS: &str = "http://www.w3.org/1998/Math/MathML";
/// `NamespaceChangingContentHandlerWrapper.customElementNs`.
const CUSTOM_ELEMENTS_NS: &str = "http://n.validator.nu/custom-elements/";

static HTML5_SCHEMA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/html5.rngc"));
static XHTML5_SCHEMA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/xhtml5.rngc"));
static SVG_SCHEMA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/svg.rngc"));

/// The compiled HTML schema, loaded once. `None` if the embedded bytes do not load,
/// which `build.rs` rules out; validation then goes on without the schema.
pub fn html5_schema() -> Option<&'static Schema> {
    static SCHEMA: OnceLock<Option<Schema>> = OnceLock::new();
    load(&SCHEMA, HTML5_SCHEMA)
}

/// `http://s.validator.nu/xhtml5-all.rnc`, v.Nu's schema for `application/xhtml+xml`.
pub fn xhtml5_schema() -> Option<&'static Schema> {
    static SCHEMA: OnceLock<Option<Schema>> = OnceLock::new();
    load(&SCHEMA, XHTML5_SCHEMA)
}

/// `http://s.validator.nu/svg-xhtml5-rdf-mathml.rnc`, v.Nu's schema for SVG documents.
pub fn svg_schema() -> Option<&'static Schema> {
    static SCHEMA: OnceLock<Option<Schema>> = OnceLock::new();
    load(&SCHEMA, SVG_SCHEMA)
}

fn load(cell: &'static OnceLock<Option<Schema>>, bytes: &[u8]) -> Option<&'static Schema> {
    cell.get_or_init(|| Schema::from_bytes(bytes).ok()).as_ref()
}

pub(crate) fn ns_uri(ns: Ns) -> &'static str {
    match ns {
        Ns::Html => XHTML_NS,
        Ns::Svg => SVG_NS,
        Ns::MathMl => MATHML_NS,
    }
}
