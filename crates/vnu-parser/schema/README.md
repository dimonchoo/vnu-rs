# Vendored RELAX NG schemas

Copied unchanged from `validator/validator` (`schema/`, commit
a0cdb41cb57feb11d0de4c090d3999f1419bbeee, 2026-11-28), keeping its layout:

- `.drivers/html5-all.rnc`, `.drivers/html5.rnc`, `.drivers/html5-svg-mathml.rnc`,
  `.drivers/legacy.rnc`, `.drivers/xhtml5-all.rnc`, `.drivers/xhtml5-svg-mathml.rnc`,
  `.drivers/svg-xhtml5-rdf-mathml.rnc`, `.drivers/rdf.rnc`
- `html5/`, `svg11/`, `mml3/`, `its2/`

`build.rs` parses them at build time and embeds the compiled schema. It lays the files
out like upstream's `build/build.py` (`buildSchemaDrivers`) does: `.drivers/html5-all.rnc`
is the root (`http://s.validator.nu/html5-all.rnc`, preset 3 "HTML + SVG + MathML +
RDFa", which v.Nu picks for `text/html`), `legacy.rnc` and the ITS files are read as
if copied into `html5/`, and `html5/html5full-rdfa.rnc` is generated the same way
(`buildSchemaDriverHtml5NoMicrodata`, `buildSchemaDriverHtml5`,
`buildSchemaDriverHtml5RDFa`).

Two more roots are compiled the same way: `.drivers/xhtml5-all.rnc` (preset 7, which
v.Nu picks for the XHTML namespace) and `.drivers/svg-xhtml5-rdf-mathml.rnc` (the SVG
namespace preset). Their `html5/xhtml5full-xhtml.rnc` and `html5/xhtml5full-xhtml-rdfa.rnc`
are generated like `buildSchemaDriverXhtml5xhtml` and `buildSchemaDriverXhtml5xhtmlRDFa`,
and `.drivers/rdf.rnc` is read as `rdf/rdf.rnc`.

To update, copy the same files from a newer upstream checkout and update the commit
above. Licenses: `LICENSE` (validator, MIT) and `html5/LICENSE`.
