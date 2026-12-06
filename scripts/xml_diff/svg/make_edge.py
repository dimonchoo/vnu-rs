"""Write the hand-made SVG edge cases to corpus/edge/ and copy the 2 upstream SVG tests to corpus/upstream/.

Usage: python3 scripts/xml_diff/svg/make_edge.py
"""
import os
import pathlib
import shutil

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / "corpus"
UPSTREAM = pathlib.Path(os.environ.get("VNU_UPSTREAM_TESTS", "/Users/dmytrobuhaiov/DevTools/validator-upstream/tests"))
UPSTREAM_SVG = ["svg/stoplight-titles-compatibility.svg", "html/attributes/lang/missing-lang-attribute-non-html-isvalid.svg"]

NS = 'xmlns="http://www.w3.org/2000/svg"'
XL = 'xmlns:xlink="http://www.w3.org/1999/xlink"'
XH = 'xmlns="http://www.w3.org/1999/xhtml"'
MML = 'xmlns="http://www.w3.org/1998/Math/MathML"'

CASES = {
    # Namespaces
    "ns-missing": '<svg viewBox="0 0 10 10"><rect width="1" height="1"/></svg>',
    "ns-xhtml-root": f'<svg {XH} viewBox="0 0 10 10"><rect width="1" height="1"/></svg>',
    "ns-xlink-undeclared": f'<svg {NS}><defs><circle id="c" r="1"/></defs><use xlink:href="#c"/></svg>',
    "ns-xlink-declared": f'<svg {NS} {XL}><defs><circle id="c" r="1"/></defs><use xlink:href="#c"/></svg>',
    "ns-href-svg2": f'<svg {NS}><defs><circle id="c" r="1"/></defs><use href="#c"/></svg>',
    # foreignObject, XHTML, MathML
    "fo-xhtml-valid": f'<svg {NS} width="100" height="100"><foreignObject width="100" height="100">'
                      f'<div {XH}><p>Hello <b>world</b></p></div></foreignObject></svg>',
    "fo-xhtml-bad-nesting": f'<svg {NS}><foreignObject width="10" height="10">'
                            f'<p {XH}><div>block in p</div></p></foreignObject></svg>',
    "fo-xhtml-no-ns": f'<svg {NS}><foreignObject width="10" height="10"><div><p>svg-ns div</p></div>'
                      '</foreignObject></svg>',
    "fo-xhtml-bad-attr": f'<svg {NS}><foreignObject width="10" height="10">'
                         f'<div {XH} align="center"><img src="a.png"/></div></foreignObject></svg>',
    "fo-mathml": f'<svg {NS}><foreignObject width="10" height="10"><math {MML}><mi>x</mi><mo>+</mo>'
                 '<mn>1</mn></math></foreignObject></svg>',
    "mathml-direct": f'<svg {NS}><math {MML}><mi>x</mi></math></svg>',
    "xhtml-direct-in-g": f'<svg {NS}><g><p {XH}>html outside foreignObject</p></g></svg>',
    # Attribute values
    "attr-bad-length": f'<svg {NS}><rect width="abc" height="-5" x="1px2"/></svg>',
    "attr-bad-color": f'<svg {NS}><rect width="1" height="1" fill="notacolor" stroke="#12"/></svg>',
    "attr-bad-viewbox": f'<svg {NS} viewBox="0 0 10"><rect width="1" height="1"/></svg>',
    "attr-bad-path": f'<svg {NS}><path d="M 0 0 Q oops"/></svg>',
    "attr-unknown": f'<svg {NS}><rect width="1" height="1" foo="1" data-x="2"/></svg>',
    "attr-duplicate-id": f'<svg {NS}><rect id="a" width="1" height="1"/><circle id="a" r="1"/></svg>',
    "attr-bad-id": f'<svg {NS}><rect id="has space" width="1" height="1"/><g id=""/></svg>',
    "attr-xml-lang-only": f'<svg {NS} xml:lang="en"><title>T</title></svg>',
    "attr-lang-only": f'<svg {NS} lang="en"><title>T</title></svg>',
    "attr-aria-role": f'<svg {NS} role="img" aria-label="Logo"><title>Logo</title>'
                      '<g role="bogus" aria-hidden="maybe"/></svg>',
    "attr-style-bad-css": f'<svg {NS}><rect width="1" height="1" style="fill: red; color: ;; foo"/></svg>',
    "attr-tabindex": f'<svg {NS}><a tabindex="x"><rect width="1" height="1"/></a></svg>',
    # Elements
    "el-unknown": f'<svg {NS}><foo/><rect width="1" height="1"><bar/></rect></svg>',
    "el-svg2-only": f'<svg {NS}><mesh/><hatch/><solidcolor/></svg>',
    "el-title-desc": f'<svg {NS}><title>Chart</title><desc>A bar chart.</desc><rect width="1" height="1"/></svg>',
    "el-title-twice": f'<svg {NS}><title>One</title><title>Two</title></svg>',
    "el-title-late": f'<svg {NS}><rect width="1" height="1"/><title>Late</title></svg>',
    "el-animate": f'<svg {NS}><rect width="1" height="1"><animate attributeName="x" from="0" to="10" dur="1s"/>'
                  '</rect></svg>',
    "el-nested-svg": f'<svg {NS}><svg x="1" y="1" width="5" height="5"><rect width="1" height="1"/></svg></svg>',
    "el-script-style-cdata": f'<svg {NS}><style><![CDATA[rect > a {{ fill: red }}]]></style>'
                             '<script><![CDATA[if (1 < 2) {}]]></script></svg>',
    # Metadata
    "meta-rdf-dc": f'<svg {NS}><metadata><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" '
                   'xmlns:dc="http://purl.org/dc/elements/1.1/"><rdf:Description rdf:about="">'
                   '<dc:title>Logo</dc:title><dc:creator>Me</dc:creator></rdf:Description></rdf:RDF></metadata></svg>',
    "meta-inkscape": f'<svg {NS} xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" '
                     'xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd" '
                     'xmlns:cc="http://creativecommons.org/ns#" xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" '
                     'inkscape:version="1.0" sodipodi:docname="a.svg"><sodipodi:namedview id="nv" pagecolor="#fff"/>'
                     '<metadata><rdf:RDF><cc:Work rdf:about=""><cc:license rdf:resource="x"/></cc:Work></rdf:RDF>'
                     '</metadata><g inkscape:label="Layer 1" inkscape:groupmode="layer"/></svg>',
    "meta-foreign-ns-element": f'<svg {NS}><x:thing xmlns:x="urn:x"/></svg>',
    # Well-formedness and prolog
    "wf-unclosed": f'<svg {NS}><g><rect width="1" height="1"></svg>',
    "wf-entity-nbsp": f'<svg {NS}><text>a&nbsp;b</text></svg>',
    "wf-unquoted-attr": f'<svg {NS}><rect width=1 height="1"/></svg>',
    "wf-duplicate-attr": f'<svg {NS}><rect width="1" width="2" height="1"/></svg>',
    "wf-raw-lt-in-script": f'<svg {NS}><script>if (1 < 2) {{}}</script></svg>',
    "wf-trailing-junk": f'<svg {NS}><rect width="1" height="1"/></svg>junk',
    "wf-uppercase-tag": f'<svg {NS}><RECT width="1" height="1"></RECT></svg>',
    "prolog-decl-doctype": '<?xml version="1.0" encoding="UTF-8" standalone="no"?>\n'
                           '<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" '
                           '"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">\n'
                           f'<svg {NS} version="1.1"><rect width="1" height="1"/></svg>',
    "prolog-internal-entity": '<?xml version="1.0"?>\n<!DOCTYPE svg [<!ENTITY c "#f00">]>\n'
                              f'<svg {NS}><rect width="1" height="1" fill="&c;"/></svg>',
    "prolog-bom": '﻿' + f'<svg {NS}><rect width="1" height="1"/></svg>',
    "empty": "",
}


def main():
    edge = OUT / "edge"
    edge.mkdir(parents=True, exist_ok=True)
    for name, text in CASES.items():
        (edge / f"{name}.svg").write_text(text, encoding="utf-8")
    up = OUT / "upstream"
    up.mkdir(parents=True, exist_ok=True)
    for rel in UPSTREAM_SVG:
        shutil.copyfile(UPSTREAM / rel, up / pathlib.Path(rel).name)
    print(f"edge {len(CASES)}, upstream {len(UPSTREAM_SVG)}")


if __name__ == "__main__":
    main()
