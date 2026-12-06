//! `MessageEmitterAdapter.WELL_KNOWN_NAMESPACES`: the names v.Nu gives namespaces
//! in the messages for documents parsed as XML.

const WELL_KNOWN_NAMESPACES: &[(&str, &str)] = &[
    ("", "unnamespaced"),
    ("http://www.w3.org/1999/xhtml", "XHTML"),
    ("http://www.w3.org/2000/svg", "SVG"),
    ("http://www.w3.org/1998/Math/MathML", "MathML"),
    ("http://www.w3.org/2005/Atom", "Atom"),
    ("http://www.w3.org/1999/xlink", "XLink"),
    ("http://docbook.org/ns/docbook", "DocBook"),
    ("http://relaxng.org/ns/structure/1.0", "RELAX NG"),
    ("http://www.w3.org/XML/1998/namespace", "XML"),
    ("http://www.w3.org/1999/XSL/Transform", "XSLT"),
    ("http://www.w3.org/ns/xbl", "XBL2"),
    (
        "http://www.mozilla.org/keymaster/gatekeeper/there.is.only.xul",
        "XUL",
    ),
    ("http://www.w3.org/1999/02/22-rdf-syntax-ns#", "RDF"),
    ("http://purl.org/dc/elements/1.1/", "Dublin Core"),
    (
        "http://www.w3.org/2001/XMLSchema-instance",
        "XML Schema Instance",
    ),
    ("http://www.w3.org/2002/06/xhtml2/", "XHTML2"),
    ("http://www.ascc.net/xml/schematron", "Schematron"),
    ("http://purl.oclc.org/dsdl/schematron", "ISO Schematron"),
    ("http://www.inkscape.org/namespaces/inkscape", "Inkscape"),
    (
        "http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd",
        "Sodipodi",
    ),
    ("http://www.openmath.org/OpenMath", "OpenMath"),
    (
        "http://ns.adobe.com/AdobeSVGViewerExtensions/3.0/",
        "Adobe SVG Viewer 3.0 extension",
    ),
    (
        "http://ns.adobe.com/AdobeIllustrator/10.0/",
        "Adobe Illustrator 10.0",
    ),
    ("adobe:ns:meta/", "XMP Container"),
    ("http://ns.adobe.com/xap/1.0/", "XMP"),
    ("http://ns.adobe.com/pdf/1.3/", "Adobe PDF 1.3"),
    ("http://ns.adobe.com/tiff/1.0/", "Adobe TIFF"),
];

/// The human-readable name of a well-known namespace.
pub fn namespace_label(ns: &str) -> Option<&'static str> {
    WELL_KNOWN_NAMESPACES
        .iter()
        .find(|(uri, _)| *uri == ns)
        .map(|(_, label)| *label)
}
