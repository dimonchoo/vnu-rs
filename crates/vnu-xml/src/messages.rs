//! Every user-visible message of the parser, worded as the Java validator's XML parser
//! words it. Each entry names the XML 1.0 (5th edition) or Namespaces in XML production
//! whose violation it reports.

/// Appends ` (found “x”)` and ` (expected “y”)`, the form of a fatal error that names what
/// the parser saw and what it wanted.
pub(crate) fn with_found(message: &str, found: Option<&str>, expected: Option<&str>) -> String {
    let mut out = String::from(message);
    if let Some(found) = found {
        out.push_str(" (found “");
        out.push_str(found);
        out.push('”');
        out.push(')');
    }
    if let Some(expected) = expected {
        out.push_str(" (expected “");
        out.push_str(expected);
        out.push('”');
        out.push(')');
    }
    out
}

// --- [1] document ---

/// [1] document: the input ends before any markup.
pub(crate) const EMPTY_DOCUMENT: &str = "Empty document, with no root element.";
/// [1] document: the input ends inside the prolog or the root element.
pub(crate) const PREMATURE_EOF: &str = "premature end of file";
/// The `found` text of `PREMATURE_EOF`.
pub(crate) const EOF_FOUND: &str = "[EOF]";
/// [1] document: only Misc may follow the root element.
pub(crate) const TEXT_AFTER_END: &str = "unexpected characters after document end";

// --- [2] Char and the input encoding ---

/// [2] Char: a character outside the Char production.
pub(crate) fn illegal_char(unit: u16) -> String {
    format!("illegal XML character U+{unit:x}")
}

/// [2] Char (discouraged range [#x7F-#x84], [#x86-#x9F]): a warning.
pub(crate) fn control_char(unit: u16) -> String {
    format!("Saw a control character: U+00{unit:x}.")
}

/// [2] Char: a low surrogate not preceded by a high one.
pub(crate) const UNMATCHED_LOW_SURROGATE: &str = "Unmatched low surrogate.";
/// [2] Char, Charmod C073: a warning, given once per document.
pub(crate) const PRIVATE_USE: &str = "Document uses the Unicode Private Use Area(s), which should not be used in publicly exchanged documents. (Charmod C073)";

/// 4.3.3 Character Encoding in Entities: bytes the encoding cannot decode.
pub(crate) fn not_conforming(encoding: &str) -> String {
    format!("Input data does not conform to the input encoding. The input encoding was {encoding}.")
}

// --- [3] S, [5] Name, [7] Nmtoken ---

/// [3] S: white space is required here.
pub(crate) const WHITESPACE_REQUIRED: &str = "whitespace required";
/// [5] Name: a name is required here.
pub(crate) const NAME_EXPECTED: &str = "name expected";

/// [5] Name, Namespaces [4] NCName: the first character of a name.
pub(crate) fn not_name_start(unit: u16) -> String {
    format!("Not a name start character, U+{unit:x}")
}

/// [4] NameChar: a later character of a name.
pub(crate) fn not_name_char(unit: u16) -> String {
    format!("Not a name character, U+{unit:x}")
}

// --- [9]-[12] literals ---

/// [10] AttValue, [11] SystemLiteral: a literal starts with a quote.
pub(crate) const QUOTE_EXPECTED: &str = "expected '\"' or \"'\"";

/// [10] AttValue, [15] Comment, [16] PI, [20] CData: the closing delimiter is missing.
pub(crate) fn unterminated(start_line: u32) -> String {
    format!("end of input while looking for delimiter (started on line {start_line})")
}

/// [10] AttValue: '<' may not appear in an attribute value.
pub(crate) const LT_IN_ATTRIBUTE: &str = "attribute values may not contain '<'";

/// [13] PubidChar.
pub(crate) fn illegal_pubid_char(unit: u16) -> String {
    format!("illegal PUBLIC id character U+{unit:x}")
}

/// [11] SystemLiteral: a system identifier has no fragment (an error).
pub(crate) fn system_id_fragment(system_id: &str) -> String {
    format!("SYSTEM id has a URI fragment: {system_id}")
}

// --- [14] CharData, [15] Comment, [16] PI, [18] CDSect ---

/// [14] CharData: "]]>" may not appear in text.
pub(crate) const CDATA_END_IN_TEXT: &str = "character data may not contain ']]>'";
/// [17] PITarget, Namespaces 7: no colon in a target.
pub(crate) const PI_TARGET_COLON: &str = "Illegal character(':') in processing instruction name ";
/// [17] PITarget: "xml" in any case is reserved.
pub(crate) const PI_TARGET_XML: &str = "Illegal processing instruction target";
/// [43] content: "<!" starts only a comment or a CDATA section.
pub(crate) const COMMENT_OR_CDATA_EXPECTED: &str = "expected comment or CDATA section";

// --- [23]-[26] XMLDecl, [32] SDDecl, [80]-[81] EncodingDecl ---

/// [26] VersionNum.
pub(crate) const ILLEGAL_VERSION_CHAR: &str = "illegal character in version";
/// [26] VersionNum: XML 1.1 is not supported.
pub(crate) const XML_11: &str = "XML 1.1 not supported.";
/// [26] VersionNum.
pub(crate) const ILLEGAL_VERSION: &str = "illegal XML version";
/// The version the parser expects.
pub(crate) const VERSION_1_0: &str = "1.0";
/// [80] EncodingDecl: white space before it.
pub(crate) const WS_BEFORE_ENCODING: &str = "whitespace required before 'encoding='";
/// [32] SDDecl: white space before it.
pub(crate) const WS_BEFORE_STANDALONE: &str = "whitespace required before 'standalone='";
/// [32] SDDecl.
pub(crate) const STANDALONE_FLAG: &str = "standalone flag must be 'yes' or 'no'";
/// [81] EncName.
pub(crate) const EMPTY_ENCODING: &str = "The empty string does not a legal encoding name.";
/// [81] EncName.
pub(crate) const ENCODING_START: &str = "The encoding name must start with an ASCII letter.";

/// [81] EncName.
pub(crate) fn illegal_encoding_char(unit: u16) -> String {
    format!("Illegal character in encoding name: U+{unit:x}.")
}

/// 4.3.3, RFC 3023: the protocol's charset wins over the declaration (a warning).
pub(crate) fn encoding_override(external: &str, declared: &str) -> String {
    format!(
        "External encoding information specified {external}, but XML declaration specified \
         {declared}. Allowing external to override per RFC 3023. The well-formedness status \
         of this document may change when decoupled from the external character encoding \
         information."
    )
}

/// 4.3.3: a non-UTF charset from the protocol without a declaration (a warning).
pub(crate) fn no_encoding_decl(external: &str) -> String {
    format!(
        "External encoding information specified a non-UTF-8/non-UTF-16 encoding \
         ({external}), but there was no matching internal encoding declaration. The \
         well-formedness status of this document may change when decoupled from the \
         external encoding information."
    )
}

/// 4.3.3: the declaration contradicts the byte order mark.
pub(crate) const BOM_MISMATCH: &str =
    "Declared character encoding was not the one sniffed from the BOM.";
/// 4.3.3: the XML declaration of an ASCII-compatible document never ends.
pub(crate) const DECL_EOF: &str = "file ends before end of XML or encoding declaration.";
/// 4.3.3: the XML declaration of an ASCII-compatible document is too long to sniff.
pub(crate) const DECL_UNFINISHED: &str = "unfinished XML or encoding declaration";
/// Appendix F: a UTF-16 document starts with a byte order mark.
pub(crate) const UTF16_NO_BOM: &str = "no byte-order mark for UTF-16 entity";
/// Appendix F: UTF-32 big endian.
pub(crate) const UTF32BE: &str =
    "UTF-32BE is not supported. (XML processors are only required to support UTF-8 and UTF-16.)";
/// Appendix F: UTF-32 little endian.
pub(crate) const UTF32LE: &str =
    "UTF-32LE is not supported. (XML processors are only required to support UTF-8 and UTF-16.)";
/// Appendix F: UTF-32 with a byte order mark.
pub(crate) const UTF32: &str =
    "UTF-32 is not supported. (XML processors are only required to support UTF-8 and UTF-16.)";
/// Appendix F: unusual 32-bit byte orders.
pub(crate) const UTF32_OTHER: &str =
    "Unsupported 32-bit encoding. (XML processors are only required to support UTF-8 and UTF-16.)";
/// Appendix F: EBCDIC.
pub(crate) const EBCDIC: &str =
    "Unsupported EBCDIC encoding. (XML processors are only required to support UTF-8 and UTF-16.)";

/// 4.3.3: an encoding the parser cannot decode.
pub(crate) fn unsupported_encoding(name: &str) -> String {
    format!("Unsupported character encoding “{name}”.")
}

/// 4.3.3: an encoding declaration can only switch between ASCII-compatible encodings.
pub(crate) fn not_ascii_superset(name: &str) -> String {
    format!(
        "The encoding “{name}” is not an ASCII superset and, therefore, cannot be used in an \
         internal encoding declaration."
    )
}

/// 4.3.3, Charmod C024: an alias instead of the preferred name (an error).
pub(crate) fn not_preferred_name(name: &str, canonical: &str) -> String {
    format!(
        "The encoding “{name}” is not the preferred name of the character encoding in use. \
         The preferred name is “{canonical}”. (Charmod C024)"
    )
}

/// 4.3.3: only UTF-8 and UTF-16 are required (a warning).
pub(crate) fn non_utf_encoding(name: &str) -> String {
    format!(
        "XML processors are required to support the UTF-8 and UTF-16 character encodings. \
         The encoding was “{name}” instead, which is an incompatibility risk."
    )
}

/// 4.3.3: a label HTML maps to another encoding (a warning).
pub(crate) fn often_mislabeled(actual: &str, name: &str) -> String {
    format!(
        "Documents encoded as “{actual}” are often mislabeled as “{name}”, which is the \
         declared encoding of this document."
    )
}

// --- [28]-[30] doctypedecl, markupdecl ---

/// Any production: a fixed character is required here.
pub(crate) const REQUIRED_CHAR: &str = "required character";
/// [29] markupdecl.
pub(crate) const MARKUP_DECL_EXPECTED: &str = "expected markup declaration";
/// [61] conditionalSect: only in the external subset.
pub(crate) const CONDITIONAL_IN_SUBSET: &str = "conditional sections illegal in internal subset";
/// [75] ExternalID.
pub(crate) const EXTERNAL_ID_EXPECTED: &str = "missing SYSTEM or PUBLIC keyword";
/// [28a] DeclSep, WFC: PEs in Internal Subset.
pub(crate) const PE_IN_DECL: &str = "PE reference within decl in internal subset.";
/// VC: Proper Declaration/PE Nesting (an error).
pub(crate) const DECL_PE_NESTING: &str = "Illegal Declaration/PE nesting";
/// VC: Proper Group/PE Nesting (an error).
pub(crate) const GROUP_PE_NESTING: &str = "Illegal Group/PE nesting";

/// [69] PEReference, WFC: Entity Declared (an error while a PE was skipped).
pub(crate) fn undeclared_pe(name: &str) -> String {
    format!("reference to undeclared parameter entity {name}")
}

/// [49] choice, [50] seq: one separator throughout a group.
pub(crate) const BAD_SEPARATOR: &str = "bad separator in content model";
/// [52] AttlistDecl: white space before each AttDef.
pub(crate) const WS_BEFORE_ATTDEF: &str = "whitespace required before attribute definition";
/// [54] AttType.
pub(crate) const ILLEGAL_ATT_TYPE: &str = "illegal attribute type";
/// [60] DefaultDecl.
pub(crate) const ILLEGAL_DEFAULT_KEYWORD: &str = "illegal keyword for attribute default value";
/// [71] GEDecl, Namespaces 7: no colon in an entity name.
pub(crate) const ENTITY_NAME_COLON: &str = "Illegal character(':') in entity name ";
/// [76] NDataDecl.
pub(crate) const WS_BEFORE_NDATA: &str = "whitespace required before NDATA";
/// [82] NotationDecl, Namespaces 7: no colon in a notation name.
pub(crate) const NOTATION_NAME_COLON: &str = "Illegal character(':') in notation name ";

// --- [39]-[44] elements and attributes ---

/// [40] STag, [44] EmptyElemTag: white space between attributes.
pub(crate) const WS_BETWEEN_ATTRIBUTES: &str = "need whitespace between attributes";
/// WFC: Unique Att Spec.
pub(crate) const DUPLICATE_ATTRIBUTE: &str = "duplicate attribute";

// --- [66]-[68] references ---

/// [66] CharRef.
pub(crate) const ILLEGAL_CHAR_REF_CHAR: &str = "illegal character in character reference";

/// [66] CharRef, WFC: Legal Character. `value` is printed as Java prints an int.
pub(crate) fn illegal_char_ref(value: i32) -> String {
    format!("illegal XML character reference U+{value:x}")
}

/// [66] CharRef: a discouraged control character (a warning).
pub(crate) fn char_ref_control(value: i32) -> String {
    format!("Character reference expands to a control character: U+00{value:x}.")
}

/// [68] EntityRef, WFC/VC: Entity Declared.
pub(crate) fn undeclared_entity(name: &str) -> String {
    format!("reference to undeclared general entity {name}")
}

/// WFC: No Recursion.
pub(crate) const RECURSIVE_ENTITY: &str = "recursive reference to entity";
/// WFC: No Recursion (a nesting limit).
pub(crate) const ENTITY_TOO_DEEP: &str =
    "Entity recursion too deep. Stopping to protect against denial of service attacks.";
/// A total expansion limit; the Java parser has none.
pub(crate) const ENTITY_EXPANSION_LIMIT: &str =
    "Entity expansion too large. Stopping to protect against denial of service attacks.";
/// WFC: No External Entity References.
pub(crate) const EXTERNAL_IN_ATTRIBUTE: &str = "reference to external entity in attribute value.";
/// WFC: Parsed Entity.
pub(crate) const UNPARSED_IN_CONTENT: &str = "unparsed entity reference in content";
/// 4.3.2 Well-Formed Parsed Entities: a reference in a replacement text.
pub(crate) const MALFORMED_ENTITY_REF: &str = " malformed entity reference";

// --- Namespaces in XML 1.0 (3rd edition) ---

/// NSC: Reserved Prefixes and Namespace Names (xml).
pub(crate) const XML_PREFIX_BINDING: &str =
    "xml is by definition bound to the namespace name http://www.w3.org/XML/1998/namespace";
/// NSC: Reserved Prefixes and Namespace Names (xmlns).
pub(crate) const XMLNS_URI_BINDING: &str =
    "http://www.w3.org/2000/xmlns/ is by definition bound to prefix xmlns";
/// NSC: Reserved Prefixes and Namespace Names (xmlns may not be declared).
pub(crate) const XMLNS_DECLARED: &str = "declaring the xmlns prefix is illegal";
/// [1] NSAttName: a prefixed declaration names a prefix.
pub(crate) const MISSING_NS_PREFIX: &str = "missing prefix in namespace declaration attribute";
/// [3] QName: ":" alone is not a name.
pub(crate) const SINGLE_COLON_NAME: &str =
    "namespace names consisting of a single colon character are invalid";
/// The scheme of a namespace URI starts with a letter (RFC 3986 3.1).
pub(crate) const URI_SCHEME_START: &str = "First character of the URI must be ascii alpha";

/// The scheme of a namespace URI (RFC 3986 3.1).
pub(crate) fn uri_scheme_char(index: usize) -> String {
    format!("Character {index} of the URI must be ascii alpha or in \"+-.\"")
}

/// 2.2 Use of URIs as Namespace Names: relative URIs are deprecated (a warning).
pub(crate) fn relative_ns_uri(uri: &str) -> String {
    format!("relative URI for namespace: {uri}")
}

/// NSC: No Prefix Undeclaring (an error).
pub(crate) fn missing_ns_uri(qname: &str) -> String {
    format!("missing URI in namespace declaration attribute: {qname}")
}

/// NSC: Prefix Declared (attribute).
pub(crate) fn undeclared_attribute_prefix(qname: &str) -> String {
    format!("undeclared attribute prefix in: {qname}")
}

/// NSC: Prefix Declared (element).
pub(crate) fn undeclared_element_prefix(qname: &str) -> String {
    format!("undeclared element prefix in: {qname}")
}
