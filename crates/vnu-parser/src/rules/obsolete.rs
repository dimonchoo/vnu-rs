use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::schema::elements::{MATHML_ELEMENTS, SVG_ELEMENTS};
use crate::treebuilder::Ns;
use vnu_core::VNuMessage;

/// Java's Assertions.OBSOLETE_ELEMENTS: an obsolete element and its suggestion.
const OBSOLETE_ELEMENTS: &[(&str, &str)] = &[
    ("applet", "Use “embed” or “object” element instead."),
    ("acronym", "Use the “abbr” element instead."),
    ("bgsound", "Use the “audio” element instead."),
    ("dir", "Use the “ul” element instead."),
    ("frame", FRAMES),
    ("frameset", FRAMES),
    ("noframes", FRAMES),
    (
        "isindex",
        "Use the “form” element containing “input” element of type “text” instead.",
    ),
    ("keygen", ""),
    ("listing", "Use “pre” or “code” element instead."),
    (
        "menuitem",
        "Use script to handle “contextmenu” event instead.",
    ),
    ("nextid", "Use GUIDs instead."),
    ("noembed", "Use the “object” element instead."),
    (
        "param",
        "Use the “data” attribute of the “object” element to set the URL of the external resource.",
    ),
    ("plaintext", "Use the “text/plain” MIME type instead."),
    ("strike", "Use “del” or “s” element instead."),
    ("xmp", "Use “pre” or “code” element instead."),
    ("basefont", CSS),
    ("big", CSS),
    ("blink", CSS),
    ("center", CSS),
    ("font", CSS),
    ("marquee", CSS),
    ("multicol", CSS),
    ("nobr", CSS),
    ("spacer", CSS),
    ("tt", CSS),
];
const CSS: &str = "Use CSS instead.";
const FRAMES: &str = "Use the “iframe” element and CSS instead, or use server-side includes.";

/// Legacy elements the schema allows that are missing from Java's
/// Assertions.HTML_ELEMENTS, so Java calls them completely unknown.
const LEGACY_ELEMENTS_UNKNOWN_TO_JAVA: &[&str] = &[
    "blink", "isindex", "menuitem", "multicol", "nextid", "spacer",
];

/// Java's Assertions.OBSOLETE_ATTRIBUTES: the suggestion for an obsolete
/// attribute on an element.
fn obsolete_attribute(attribute: &str, element: &str) -> Option<&'static str> {
    const PLUGINS: &str = "Use the “data” and “type” attributes to invoke plugins.";
    const DATA: &str =
        "Use script and a mechanism such as XMLHttpRequest to populate the page dynamically";
    const EVENTS: &str = "Use DOM Events mechanisms to register event listeners.";
    const CONTEXTMENU: &str = "Use script to handle “contextmenu” event instead.";
    const IMAGE_MAPS: &str = "Use “area” instead of “a” for image maps.";
    const PARAM_TYPES: &str =
        "Use the “name” and “value” attributes without declaring value types.";
    const OMIT: &str = "You can safely omit it.";
    Some(match (attribute, element) {
        ("abbr", "td") => {
            "Consider instead beginning the cell contents with concise text, followed by further elaboration if needed."
        }
        ("accept", "form") => {
            "Use the “accept” attribute directly on the “input” elements instead."
        }
        ("archive" | "a" | "classid" | "code" | "codebase" | "codetype", "object") => PLUGINS,
        ("axis", "td" | "th") => "Use the “scope” attribute.",
        ("border", "input" | "img" | "object" | "table") => {
            "Consider specifying “img { border: 0; }” in CSS instead."
        }
        ("charset", "a" | "link") => {
            "Use an HTTP Content-Type header on the linked resource instead."
        }
        ("coords" | "shape", "a") => IMAGE_MAPS,
        (
            "datafld",
            "a" | "button" | "div" | "fieldset" | "iframe" | "img" | "input" | "label" | "legend"
            | "object" | "select" | "span" | "textarea",
        ) => DATA,
        (
            "dataformatas",
            "button" | "div" | "input" | "label" | "legend" | "object" | "option" | "select"
            | "span" | "table",
        ) => DATA,
        ("datapagesize", "table") => OMIT,
        (
            "datasrc",
            "a" | "button" | "div" | "iframe" | "img" | "input" | "label" | "legend" | "object"
            | "option" | "select" | "span" | "table" | "textarea",
        ) => DATA,
        ("declare", "object") => {
            "Repeat the “object” element completely each time the resource is to be reused."
        }
        ("event" | "for", "script") => EVENTS,
        ("ismap", "input") => OMIT,
        ("label" | "type", "menu") => CONTEXTMENU,
        ("longdesc", "iframe" | "img") => "Use a regular “a” element to link to the description.",
        ("lowsrc", "img") => "Use a progressive JPEG image instead.",
        ("manifest", "html") => "Use service workers instead.",
        ("methods", "a" | "link") => "Use the HTTP OPTIONS feature instead.",
        ("name", "a") => "Consider putting an “id” attribute on the nearest container instead.",
        ("name", "embed" | "img" | "option") => "Use the “id” attribute instead.",
        ("nohref", "area") => "Omitting the “href” attribute is sufficient.",
        ("profile", "head") => {
            "To declare which “meta” terms are used in the document, instead register the names as meta extensions. To trigger specific UA behaviors, use a “link” element instead."
        }
        ("scheme", "meta") => {
            "Use only one scheme per field, or make the scheme declaration part of the value."
        }
        ("scope", "td") => "Use the “scope” attribute on a “th” element instead.",
        ("standby", "object") => {
            "Optimise the linked resource so that it loads quickly or, at least, incrementally."
        }
        ("summary", "table") => {
            "Consider describing the structure of the “table” in a “caption” element or in a “figure” element containing the “table”; or, simplify the structure of the “table” so that no description is needed."
        }
        ("target", "link") => OMIT,
        ("type" | "valuetype", "param") => PARAM_TYPES,
        ("typemustmatch", "object") => "Avoid using “object” elements with untrusted resources.",
        ("urn", "a" | "link") => {
            "Specify the preferred persistent identifier using the “href” attribute instead."
        }
        ("usemap", "input" | "object") => "Use the “img” element instead.",
        ("version", "html") => OMIT,
        _ => return None,
    })
}

/// Java's Assertions.OBSOLETE_STYLE_ATTRS: the elements on which an attribute is
/// obsolete in favour of CSS.
fn obsolete_style_attribute(attribute: &str) -> Option<&'static [&'static str]> {
    const TABLE_PARTS: &[&str] = &[
        "col", "colgroup", "tbody", "td", "tfoot", "th", "thead", "tr",
    ];
    const EMBEDDED: &[&str] = &["embed", "iframe", "input", "img", "object"];
    Some(match attribute {
        "align" => &[
            "caption", "iframe", "img", "input", "object", "embed", "legend", "table", "hr", "div",
            "h1", "h2", "h3", "h4", "h5", "h6", "p", "col", "colgroup", "tbody", "td", "tfoot",
            "th", "thead", "tr",
        ],
        "alink" | "link" | "bottommargin" | "leftmargin" | "rightmargin" | "topmargin" | "text"
        | "vlink" => &["body"],
        "allowtransparency" | "frameborder" | "framespacing" | "scrolling" => &["iframe"],
        "background" => &["body", "table", "thead", "tbody", "tfoot", "tr", "td", "th"],
        "bgcolor" => &["table", "tr", "td", "th", "body"],
        "bordercolor" | "cellpadding" | "cellspacing" | "frame" | "rules" => &["table"],
        "char" | "charoff" | "valign" => TABLE_PARTS,
        "clear" => &["br"],
        "color" | "noshade" | "size" => &["hr"],
        "compact" => &["dl", "menu", "ol", "ul"],
        "height" => &["table", "thead", "tbody", "tfoot", "tr", "td", "th"],
        "hspace" | "vspace" => EMBEDDED,
        "marginheight" | "marginwidth" => &["iframe", "body"],
        "nowrap" => &["td", "th"],
        "type" => &["li", "ul"],
        "width" => &["hr", "table", "td", "th", "col", "colgroup", "pre"],
        _ => return None,
    })
}

/// Java's Assertions.OBSOLETE_GLOBAL_ATTRIBUTES.
fn obsolete_global_attribute(attribute: &str) -> Option<&'static str> {
    match attribute {
        "contextmenu" | "onshow" => Some("Use script to handle “contextmenu” event instead."),
        "dropzone" => Some("Use script to handle the “dragenter” and “dragover” events instead."),
        _ => None,
    }
}

/// Java's Assertions.ELEMENTS_THAT_CAN_HAVE_A_NAME_ATTRIBUTE.
const ELEMENTS_THAT_CAN_HAVE_A_NAME_ATTRIBUTE: &[&str] = &[
    "button", "fieldset", "input", "output", "select", "textarea", "details", "form", "iframe",
    "object", "map", "meta", "slot",
];

#[derive(Default)]
pub struct ObsoleteRule;

impl Rule for ObsoleteRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "obsolete"
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let foreign = match tag.ns {
            Some(Ns::Svg) => Some(("SVG", SVG_ELEMENTS)),
            Some(Ns::MathMl) => Some(("MathML", MATHML_ELEMENTS)),
            _ => None,
        };
        if let Some((language, known)) = foreign {
            if known.binary_search(&tag.name.as_str()).is_err() {
                msgs.push(VNuMessage::error(
                    format!(
                        "The “{}” element is a completely-unknown element that is not allowed anywhere in any {language} content.",
                        tag.name
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }
        // An XML parser gives every element its namespace, and its names keep their case.
        let html_element = if ctx.xml_schema {
            tag.ns == Some(Ns::Html)
        } else {
            // `is_descendant_of` for both names in one walk.
            !ctx.open_elements
                .iter()
                .any(|e| e.name.eq_ignore_ascii_case("svg") || e.name.eq_ignore_ascii_case("math"))
        };
        if !html_element {
            return msgs;
        }
        let lower;
        let name_lower = if !ctx.xml_schema && tag.name.bytes().any(|b| b.is_ascii_uppercase()) {
            lower = tag.name.to_ascii_lowercase();
            lower.as_str()
        } else {
            tag.name.as_str()
        };

        let known = if ctx.xml_schema {
            // Java's list as an XML parser names elements: no "svg" or "math" in the
            // XHTML namespace.
            !matches!(name_lower, "svg" | "math")
                && crate::schema::elements::STANDARD_HTML_ELEMENTS
                    .binary_search(&name_lower)
                    .is_ok()
        } else {
            crate::schema::elements::is_standard_html_element(name_lower)
        };
        let unknown = !name_lower.contains('-') && !known;
        let legacy = LEGACY_ELEMENTS_UNKNOWN_TO_JAVA.contains(&name_lower);
        if unknown || legacy {
            msgs.push(VNuMessage::error(
                format!(
                    "The “{}” element is a completely-unknown element that is not allowed anywhere in any HTML content.",
                    tag.name
                ),
                tag.line,
                tag.col,
            ));
        }
        if let Some((_, suggestion)) = OBSOLETE_ELEMENTS.iter().find(|(n, _)| *n == name_lower) {
            let separator = if suggestion.is_empty() { "" } else { " " };
            msgs.push(VNuMessage::error(
                format!("The “{name_lower}” element is obsolete.{separator}{suggestion}"),
                tag.line,
                tag.col,
            ));
        }

        for (attr_name, _) in tag.attrs.iter() {
            if attr_name == "name"
                && !matches!(name_lower, "svg" | "math")
                && !ELEMENTS_THAT_CAN_HAVE_A_NAME_ATTRIBUTE.contains(&tag.name.as_str())
            {
                msgs.push(VNuMessage::info(
                    format!(
                        "The “name” attribute is never allowed on the “{}” element.",
                        tag.name
                    ),
                    tag.line,
                    tag.col,
                ));
            }
            let element = tag.name.as_str();
            let attribute = attr_name.as_str();
            // The “language” attribute of “script” is reported by the scripting rule.
            if element == "script" && attribute == "language" {
                continue;
            }
            if let Some(suggestion) = obsolete_attribute(attribute, element) {
                msgs.push(VNuMessage::warning(
                    format!(
                        "The “{attribute}” attribute on the “{element}” element is obsolete.{}",
                        if suggestion.is_empty() {
                            String::new()
                        } else {
                            format!(" {suggestion}")
                        }
                    ),
                    tag.line,
                    tag.col,
                ));
            } else if let Some(elements) = obsolete_style_attribute(attribute) {
                if elements.contains(&element) {
                    msgs.push(VNuMessage::warning(
                        format!(
                            "The “{attribute}” attribute on the “{element}” element is obsolete. Use CSS instead."
                        ),
                        tag.line,
                        tag.col,
                    ));
                }
            } else if let Some(suggestion) = obsolete_global_attribute(attribute) {
                msgs.push(VNuMessage::error(
                    format!("The “{attribute}” attribute is obsolete. {suggestion}"),
                    tag.line,
                    tag.col,
                ));
            }
        }

        msgs
    }
}
