# Logic parity with Java v.Nu

Goal: vnu-rs reports the same errors, warnings and wording as Java v.Nu for any input,
not only for the upstream test files. Work happens on `feat/relaxng-schema` and branches
off it, one stage per session.

## How to measure

- `make parity`: upstream tests with upstream TestRunner semantics (strict). `--lenient`
  keeps the old substring match.
- `make oracle-up && make oracle && make oracle-down`: diff against real Java v.Nu
  (Docker, port 8899) on `crates/vnu-oracle/corpus/*.html`. Add a corpus file for every
  bug you fix. Port 8888 serves vnu-rs itself, never use it as the oracle.

Baseline (2026-11-11): strict parity 5658/5824 (97.15%), oracle corpus 19/36.

After stage 2 (2026-11-11): strict parity 5664/5824 (97.25%, no new failures), oracle
corpus 26/36 on the original files; with 46 tree-construction files added, 72/82. The
10 remaining diffs are RELAX NG content-model and datatype messages (stages 3 and 4).

After stage 3 (2026-11-11): strict parity 5682/5824 (97.56%, +18, no new failures),
oracle corpus 81/82 on the stage-2 files (only `href_space` left, a datatype detail);
with 17 RELAX NG files added, 98/99.

After stage 4 (2026-11-28): strict parity 5735/5824 (98.47%, +53, no new failures),
oracle corpus 114/114 (`href_space` fixed; 15 datatype files added).

After stages 4b and 4c (2026-11-28): the upstream tests at `a0cdb41` have 5865 cases;
strict parity 5865/5865 (100%), oracle corpus 133/133. `make eval` takes ~330 ms. A
3000-row table with `rowspan=0` takes 0.34 s (0.88 s before `6bc3c6e`).

Redeploy (2026-11-11): master `7d4d078` (stages 1-3) was rebuilt into the Docker image
`vnu-rs:latest` and `~/.cargo/bin/vnu`.

## Why it differs today

- Fixed in stage 2: tree construction. HTML now goes through a port of nu htmlparser's
  TreeBuilder (`crates/vnu-parser/src/treebuilder`); XHTML and SVG still use the
  hand-made stack in `engine/html_stack.rs`, because Java parses them as XML.
- Fixed in stage 3: content models. HTML documents are validated against the RELAX NG
  schema like Java. The hand-written content-model rules (~2.8k lines) still run; rule
  messages that repeat a schema message of the same event are dropped
  (`engine/dispatch.rs`, `drop_duplicates`) until stage 4 deletes them.
- Fixed in stage 4: datatypes. The schema checks attribute values like Java; the
  hand-written datatype rules run only for XHTML, which skips the schema.
- Stage 4b: html5ever's generic parse errors are dropped; tokenizer errors come from the
  `syntax/` rescan, which scans start tags with Java's tokenizer states and reports in
  document order. nu's Tokenizer itself is not ported.

## Stages

1. [x] Honest metrics: strict `eval_parity`, `oracle_diff` against Java (`7b93823`).
2. [x] Tree construction like nu htmlparser (`665ffe1`, `0c18f82`). TreeBuilder is
   ported with SAXStreamer semantics: foster parenting, adoption-agency reparenting
   and attributes added to `html`/`body` report "Cannot recover after last error. Any
   further errors will be ignored." and nothing after that token is reported (no rules,
   no end-of-document checks, the syntax rescan stops there). Rules get start/end
   events from the builder's pushes and pops, so implied `html`/`head`/`body`/`tbody`
   and optional end tags match Java's checkers. The builder also picks the tokenizer
   state (raw text, CDATA in foreign content). Not ported: fragment parsing,
   `checkAttributes` xmlns errors, `checkPopName` XML 1.0 warnings (filtered upstream),
   meta charset re-encoding. Tokenizer errors still come from html5ever plus the
   `syntax/` rescan, not from nu's Tokenizer.
3. [x] RELAX NG (`c1bc462`, `54e7de9`, `5ef164c`, `9c86f63`).
   - `crates/vnu-relaxng`: port of Jing's derivative validator (v.Nu fork of
     `jing-trang/mod/rng-validate`: PatternBuilder/interner, ValidatorPatternBuilder,
     PatternMemo, the derivative functions, RequiredContent, FindElementFunction,
     PatternValidator with NameRecordingVisitor and its exceptions), SchemaBuilderImpl and
     a compact-syntax parser, and a binary form of the expanded schema.
   - `crates/vnu-parser/schema/`: upstream `schema/` files, unchanged (see its README).
     `build.rs` compiles `html5-all.rnc` (what v.Nu uses for `text/html`: preset 3,
     HTML + SVG + MathML + RDFa; `html5full-rdfa.rnc` is generated like `build.py`) and
     the result is embedded with `include_bytes!` (~80 KB).
   - `schema/relaxng`: tree-builder pushes, pops and text go through the same filters as
     in Java (nu `AttributeName` naming with `lang` as `xml:lang`, adjusted SVG/MathML
     names, no `xmlns` attributes; `AttributesPermutingXMLReaderWrapper`; the
     custom-element, template, role, xml:lang and data-* wrappers, the role wrapper's
     messages included). Text is buffered until the next tag or comment. Wording is
     `MessageEmitterAdapter.rngMessageText`; `eval_parity` compares the
     `getDisplayMessage` wording (`messages::display_wording`) like TestRunner.
   - Also: `TreeBuilder.checkAttributes` (xmlns errors) ported so they precede schema
     errors; `main` inside `Assertions.PROHIBITED_MAIN_ANCESTORS`.
   - Not done: XHTML and SVG documents still skip the schema (Java parses them as XML
     and uses `xhtml5-all.rnc` / `svg-xhtml5-rdf-mathml.rnc`). Text errors are located
     at column 1 of the text's line. `AriaAttributeDroppingContentHandlerWrapper` drops
     only valueless `aria-*` in Java (`== ""` on the interned string); the tree events
     do not say an attribute had no value, so nothing is dropped.
4. [x] Datatypes through the schema (`b4a9d82`, `3f58c92`, `4f1a6fe`, `96c8ff5`,
   `04274c8`, `e13f38d`, `07d4fc7`).
   - `schema/relaxng/datatypes`: port of `nu.validator.datatype` (`Html5DatatypeLibrary`)
     with `DatatypeException` segments and the isWarning semantics (warnings need
     `-Dnu.validator.datatype.warn=true` in Java; `make oracle-up` sets it, the Docker
     image default does not). The error map keeps Java's `HashMap` order.
   - URL types: a port of galimatias (byte-offset state machine, streaming data URIs).
   - `vnu-relaxng/pattern/xsd`: Jing's XSD datatypes with facets and its regex
     Translator (`\i`, `\c` from `Naming.java`), for SVG and MathML.
   - `messages::display_wording` drops value details like `getDisplayMessage`.
   - Hand-written datatype rules (input, URL, RDFa, MathML, `li`, `meta`, `lang`) run only
     for XHTML. Assertion checks the schema cannot express stay on for both.
   - `drop_duplicates` stays: the content-model, ARIA, media and SVG rules still repeat
     some schema errors (~300 in the upstream tests).
   - Not done: `w:autocomplete-any`, `w:xml-name`, `w:source-size-list`,
     `w:svg-pathdata` still accept any string; `w:media-query` checks validity only (no
     CSS validator). XSD regexes are compiled per document.
4b. [x] Tokenizer error parity (`3e61bda`, `afe3618`, `566ee78`, `bf09f3d`): html5ever's
   generic errors dropped, the `syntax/` rescan follows Java's tokenizer states and
   document order. Forbidden code points in attribute values go through the tokenizer
   (`96c8ff5`). The rest of the upstream failures were rule order and wording fixes
   (`51b8642`..`3a4b04d`).
4c. [x] (`f789eb0`, `9a93d51`, `4f25b05`, the ARIA fixes `767a8c6`..`5f4b9b6`) Upstream catch-up to `26.11.28.x` (31 commits after `26b30ab`): recopy changed
   schema files (embed, web-components, web-forms2, rdfa, mathml3-common) and bump the
   README hash; Content MathML names and the RDFa prefix rule for XHTML; the
   `customelementregistry` attribute; the `nobr` adoption-agency fallback; the ARIA
   commits (`14c5cc7`, `7a9e046`, `daf3a7a`, `bfe5915`, `befecfa` + `603670c`).
5. [ ] Benchmark (509-page audit), rebuild Docker image `vnu-rs:latest` and
   `~/.cargo/bin/vnu`. Rebuilt on 2026-11-28 from `2738af0` (the image now needs Rust
   1.92 for the icu 2.4 crates); the 509-page audit is not run yet.

Each stage: strict parity must not drop, oracle corpus must improve, commit per logical
step (the repo hook demands rustfmt with `--edition 2024` style and flags hot-path
allocations), push the branch, update this file.
