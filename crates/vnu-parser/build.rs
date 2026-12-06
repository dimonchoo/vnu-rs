//! Parses the vendored RELAX NG schemas (`schema/`, see its README) and writes the
//! compiled forms to `$OUT_DIR` for `include_bytes!`: `html5.rngc` from
//! `http://s.validator.nu/html5-all.rnc` (v.Nu's schema for `text/html`), `xhtml5.rngc`
//! from `xhtml5-all.rnc` (`application/xhtml+xml`) and `svg.rngc` from
//! `svg-xhtml5-rdf-mathml.rnc` (`image/svg+xml`).

use std::path::{Path, PathBuf};

/// `schemaDriverNamespace` from upstream `build/build.py`.
const NAMESPACE: &str = "default namespace = \"http://www.w3.org/1999/xhtml\"\n";

/// `schemaDriverToggle_Html5`.
const TOGGLE_HTML5: &str = r#"include "common.rnc" {
        XMLonly = notAllowed
        HTMLonly = empty
        v5only = empty
        nonHTMLizable = notAllowed
        nonRoundtrippable = notAllowed
}
"#;

/// `schemaDriverToggle_Xhtml5xhtml`.
const TOGGLE_XHTML5XHTML: &str = r#"include "common.rnc" {
        XMLonly = empty
        HTMLonly = notAllowed
        v5only = empty
}
"#;

/// `schemaDriverBase` and `schemaDriverHtml5NoMicrodata`.
const DRIVER_BODY: &str = r#"start = html.elem
include "phrase.rnc"
include "block.rnc"
include "sectional.rnc"
include "revision.rnc"
include "embed.rnc"
include "core-scripting.rnc"
include "structural.rnc"
include "ruby.rnc"
include "media.rnc"
include "tables.rnc"
include "form-datatypes.rnc"
include "web-forms.rnc"
include "web-forms2.rnc"
include "web-components.rnc"
include "applications.rnc"
include "data.rnc"
include "legacy.rnc"
include "aria.rnc"
include "meta.rnc" {
        html.inner =
            (    head.elem
            ,    (    body.elem
                 |    frameset.elem
                 )
            )
}
"#;

/// The drivers `build.py` generates into `html5/` (`buildSchemaDriverHtml5RDFa`,
/// `buildSchemaDriverXhtml5xhtml`, `buildSchemaDriverXhtml5xhtmlRDFa`).
fn generated_driver(uri: &str) -> Option<String> {
    const MICRODATA: &str = "include \"microdata.rnc\"\n";
    const RDFA: &str = "include \"rdfa.rnc\"\n";
    const ITS: &str = "include \"its20-html5.rnc\"\ncommon.attrs &= its-html-attributes\n";
    let xhtml5full = || format!("{NAMESPACE}{TOGGLE_XHTML5XHTML}{DRIVER_BODY}{MICRODATA}");
    match uri {
        "html5/html5full-rdfa.rnc" => Some(format!(
            "{NAMESPACE}{TOGGLE_HTML5}{DRIVER_BODY}{ITS}{MICRODATA}{RDFA}"
        )),
        "html5/xhtml5full-xhtml.rnc" => Some(xhtml5full()),
        "html5/xhtml5full-xhtml-rdfa.rnc" => Some(format!("{}{RDFA}", xhtml5full())),
        _ => None,
    }
}

/// Where a file of upstream's `build/schema` comes from in `schema/`.
fn source_path(schema_dir: &Path, build_path: &str) -> Option<PathBuf> {
    let mapped = match build_path {
        "html5-all.rnc"
        | "html5-svg-mathml.rnc"
        | "xhtml5-all.rnc"
        | "xhtml5-svg-mathml.rnc"
        | "svg-xhtml5-rdf-mathml.rnc" => format!(".drivers/{build_path}"),
        "rdf/rdf.rnc" => ".drivers/rdf.rnc".to_string(),
        "html5/legacy.rnc" => ".drivers/legacy.rnc".to_string(),
        "html5/its20-html5.rnc" | "html5/its20-html5-types.rnc" => {
            format!("its2/{}", &build_path["html5/".len()..])
        }
        other => other.to_string(),
    };
    let path = schema_dir.join(mapped);
    path.is_file().then_some(path)
}

/// Resolves `href` against `base` (both `build/schema`-relative paths).
fn resolve(href: &str, base: &str) -> String {
    let mut parts: Vec<&str> = match base.rfind('/') {
        Some(i) => base[..i].split('/').collect(),
        None => Vec::new(),
    };
    for seg in href.split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let schema_dir = manifest.join("schema");
    println!("cargo:rerun-if-changed=schema");
    println!("cargo:rerun-if-changed=build.rs");

    let loader = |href: &str, base: &str| -> Result<(String, String), String> {
        let uri = resolve(href, base);
        if let Some(text) = generated_driver(&uri) {
            return Ok((uri, text));
        }
        let path = source_path(&schema_dir, &uri).ok_or_else(|| format!("no schema file {uri}"))?;
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok((uri, text))
    };
    // resources/presets.txt: preset 3 "HTML + SVG + MathML + RDFa" (text/html, also
    // VerifierServletTransaction.HTML5_SCHEMA), preset 7 for the XHTML namespace and
    // "SVG + URL + HTML + MathML" for the SVG namespace.
    for (root, file) in [
        ("html5-all.rnc", "html5.rngc"),
        ("xhtml5-all.rnc", "xhtml5.rngc"),
        ("svg-xhtml5-rdf-mathml.rnc", "svg.rngc"),
    ] {
        let schema = vnu_relaxng::Schema::parse(root, &loader)
            .unwrap_or_else(|e| panic!("cannot compile {root}:\n{e}"));
        let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join(file);
        std::fs::write(&out, schema.to_bytes().expect("serialize the schema"))
            .expect("write compiled schema");
    }

    write_subtag_registry(&manifest);
}

/// `LanguageData`: `data/language-subtag-registry.txt` read as Java reads it
/// (lowercased, record by record) into sorted tables, written as the Rust expression
/// `language::DATA` is built from, so nothing is parsed at run time.
fn write_subtag_registry(manifest: &std::path::Path) {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fmt::Write;

    let path = manifest.join("data/language-subtag-registry.txt");
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(&path)
        .expect("read the subtag registry")
        .to_lowercase();

    let mut sets: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut suppressed_script_by_language = BTreeMap::new();
    let mut prefix_by_extlang = BTreeMap::new();
    let mut preferred_value = BTreeMap::new();
    let mut prefixes_by_variant = BTreeMap::new();
    let mut lines = text.lines().peekable();
    // `consumeRecord`.
    while lines.peek().is_some() {
        let (mut kind, mut subtag, mut suppress) = ("", None, None);
        let mut prefixes: Vec<Vec<&str>> = Vec::new();
        let mut deprecated = false;
        for line in lines.by_ref() {
            if line == "%%" {
                break;
            }
            let field = |prefix: &str| line.strip_prefix(prefix).map(str::trim);
            if let Some(v) = field("type: ") {
                kind = v;
            } else if let Some(v) = field("subtag: ").or_else(|| field("tag: ")) {
                subtag = Some(v);
            } else if let Some(v) = field("suppress-script: ") {
                suppress = Some(v);
            } else if let Some(v) = field("prefix: ") {
                prefixes.push(v.split('-').collect());
            } else if line.starts_with("deprecated: ") {
                deprecated = true;
            } else if let Some(v) = field("preferred-value: ") {
                if let Some(subtag) = subtag {
                    preferred_value.insert(subtag, v);
                }
            }
        }
        let Some(subtag) = subtag else { continue };
        let mut add = |set: &'static str| {
            sets.entry(set).or_default().insert(subtag);
        };
        if deprecated {
            add(if kind == "language" {
                "deprecated_lang"
            } else {
                "deprecated"
            });
        }
        match kind {
            "language" => {
                add("languages");
                if let Some(script) = suppress {
                    suppressed_script_by_language.insert(subtag, script);
                }
            }
            "extlang" => {
                add("extlangs");
                if let Some(prefix) = prefixes.last().map(|p| p[0]) {
                    prefix_by_extlang.insert(subtag, prefix);
                }
            }
            "region" => add("regions"),
            "script" => add("scripts"),
            "variant" => {
                add("variants");
                prefixes_by_variant.insert(subtag, prefixes);
            }
            "grandfathered" => add("grandfathered"),
            "redundant" => add("redundant"),
            _ => {}
        }
    }

    let mut out = String::from("LanguageData {\n");
    for (name, set) in &sets {
        let _ = writeln!(
            out,
            "    {name}: Sorted(&{:?}),",
            set.iter().collect::<Vec<_>>()
        );
    }
    for (name, map) in [
        (
            "suppressed_script_by_language",
            &suppressed_script_by_language,
        ),
        ("prefix_by_extlang", &prefix_by_extlang),
        ("preferred_value", &preferred_value),
    ] {
        let _ = writeln!(
            out,
            "    {name}: Sorted(&{:?}),",
            map.iter().collect::<Vec<_>>()
        );
    }
    out.push_str("    prefixes_by_variant: Sorted(&[");
    for (variant, prefixes) in &prefixes_by_variant {
        let prefixes: Vec<String> = prefixes.iter().map(|p| format!("&{p:?}")).collect();
        let _ = write!(out, "({variant:?}, &[{}]), ", prefixes.join(", "));
    }
    out.push_str("]),\n");
    out.push('}');
    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("language-data.rs");
    std::fs::write(dest, out).expect("write the language data");
}
