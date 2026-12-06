//! The part of `nu.validator.checker.UncheckedSubtreeWarner` that needs namespaces:
//! one warning each for the first RDF, OpenMath and Inkscape markup. Only an XML
//! parser reports these namespaces; the SVG version warning is
//! [`crate::rules::UncheckedSubtreeRule`].

use super::relaxng::SVG_NS;
use super::xml_events::XmlAttribute;
use vnu_core::VNuMessage;

const RDF_NS: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
const OPENMATH_NS: &str = "http://www.openmath.org/OpenMath";
const INKSCAPE_NS: &str = "http://www.inkscape.org/namespaces/inkscape";
const SODIPODI_NS: &str = "http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd";

#[derive(Debug, Default)]
pub struct ForeignNamespaceWarner {
    warned_about_rdf: bool,
    warned_about_openmath: bool,
    warned_about_inkscape: bool,
}

impl ForeignNamespaceWarner {
    /// `startDocument`.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn start_element(
        &mut self,
        ns_uri: &str,
        attributes: &[XmlAttribute],
        (line, col): (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        if !self.warned_about_rdf && ns_uri == RDF_NS {
            self.warned_about_rdf = true;
            out.push(VNuMessage::warning(
                "This validator does not validate RDF. RDF subtrees go unchecked.",
                line,
                col,
            ));
        }
        if !self.warned_about_openmath && ns_uri == OPENMATH_NS {
            self.warned_about_openmath = true;
            out.push(VNuMessage::warning(
                "This validator does not validate OpenMath. OpenMath subtrees go unchecked.",
                line,
                col,
            ));
        }
        let is_inkscape = |ns: &str| ns == INKSCAPE_NS || ns == SODIPODI_NS;
        if !self.warned_about_inkscape
            && (is_inkscape(ns_uri)
                || (ns_uri == SVG_NS && attributes.iter().any(|a| is_inkscape(&a.ns_uri))))
        {
            self.warned_about_inkscape = true;
            out.push(VNuMessage::warning(
                "This validator does not validate Inkscape extensions properly. Inkscape-specific errors may go unnoticed.",
                line,
                col,
            ));
        }
    }
}
