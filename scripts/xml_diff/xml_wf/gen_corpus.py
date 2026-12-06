"""Generate the XML well-formedness corpus: corpus/xhtml/*.xhtml and corpus/svg/*.svg (raw bytes).

Usage: python3 gen_corpus.py   (rewrites corpus/ from scratch)

Each case is a small document that breaks (or exercises) one XML-level rule: tags, entities,
attributes, namespaces, XML declaration, DOCTYPE, BOM, CDATA, PIs, comments, characters,
encodings, prolog/epilog. Body cases marked portable are also rendered into an SVG root,
with {t} = text container, {g} = group, {v} = empty element.
"""
import pathlib
import shutil

HERE = pathlib.Path(__file__).resolve().parent
CORPUS = HERE / "corpus"

XHTML = {
    "ext": "xhtml",
    "open": '<html xmlns="http://www.w3.org/1999/xhtml" lang="en"><head><title>T</title></head><body>\n',
    "close": "\n</body></html>\n",
    "t": "p", "g": "div", "v": "br", "s": "span",
}
SVG = {
    "ext": "svg",
    "open": '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><title>T</title>\n',
    "close": "\n</svg>\n",
    "t": "text", "g": "g", "v": "rect", "s": "tspan",
}
DECL = '<?xml version="1.0" encoding="UTF-8"?>\n'

# (name, body snippet, portable to SVG)
BODY = [
    # --- tags: unclosed / mismatched / stray
    ("tag_unclosed_t", "<{t}>a", True),
    ("tag_unclosed_nested", "<{g}><{t}>a</{g}>", True),
    ("tag_unclosed_s", "<{t}><{s}>a</{t}>", True),
    ("tag_void_not_closed_br", "<p>a<br>b</p>", False),
    ("tag_void_not_closed_img", '<p><img src="a.png" alt="x"></p>', False),
    ("tag_void_not_closed_input", '<form action="x"><input name="q"></form>', False),
    ("tag_void_not_closed_hr", "<hr>", False),
    ("tag_void_closed_ok", '<p>a<br/>b<img src="a.png" alt="x"/></p>', False),
    ("tag_void_end_tag", "<p>a<br></br>b</p>", False),
    ("tag_void_end_tag_svg", "<{v}></{v}>", True),
    ("tag_misnested", "<{t}><{s}>a</{t}></{s}>", True),
    ("tag_misnested_b_i", "<p><b><i>x</b></i></p>", False),
    ("tag_stray_end", "<{t}>a</{t}></{t}>", True),
    ("tag_stray_end_other", "<{t}>a</{g}>", True),
    ("tag_end_case_mismatch", "<{t}>a</{T}>", True),
    ("tag_upper_both", "<P>a</P>", False),
    ("tag_upper_br", "<p>a<BR/>b</p>", False),
    ("tag_end_with_attr", '<{t}>a</{t} class="x">', True),
    ("tag_end_space_before_name", "<{t}>a</ {t}>", True),
    ("tag_space_before_gt_ok", "<{t} >a</{t} >", True),
    ("tag_empty_lt_gt", "<{t}>a <> b</{t}>", True),
    ("tag_empty_end", "<{t}>a </> b</{t}>", True),
    ("tag_self_close_nonvoid", "<{g}/><{t}/>", True),
    ("tag_script_self_close", '<script src="a.js"/>', False),
    ("tag_name_digit", "<{t}>a<1x>b</1x></{t}>", True),
    ("tag_name_dash", "<-x>b</-x>", True),
    ("tag_name_dot_start", "<.x>b</.x>", True),
    ("tag_name_unicode", "<ü>b</ü>", True),
    ("tag_name_middot_ok", "<x·y>b</x·y>", True),
    ("tag_name_colon_two", "<a:b:c>b</a:b:c>", True),
    ("tag_lt_space", "<{t}>< {t}>b</{t}>", True),
    ("tag_end_missing_gt", "<{t}>a</{t}", True),
    ("tag_start_missing_gt", "<{t} a</{t}>", True),
    ("tag_ul_li_unclosed", "<ul><li>a<li>b</ul>", False),
    ("tag_p_auto_close", "<p>a<div>b</div></p>", False),
    ("tag_table_no_tbody", "<table><tr><td>a</td></tr></table>", False),
    ("tag_option_unclosed", '<select name="s"><option>a<option>b</select>', False),
    ("tag_html_inside_body", '<{t}>a</{t}><html xmlns="http://www.w3.org/1999/xhtml"/>', True),
    ("tag_body_twice", "</body><body><p>a</p>", False),
    # --- entities
    ("ent_nbsp", "<{t}>a&nbsp;b</{t}>", True),
    ("ent_copy", "<{t}>&copy; 2026</{t}>", True),
    ("ent_mdash", "<{t}>a&mdash;b</{t}>", True),
    ("ent_foo", "<{t}>a&foo;b</{t}>", True),
    ("ent_upper_amp", "<{t}>a&AMP;b</{t}>", True),
    ("ent_predefined_ok", "<{t}>&lt;&gt;&amp;&quot;&apos;</{t}>", True),
    ("ent_ncr_ok", "<{t}>&#160;&#xA0;&#65;</{t}>", True),
    ("ent_ncr_zero", "<{t}>a&#0;b</{t}>", True),
    ("ent_ncr_hex_zero", "<{t}>a&#x0;b</{t}>", True),
    ("ent_ncr_control", "<{t}>a&#1;b</{t}>", True),
    ("ent_ncr_c1", "<{t}>a&#128;b</{t}>", True),
    ("ent_ncr_surrogate", "<{t}>a&#xD800;b</{t}>", True),
    ("ent_ncr_fffe", "<{t}>a&#xFFFE;b</{t}>", True),
    ("ent_ncr_too_big", "<{t}>a&#x110000;b</{t}>", True),
    ("ent_ncr_huge", "<{t}>a&#99999999999;b</{t}>", True),
    ("ent_ncr_empty", "<{t}>a&#;b</{t}>", True),
    ("ent_ncr_hex_empty", "<{t}>a&#x;b</{t}>", True),
    ("ent_ncr_no_semicolon", "<{t}>a&#65 b</{t}>", True),
    ("ent_ncr_upper_x", "<{t}>a&#X41;b</{t}>", True),
    ("ent_ncr_bad_digit", "<{t}>a&#12a;b</{t}>", True),
    ("ent_named_no_semicolon", "<{t}>a&nbsp b</{t}>", True),
    ("ent_amp_no_semicolon", "<{t}>a&amp b</{t}>", True),
    ("ent_numeric_name", "<{t}>a&123;b</{t}>", True),
    ("ent_dash_name", "<{t}>a&a-b;b</{t}>", True),
    ("ent_in_attr_nbsp", '<{t} class="a&nbsp;b">a</{t}>', True),
    ("ent_in_attr_foo", '<{t} class="a&foo;b">a</{t}>', True),
    ("ent_in_attr_lt", '<{t} class="&lt;">a</{t}>', True),
    ("ent_in_attr_ncr_zero", '<{t} class="&#0;">a</{t}>', True),
    ("ent_lt_reference_ok", "<{t}>&#60;{t}&#62;</{t}>", True),
    # --- unescaped & and <
    ("amp_bare_space", "<{t}>a & b</{t}>", True),
    ("amp_bare_word", "<{t}>a &b c</{t}>", True),
    ("amp_bare_end", "<{t}>a&</{t}>", True),
    ("amp_double", "<{t}>a && b</{t}>", True),
    ("amp_in_href", '<p><a href="/x?a=1&b=2">x</a></p>', False),
    ("amp_in_href_svg", '<a href="/x?a=1&b=2"><{t}>x</{t}></a>', True),
    ("amp_in_attr_space", '<{t} class="a & b">a</{t}>', True),
    ("amp_in_title", None, False),  # handled below (title in head)
    ("lt_space", "<{t}>a < b</{t}>", True),
    ("lt_digit", "<{t}>a <3 b</{t}>", True),
    ("lt_letter", "<{t}>a<b c</{t}>", True),
    ("lt_double", "<{t}><<{s}>a</{s}></{t}>", True),
    ("lt_in_attr", '<{t} class="a<b">a</{t}>', True),
    ("gt_in_attr_ok", '<{t} class="a>b">a</{t}>', True),
    ("gt_in_text_ok", "<{t}>a > b</{t}>", True),
    ("cdata_end_in_text", "<{t}>a ]]> b</{t}>", True),
    ("lt_bang_text", "<{t}>a <! b</{t}>", True),
    ("lt_question_text", "<{t}>a <? b</{t}>", True),
    ("lt_slash_text", "<{t}>a </ b</{t}>", True),
    # --- script / style content (raw text in HTML, parsed in XML)
    ("script_lt", "<script>if (1 < 2) {}</script>", False),
    ("script_and", "<script>var a = 1 && 2;</script>", False),
    ("script_tag_string", '<script>document.write("<b>x</b>");</script>', False),
    ("script_end_string", "<script>var s = \"</div>\";</script>", False),
    ("script_cdata_ok", "<script>//<![CDATA[\nif (1 < 2) {}\n//]]></script>", False),
    ("script_comment", "<script><!-- \nvar a = 1;\n--></script>", False),
    ("style_child_combinator_ok", "<style>p > b { color: red }</style>", False),
    ("style_lt", "<style>/* < */ p { color: red }</style>", False),
    ("textarea_markup", '<form action="x"><textarea name="t"><b>x</b></textarea></form>', False),
    ("textarea_amp", '<form action="x"><textarea name="t">a & b</textarea></form>', False),
    ("svg_style_lt", "<style>/* < */ rect { fill: red }</style>", True),
    ("svg_script_lt", "<script>if (1 < 2) {}</script>", True),
    # --- duplicate attributes
    ("attr_dup_class", '<{t} class="a" class="b">a</{t}>', True),
    ("attr_dup_id", '<{t} id="a" id="b">a</{t}>', True),
    ("attr_dup_case_ok", '<{t} class="a" CLASS="b">a</{t}>', True),
    ("attr_dup_xml_lang", '<{t} xml:lang="en" xml:lang="fr">a</{t}>', True),
    ("attr_lang_xml_lang_differ", '<p lang="en" xml:lang="fr">a</p>', False),
    ("attr_xml_lang_only", '<p xml:lang="fr">a</p>', False),
    ("attr_dup_ns_expanded", '<{t} xmlns:a="urn:x" xmlns:b="urn:x" a:k="1" b:k="2">a</{t}>', True),
    ("attr_dup_xmlns", '<{t} xmlns:a="urn:x" xmlns:a="urn:y">a</{t}>', True),
    ("attr_dup_default_xmlns", '<{g} xmlns="urn:x" xmlns="urn:y"/>', True),
    # --- unquoted / valueless / malformed attributes
    ("attr_unquoted", "<{t} class=a>a</{t}>", True),
    ("attr_unquoted_num", '<{v} width=10 height="1"/>', True),
    ("attr_unquoted_two", "<{t} class=a b>a</{t}>", True),
    ("attr_no_value_hidden", "<{t} hidden>a</{t}>", True),
    ("attr_no_value_disabled", '<form action="x"><input name="q" disabled/></form>', False),
    ("attr_no_value_selected", '<select name="s"><option selected>a</option></select>', False),
    ("attr_empty_eq", '<{t} class=>a</{t}>', True),
    ("attr_eq_no_name", '<{t} ="x">a</{t}>', True),
    ("attr_quote_mismatch", "<{t} class='a\">a</{t}>", True),
    ("attr_unterminated", '<{t} class="a>a</{t}>', True),
    ("attr_no_space_between", '<{t} class="a"id="b">a</{t}>', True),
    ("attr_space_around_eq_ok", '<{t} class = "a">a</{t}>', True),
    ("attr_single_quotes_ok", "<{t} class='a'>a</{t}>", True),
    ("attr_newline_value", '<{t} class="a\nb">a</{t}>', True),
    ("attr_tab_value", '<{t} title="a\tb">a</{t}>', True),
    ("attr_name_at", '<{t} @click="x">a</{t}>', True),
    ("attr_name_colon_start", '<{t} :class="x">a</{t}>', True),
    ("attr_name_quote", '<{t} x"y="1">a</{t}>', True),
    ("attr_slash_space", '<{t} class="a"/ >a', True),
    ("attr_upper_name", '<{t} CLASS="a">a</{t}>', True),
    ("attr_onclick_upper", '<p onClick="x()">a</p>', False),
    # --- namespaces
    ("ns_undeclared_element", "<foo:bar>a</foo:bar>", True),
    ("ns_undeclared_attr", '<{t} foo:x="1">a</{t}>', True),
    ("ns_xlink_undeclared", '<a xlink:href="#x"><{t}>x</{t}></a>', True),
    ("ns_xlink_declared", '<a xmlns:xlink="http://www.w3.org/1999/xlink" xlink:href="#x"><{t}>x</{t}></a>', True),
    ("ns_svg_prefix_undeclared", "<svg:svg><svg:rect/></svg:svg>", False),
    ("ns_svg_prefix_declared", '<svg:svg xmlns:svg="http://www.w3.org/2000/svg"><svg:rect width="1" height="1"/></svg:svg>', False),
    ("ns_inline_svg_ok", '<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"><rect width="1" height="1"/></svg>', False),
    ("ns_inline_svg_no_xmlns", '<svg width="1" height="1"><rect width="1" height="1"/></svg>', False),
    ("ns_inline_math_ok", '<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi></math>', False),
    ("ns_inline_math_no_xmlns", "<math><mi>x</mi></math>", False),
    ("ns_xml_attr_unknown", '<{t} xml:foo="1">a</{t}>', True),
    ("ns_xml_space", '<{t} xml:space="preserve">a</{t}>', True),
    ("ns_xml_base", '<{t} xml:base="http://example.com/">a</{t}>', True),
    ("ns_xml_id", '<{t} xml:id="a">a</{t}>', True),
    ("ns_bind_xml_wrong", '<{t} xmlns:xml="urn:x">a</{t}>', True),
    ("ns_bind_xml_right", '<{t} xmlns:xml="http://www.w3.org/XML/1998/namespace">a</{t}>', True),
    ("ns_bind_xmlns", '<{t} xmlns:xmlns="urn:x">a</{t}>', True),
    ("ns_prefix_empty_uri", '<{t} xmlns:a="">a</{t}>', True),
    ("ns_reserved_prefix_xmlfoo", '<{t} xmlns:xmlfoo="urn:x" xmlfoo:a="1">a</{t}>', True),
    ("ns_foreign_element", '<x:foo xmlns:x="urn:x">a</x:foo>', True),
    ("ns_foreign_attr", '<{t} xmlns:x="urn:x" x:a="1">a</{t}>', True),
    ("ns_default_foreign_child", '<foo xmlns="urn:x">a</foo>', True),
    ("ns_unprefixed_no_ns_child", '<foo xmlns="">a</foo>', True),
    ("ns_prefixed_xhtml", '<h:p xmlns:h="http://www.w3.org/1999/xhtml">a</h:p>', False),
    ("ns_prefix_undeclared_end", '<x:a xmlns:x="urn:x">a</y:a>', True),
    ("ns_relative_uri", '<foo xmlns="x">a</foo>', True),
    ("ns_attr_xmlns_on_child_wrong", '<{t} xmlns="http://www.w3.org/2000/svg">a</{t}>', False),
    # --- CDATA
    ("cdata_text", "<{t}><![CDATA[a < b & c]]></{t}>", True),
    ("cdata_unclosed", "<{t}><![CDATA[a</{t}>", True),
    ("cdata_lowercase", "<{t}><![cdata[a]]></{t}>", True),
    ("cdata_nested", "<{t}><![CDATA[a<![CDATA[b]]>c]]></{t}>", True),
    ("cdata_in_style", "<style><![CDATA[p { color: red }]]></style>", False),
    ("cdata_in_title", None, False),  # handled below
    # --- PIs in body
    ("pi_php", "<{t}><?php echo 1; ?></{t}>", True),
    ("pi_empty_target", "<{t}><? ?></{t}>", True),
    ("pi_xml_target_body", '<{t}><?xml version="1.0"?></{t}>', True),
    ("pi_xml_upper_target", "<{t}><?XmL x?></{t}>", True),
    ("pi_target_only", "<{t}><?target?></{t}>", True),
    ("pi_unclosed", "<{t}><?target x</{t}>", True),
    ("pi_stylesheet_in_body", '<?xml-stylesheet href="a.css" type="text/css"?>', True),
    # --- comments in body
    ("comment_double_dash", "<!-- a -- b -->", True),
    ("comment_triple_dash_end", "<!-- a --->", True),
    ("comment_dash_gt", "<!--->", True),
    ("comment_empty_ok", "<!---->", True),
    ("comment_bang_end", "<!-- a --!>", True),
    ("comment_short_open", "<!-->", True),
    ("comment_single_dash", "<!- a ->", True),
    ("comment_unclosed", "<!-- a ", True),
    ("comment_in_text_ok", "<{t}>a<!-- c -->b</{t}>", True),
    ("comment_conditional", "<!--[if IE]><p>x</p><![endif]-->", True),
    ("bogus_markup_decl", "<!foo>", True),
    ("doctype_in_body", "<!DOCTYPE html>", True),
    # --- characters
    ("char_nul", "<{t}>a\x00b</{t}>", True),
    ("char_x01", "<{t}>a\x01b</{t}>", True),
    ("char_x08", "<{t}>a\x08b</{t}>", True),
    ("char_x0b", "<{t}>a\x0bb</{t}>", True),
    ("char_x0c", "<{t}>a\x0cb</{t}>", True),
    ("char_x1f", "<{t}>a\x1fb</{t}>", True),
    ("char_x7f", "<{t}>a\x7fb</{t}>", True),
    ("char_c1_x85", "<{t}>a\u0085b</{t}>", True),
    ("char_c1_x9f", "<{t}>a\u009fb</{t}>", True),
    ("char_cr", "<{t}>a\rb</{t}>", True),
    ("char_crlf", "<{t}>a\r\nb</{t}>", True),
    ("char_fffe", "<{t}>a￾b</{t}>", True),
    ("char_ffff", "<{t}>a￿b</{t}>", True),
    ("char_fdd0", "<{t}>a﷐b</{t}>", True),
    ("char_1fffe", "<{t}>a\U0001fffeb</{t}>", True),
    ("char_pua_ok", "<{t}>ab</{t}>", True),
    ("char_astral_ok", "<{t}>a\U0001f600b</{t}>", True),
    ("char_nul_in_attr", '<{t} title="a\x00b">a</{t}>', True),
    ("char_x01_in_attr", '<{t} title="a\x01b">a</{t}>', True),
    ("char_fffe_in_attr", '<{t} title="a￾b">a</{t}>', True),
    ("char_x01_in_comment", "<!-- a\x01b -->", True),
    ("char_x01_in_cdata", "<{t}><![CDATA[a\x01b]]></{t}>", True),
    ("char_c1_in_attr", '<{t} title="a\u0080b">a</{t}>', True),
    ("char_nbsp_raw_ok", "<{t}>a b</{t}>", True),
    ("char_bom_mid", "<{t}>a﻿b</{t}>", True),
    ("char_line_sep", "<{t}>a b</{t}>", True),
]

# Raw byte cases inside the body: (name, bytes snippet, portable)
BODY_BYTES = [
    ("bytes_ff", b"<{t}>a\xffb</{t}>", True),
    ("bytes_lone_lead", b"<{t}>a\xc3b</{t}>", True),
    ("bytes_lone_cont", b"<{t}>a\x80b</{t}>", True),
    ("bytes_overlong", b"<{t}>a\xc0\xafb</{t}>", True),
    ("bytes_latin1_e_acute", b"<{t}>caf\xe9</{t}>", True),
    ("bytes_surrogate_utf8", b"<{t}>a\xed\xa0\x80b</{t}>", True),
    ("bytes_above_10ffff", b"<{t}>a\xf4\x90\x80\x80b</{t}>", True),
    ("bytes_five_byte", b"<{t}>a\xf8\x88\x80\x80\x80b</{t}>", True),
    ("bytes_cp1252_quote", b"<{t}>\x93quoted\x94</{t}>", True),
    ("bytes_in_attr", b'<{t} title="a\xffb">a</{t}>', True),
    ("bytes_in_name", b"<{t}>a<x\xff>b</x\xff></{t}>", True),
]


def fill(snippet, tpl):
    """Swap {t}/{g}/{v}/{s}/{T} for the template's element names."""
    for key in ("t", "g", "v", "s"):
        snippet = snippet.replace("{" + key + "}", tpl[key])
    return snippet.replace("{T}", tpl["t"].upper())


def fill_b(snippet, tpl):
    for key in ("t", "g", "v", "s"):
        snippet = snippet.replace(b"{" + key.encode() + b"}", tpl[key].encode())
    return snippet


def doc(tpl, body="", prolog="", tail="", decl=True):
    return (DECL if decl else "") + prolog + tpl["open"] + body + tpl["close"] + tail


def html_root(attrs, head="<head><title>T</title></head>", body="<body><p>a</p></body>"):
    return f"<html{attrs}>{head}{body}</html>\n"


def doc_cases(tpl):
    """Whole-document cases. Return list of (name, bytes, portable)."""
    is_svg = tpl["ext"] == "svg"
    u = lambda s: s.encode("utf-8")
    d = lambda **kw: u(doc(tpl, **kw))
    t = tpl["t"]
    body = f"<{t}>café</{t}>"
    c = []
    add = lambda name, data, portable=True: c.append((name, data, portable))

    # baseline
    add("base_valid", d(body=f"<{t}>a</{t}>"))
    add("base_no_decl", d(body=f"<{t}>a</{t}>", decl=False))
    if not is_svg:
        add("base_no_lang", u(DECL + html_root(' xmlns="http://www.w3.org/1999/xhtml"')), False)
        add("base_html5_doctype", u(DECL + "<!DOCTYPE html>\n" + html_root(' xmlns="http://www.w3.org/1999/xhtml" lang="en"')), False)
        add("base_no_title", u(DECL + html_root(' xmlns="http://www.w3.org/1999/xhtml" lang="en"', head="<head></head>")), False)
        add("amp_in_title", u(DECL + html_root(' xmlns="http://www.w3.org/1999/xhtml" lang="en"', head="<head><title>a & b</title></head>")), False)
        add("cdata_in_title", u(DECL + html_root(' xmlns="http://www.w3.org/1999/xhtml" lang="en"', head="<head><title><![CDATA[a<b]]></title></head>")), False)
        add("meta_charset_mismatch", u(DECL + html_root(' xmlns="http://www.w3.org/1999/xhtml" lang="en"', head='<head><meta charset="iso-8859-1"/><title>T</title></head>')), False)
        add("meta_charset_utf8", u(DECL + html_root(' xmlns="http://www.w3.org/1999/xhtml" lang="en"', head='<head><meta charset="utf-8"/><title>T</title></head>')), False)
        add("meta_http_equiv_ct", u(DECL + html_root(' xmlns="http://www.w3.org/1999/xhtml" lang="en"', head='<head><meta http-equiv="Content-Type" content="text/html; charset=utf-8"/><title>T</title></head>')), False)

    # --- root namespace
    if is_svg:
        roots = [
            ("root_no_xmlns", '<svg viewBox="0 0 10 10"><rect width="1" height="1"/></svg>'),
            ("root_wrong_xmlns", '<svg xmlns="http://www.w3.org/2000/svg/"><rect width="1" height="1"/></svg>'),
            ("root_xhtml_xmlns", '<svg xmlns="http://www.w3.org/1999/xhtml"><rect width="1" height="1"/></svg>'),
            ("root_empty_xmlns", '<svg xmlns=""><rect width="1" height="1"/></svg>'),
            ("root_upper", '<SVG xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1"/></SVG>'),
            ("root_html_in_svg_doc", html_root(' xmlns="http://www.w3.org/1999/xhtml" lang="en"')),
            ("root_g", '<g xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1"/></g>'),
            ("root_prefixed", '<s:svg xmlns:s="http://www.w3.org/2000/svg"><s:rect width="1" height="1"/></s:svg>'),
            ("root_foreign", '<foo xmlns="urn:x"/>'),
            ("root_no_ns_foo", "<foo/>"),
            ("root_svg_version", '<svg xmlns="http://www.w3.org/2000/svg" version="1.1" baseProfile="full"><rect width="1" height="1"/></svg>'),
            ("root_xlink_ok", '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><use xlink:href="#a"/></svg>'),
        ]
    else:
        roots = [
            ("root_no_xmlns", html_root(' lang="en"')),
            ("root_wrong_xmlns_slash", html_root(' xmlns="http://www.w3.org/1999/xhtml/" lang="en"')),
            ("root_wrong_xmlns_case", html_root(' xmlns="HTTP://www.w3.org/1999/xhtml" lang="en"')),
            ("root_empty_xmlns", html_root(' xmlns="" lang="en"')),
            ("root_svg_xmlns_on_html", html_root(' xmlns="http://www.w3.org/2000/svg" lang="en"')),
            ("root_upper", '<HTML xmlns="http://www.w3.org/1999/xhtml" lang="en"><head><title>T</title></head><body><p>a</p></body></HTML>\n'),
            ("root_body_only", '<body xmlns="http://www.w3.org/1999/xhtml"><p>a</p></body>\n'),
            ("root_p_only", '<p xmlns="http://www.w3.org/1999/xhtml">a</p>\n'),
            ("root_foo_no_ns", "<foo>a</foo>\n"),
            ("root_foo_ns", '<foo xmlns="urn:x">a</foo>\n'),
            ("root_prefixed_html", '<h:html xmlns:h="http://www.w3.org/1999/xhtml" lang="en"><h:head><h:title>T</h:title></h:head><h:body><h:p>a</h:p></h:body></h:html>\n'),
            ("root_svg_in_xhtml_doc", '<svg xmlns="http://www.w3.org/2000/svg"><rect width="1" height="1"/></svg>\n'),
            ("root_math_in_xhtml_doc", '<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi></math>\n'),
            ("root_no_head", '<html xmlns="http://www.w3.org/1999/xhtml" lang="en"><body><p>a</p></body></html>\n'),
            ("root_no_body", '<html xmlns="http://www.w3.org/1999/xhtml" lang="en"><head><title>T</title></head></html>\n'),
            ("root_body_before_head", '<html xmlns="http://www.w3.org/1999/xhtml" lang="en"><body><p>a</p></body><head><title>T</title></head></html>\n'),
            ("root_text_in_html", '<html xmlns="http://www.w3.org/1999/xhtml" lang="en">x<head><title>T</title></head><body><p>a</p></body></html>\n'),
            ("root_xml_lang_only", '<html xmlns="http://www.w3.org/1999/xhtml" xml:lang="en"><head><title>T</title></head><body><p>a</p></body></html>\n'),
            ("root_lang_xml_lang_differ", '<html xmlns="http://www.w3.org/1999/xhtml" lang="en" xml:lang="fr"><head><title>T</title></head><body><p>a</p></body></html>\n'),
        ]
    for name, root in roots:
        add(name, u(DECL + root), True)

    # --- XML declaration variants
    decls = [
        ("decl_v10_single_quotes", "<?xml version='1.0' encoding='UTF-8'?>\n"),
        ("decl_v11", '<?xml version="1.1" encoding="UTF-8"?>\n'),
        ("decl_v20", '<?xml version="2.0" encoding="UTF-8"?>\n'),
        ("decl_v_empty", '<?xml version="" encoding="UTF-8"?>\n'),
        ("decl_no_version", '<?xml encoding="UTF-8"?>\n'),
        ("decl_version_only", '<?xml version="1.0"?>\n'),
        ("decl_enc_lower", '<?xml version="1.0" encoding="utf-8"?>\n'),
        ("decl_enc_utf8_alias", '<?xml version="1.0" encoding="utf8"?>\n'),
        ("decl_enc_latin1", '<?xml version="1.0" encoding="ISO-8859-1"?>\n'),
        ("decl_enc_win1252", '<?xml version="1.0" encoding="windows-1252"?>\n'),
        ("decl_enc_utf16", '<?xml version="1.0" encoding="UTF-16"?>\n'),
        ("decl_enc_ascii", '<?xml version="1.0" encoding="US-ASCII"?>\n'),
        ("decl_enc_bogus", '<?xml version="1.0" encoding="bogus-enc"?>\n'),
        ("decl_enc_empty", '<?xml version="1.0" encoding=""?>\n'),
        ("decl_standalone_yes", '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'),
        ("decl_standalone_no", '<?xml version="1.0" encoding="UTF-8" standalone="no"?>\n'),
        ("decl_standalone_maybe", '<?xml version="1.0" encoding="UTF-8" standalone="maybe"?>\n'),
        ("decl_order_wrong", '<?xml encoding="UTF-8" version="1.0"?>\n'),
        ("decl_standalone_before_enc", '<?xml version="1.0" standalone="yes" encoding="UTF-8"?>\n'),
        ("decl_unknown_pseudo_attr", '<?xml version="1.0" foo="bar"?>\n'),
        ("decl_upper", '<?XML version="1.0"?>\n'),
        ("decl_leading_space", ' <?xml version="1.0" encoding="UTF-8"?>\n'),
        ("decl_leading_newline", '\n<?xml version="1.0" encoding="UTF-8"?>\n'),
        ("decl_after_comment", '<!-- c -->\n<?xml version="1.0" encoding="UTF-8"?>\n'),
        ("decl_twice", '<?xml version="1.0"?>\n<?xml version="1.0"?>\n'),
        ("decl_space_after_qm", '<? xml version="1.0"?>\n'),
        ("decl_unclosed", '<?xml version="1.0" encoding="UTF-8"\n'),
        ("decl_no_space_attrs", '<?xml version="1.0"encoding="UTF-8"?>\n'),
    ]
    for name, decl_text in decls:
        add(name, u(decl_text + tpl["open"] + body + tpl["close"]))

    # --- DOCTYPE variants
    root_name = "svg" if is_svg else "html"
    doctypes = [
        ("doctype_html5", "<!DOCTYPE html>\n"),
        ("doctype_lower", "<!doctype html>\n"),
        ("doctype_legacy_compat", '<!DOCTYPE html SYSTEM "about:legacy-compat">\n'),
        ("doctype_xhtml10_strict", '<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Strict//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-strict.dtd">\n'),
        ("doctype_xhtml10_trans", '<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Transitional//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd">\n'),
        ("doctype_xhtml11", '<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd">\n'),
        ("doctype_html401", '<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4.01//EN" "http://www.w3.org/TR/html4/strict.dtd">\n'),
        ("doctype_svg11", '<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">\n'),
        ("doctype_external_system", '<!DOCTYPE html SYSTEM "http://example.invalid/x.dtd">\n'),
        ("doctype_wrong_root", "<!DOCTYPE foo>\n"),
        ("doctype_twice", "<!DOCTYPE html>\n<!DOCTYPE html>\n"),
        ("doctype_unclosed", "<!DOCTYPE html\n"),
        ("doctype_public_no_system", '<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Strict//EN">\n'),
        ("subset_entity", f'<!DOCTYPE {root_name} [<!ENTITY foo "bar">]>\n'),
        ("subset_entity_markup", f'<!DOCTYPE {root_name} [<!ENTITY foo "<{tpl["s"]}>x</{tpl["s"]}>">]>\n'),
        ("subset_entity_recursive", f'<!DOCTYPE {root_name} [<!ENTITY a "&b;"><!ENTITY b "&a;">]>\n'),
        ("subset_entity_nested3", f'<!DOCTYPE {root_name} [<!ENTITY a "x"><!ENTITY b "&a;&a;&a;"><!ENTITY c "&b;&b;&b;">]>\n'),
        ("subset_entity_external", f'<!DOCTYPE {root_name} [<!ENTITY ext SYSTEM "http://example.invalid/x.ent">]>\n'),
        ("subset_attlist_default", f'<!DOCTYPE {root_name} [<!ATTLIST {tpl["t"]} class CDATA "dflt">]>\n'),
        ("subset_attlist_id", f'<!DOCTYPE {root_name} [<!ATTLIST {tpl["t"]} foo ID #IMPLIED>]>\n'),
        ("subset_element", f'<!DOCTYPE {root_name} [<!ELEMENT {root_name} ANY>]>\n'),
        ("subset_param_entity", f'<!DOCTYPE {root_name} [<!ENTITY % p "x"> %p;]>\n'),
        ("subset_param_entity_ext", f'<!DOCTYPE {root_name} [<!ENTITY % p SYSTEM "http://example.invalid/x.dtd"> %p;]>\n'),
        ("subset_unclosed", f'<!DOCTYPE {root_name} [<!ENTITY foo "bar">\n'),
        ("subset_bad_decl", f'<!DOCTYPE {root_name} [<!FOO bar>]>\n'),
        ("subset_comment_pi", f'<!DOCTYPE {root_name} [<!-- c --><?pi x?>]>\n'),
        ("subset_nbsp_decl", f'<!DOCTYPE {root_name} [<!ENTITY nbsp "&#160;">]>\n'),
        ("doctype_nbsp_xhtml10", '<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Strict//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-strict.dtd">\n'),
        ("doctype_after_root_comment", "<!-- c -->\n<!DOCTYPE html>\n"),
    ]
    entity_bodies = {
        "subset_entity": f"<{t}>&foo;</{t}>",
        "subset_entity_markup": f"<{t}>&foo;</{t}>",
        "subset_entity_recursive": f"<{t}>&a;</{t}>",
        "subset_entity_nested3": f"<{t}>&c;</{t}>",
        "subset_entity_external": f"<{t}>&ext;</{t}>",
        "subset_attlist_id": f'<{t} foo="x">a</{t}>',
        "subset_nbsp_decl": f"<{t}>a&nbsp;b</{t}>",
        "doctype_nbsp_xhtml10": f"<{t}>a&nbsp;b</{t}>",
        "doctype_external_system": f"<{t}>a&nbsp;b</{t}>",
        "doctype_xhtml11": f"<{t}>a&nbsp;b</{t}>",
    }
    for name, dt in doctypes:
        add(name, u(DECL + dt + tpl["open"] + entity_bodies.get(name, body) + tpl["close"]))
    add("doctype_after_root", u(DECL + tpl["open"] + body + tpl["close"] + "<!DOCTYPE html>\n"))
    add("doctype_no_decl", u("<!DOCTYPE html>\n" + tpl["open"] + body + tpl["close"]))

    # --- BOM and encodings
    full = doc(tpl, body=body)
    nodecl = doc(tpl, body=body, decl=False)
    bom = b"\xef\xbb\xbf"
    add("bom_utf8_decl", bom + u(full))
    add("bom_utf8_no_decl", bom + u(nodecl))
    add("bom_utf8_decl_latin1", bom + u('<?xml version="1.0" encoding="ISO-8859-1"?>\n' + tpl["open"] + body + tpl["close"]))
    add("bom_double", bom + bom + u(full))
    add("bom_utf16le", b"\xff\xfe" + ('<?xml version="1.0" encoding="UTF-16"?>\n' + tpl["open"] + body + tpl["close"]).encode("utf-16-le"))
    add("bom_utf16be", b"\xfe\xff" + ('<?xml version="1.0" encoding="UTF-16"?>\n' + tpl["open"] + body + tpl["close"]).encode("utf-16-be"))
    add("utf16le_no_bom", ('<?xml version="1.0" encoding="UTF-16"?>\n' + tpl["open"] + body + tpl["close"]).encode("utf-16-le"))
    add("latin1_declared_latin1", ('<?xml version="1.0" encoding="ISO-8859-1"?>\n' + tpl["open"] + body + tpl["close"]).encode("latin-1"))
    add("latin1_bytes_utf8_decl", ('<?xml version="1.0" encoding="UTF-8"?>\n' + tpl["open"] + body + tpl["close"]).encode("latin-1"))
    add("latin1_bytes_no_decl", (tpl["open"] + body + tpl["close"]).encode("latin-1"))
    add("bytes_truncated_end", u(full)[:-1].rstrip(b"\n>") + b"\xc3")

    # --- prolog / epilog
    add("pi_stylesheet_ok", u(DECL + '<?xml-stylesheet href="a.css" type="text/css"?>\n' + tpl["open"] + body + tpl["close"]))
    add("pi_stylesheet_xsl", u(DECL + '<?xml-stylesheet href="a.xsl" type="text/xsl"?>\n' + tpl["open"] + body + tpl["close"]))
    add("pi_stylesheet_no_href", u(DECL + '<?xml-stylesheet type="text/css"?>\n' + tpl["open"] + body + tpl["close"]))
    add("pi_stylesheet_bad_pseudo", u(DECL + "<?xml-stylesheet href=a.css?>\n" + tpl["open"] + body + tpl["close"]))
    add("pi_stylesheet_after_root", u(DECL + tpl["open"] + body + tpl["close"] + '<?xml-stylesheet href="a.css" type="text/css"?>\n'))
    add("pi_before_decl", u('<?foo x?>\n' + DECL + tpl["open"] + body + tpl["close"]))
    add("epilog_text", u(full + "trailing text\n"))
    add("epilog_element", u(full + f"<{t}>x</{t}>\n"))
    add("epilog_ws_ok", u(full + "\n\n  \n"))
    add("epilog_comment_ok", u(full + "<!-- c -->\n"))
    add("epilog_pi_ok", u(full + "<?foo x?>\n"))
    add("epilog_entity", u(full + "&amp;\n"))
    add("epilog_cdata", u(full + "<![CDATA[x]]>\n"))
    add("prolog_text", u(DECL + "text\n" + tpl["open"] + body + tpl["close"]))
    add("prolog_entity", u(DECL + "&amp;" + tpl["open"] + body + tpl["close"]))
    add("prolog_cdata", u(DECL + "<![CDATA[x]]>" + tpl["open"] + body + tpl["close"]))
    add("prolog_comment_ok", u(DECL + "<!-- c -->\n" + tpl["open"] + body + tpl["close"]))
    add("two_roots", u(full + tpl["open"] + body + tpl["close"]))
    add("root_not_closed", u(DECL + tpl["open"] + body))
    add("root_close_missing_last", u(full.rstrip("\n")[: -len(tpl["close"].strip().split("<")[-1]) - 1]))

    # --- empty and near-empty
    add("empty_doc", b"")
    add("empty_ws", b"   \n\t\n")
    add("empty_decl_only", u(DECL))
    add("empty_doctype_only", u(DECL + "<!DOCTYPE html>\n"))
    add("empty_comment_only", u("<!-- c -->\n"))
    add("empty_bom_only", bom)
    add("empty_text_only", b"hello")
    return c


def render(tpl):
    out = []
    for name, snippet, portable in BODY:
        if snippet is None or (tpl["ext"] == "svg" and not portable):
            continue
        out.append((name, doc(tpl, body=fill(snippet, tpl)).encode("utf-8")))
    for name, snippet, portable in BODY_BYTES:
        if tpl["ext"] == "svg" and not portable:
            continue
        open_close = (DECL + tpl["open"]).encode(), tpl["close"].encode()
        out.append((name, open_close[0] + fill_b(snippet, tpl) + open_close[1]))
    out.extend((name, data) for name, data, _ in doc_cases(tpl))
    return out


def main():
    if CORPUS.exists():
        shutil.rmtree(CORPUS)
    xhtml = render(XHTML)
    svg_all = render(SVG)
    # SVG variants: every body-level case is portable by construction; keep ~150 of the
    # cases that matter most at XML level (prolog/epilog/encoding first, then body samples).
    svg_first = [c for c in svg_all if not c[0].startswith(("tag_", "ent_", "attr_", "char_", "ns_", "comment_", "amp_", "lt_", "cdata_", "pi_", "bytes_"))]
    svg_rest = [c for c in svg_all if c not in svg_first]
    svg = svg_first + svg_rest[:: max(1, len(svg_rest) // max(1, 150 - len(svg_first)))]
    for tpl, cases in ((XHTML, xhtml), (SVG, svg)):
        folder = CORPUS / tpl["ext"]
        folder.mkdir(parents=True)
        names = set()
        for name, data in cases:
            assert name not in names, name
            names.add(name)
            (folder / f"{name}.{tpl['ext']}").write_bytes(data)
    print(f"xhtml: {len(xhtml)}  svg: {len(svg)}")


if __name__ == "__main__":
    main()
