use super::*;

/// The begin column and message of each error.
fn errors(errs: Vec<CssError>) -> Vec<(u32, String)> {
    errs.into_iter()
        .map(|e| (e.begin_column, e.message))
        .collect()
}

fn sheet(text: &str) -> Vec<(u32, String)> {
    errors(check_style_sheet(text))
}

fn owned(pins: &[(u32, &str)]) -> Vec<(u32, String)> {
    pins.iter().map(|&(c, m)| (c, m.to_string())).collect()
}

#[test]
fn valid_rule_has_no_errors() {
    assert!(check_style_sheet("a{color:red}").is_empty());
}

// Columns and messages as the Java validator reports them.
#[test]
fn oracle_pins() {
    let no_x = "CSS: \u{201c}x\u{201d}: Property \u{201c}x\u{201d} doesn't exist.";
    let no_y = "CSS: \u{201c}y\u{201d}: Property \u{201c}y\u{201d} doesn't exist.";
    assert_eq!(
        sheet("a{x:1} b{c:\"x\n}"),
        owned(&[(5, no_x), (14, "CSS: \u{201c}c\u{201d}: Parse Error.")])
    );
    assert_eq!(
        sheet("a{color:}"),
        owned(&[(8, "CSS: \u{201c}color\u{201d}: Parse Error.")])
    );
    let errs = check_style_sheet("a{color red}");
    assert_eq!(errs.len(), 1);
    assert_eq!((errs[0].begin_column, errs[0].end_column), (9, 11));
    assert_eq!(
        sheet("> a{x:1} b{y:1}"),
        owned(&[(9, "CSS: Parse Error."), (14, no_y)])
    );
    assert_eq!(
        sheet("a{x:1}; b{y:1}"),
        owned(&[(5, no_x), (8, "CSS: Parse Error."), (13, no_y)])
    );
    assert_eq!(
        sheet("a{width:0\\9; x:1}")[0].1,
        "CSS: \u{201c}width\u{201d}: Unknown dimension."
    );
    assert_eq!(
        sheet("a{width:calc(1px+2px)}"),
        owned(&[(21, "CSS: \u{201c}width\u{201d}: Parse Error.")])
    );
    assert_eq!(
        sheet("a{color:red background:blue}"),
        owned(&[(
            13,
            "CSS: \u{201c}color\u{201d}: Missing a semicolon before the property name \
             \u{201c}background\u{201d}."
        )])
    );
    assert_eq!(
        errors(check_style_attribute("col\u{f6}r: red")),
        owned(&[(
            9,
            "CSS: \u{201c}col\u{c3}\u{b6}r\u{201d}: Property \u{201c}col\u{e3}\u{b6}r\u{201d} \
             doesn't exist."
        )])
    );
}

#[test]
fn rules_and_media_ranges() {
    for text in [
        "a{color:red !important}",
        "@media (width > 100px){a{color:red}}",
        "@media (100px < width <= 200px){a{color:red}}",
        "a{b{color:red}}",
        "a{&:hover{color:blue}}",
        "a{color:red;;}",
        "a{--x:}",
    ] {
        assert!(check_style_sheet(text).is_empty(), "{text}");
    }
    assert_eq!(
        sheet("a{color:red} b{width:-1px}"),
        owned(&[(
            23,
            "CSS: \u{201c}width\u{201d}: \u{201c}-1px\u{201d} negative values are not allowed."
        )])
    );
}

// `CssVariable.getType()` takes the type of a custom property declared
// earlier in the style sheet, when its value is a single value.
#[test]
fn var_takes_the_type_of_a_declared_custom_property() {
    let gradient =
        "background-image:radial-gradient(circle at calc(var(--s)/2),red 10px,#0000 20px)";
    assert!(check_style_sheet(&format!("a{{--s:1px;{gradient}}}")).is_empty());
    assert!(check_style_sheet(&format!(":root{{--s:1px}} a{{{gradient}}}")).is_empty());
    let errs = sheet(&format!("a{{{gradient}}}"));
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(
        errs[0]
            .1
            .ends_with("Too many values or values are not recognized."),
        "{errs:?}"
    );
    // The lookup is by the lowercased property name, and a value of more
    // than one term does not resolve.
    assert_eq!(
        sheet(&format!("a{{--S:1px;{}}}", gradient.replace("--s", "--S"))).len(),
        1
    );
    assert_eq!(sheet(&format!("a{{--s:1px 2px;{gradient}}}")).len(), 1);
}

/// Deep nesting must end in parse errors, not a stack overflow, and nesting
/// just under the limit must still parse. Each case runs on a thread with the
/// default stack, like a server worker.
#[test]
fn deep_nesting_does_not_overflow_the_stack() {
    let cases = [
        ("(", "", ""),
        ("{", "", ""),
        (":is(", "a", "{}"),
        ("calc(", "a{width:", "}"),
        ("f(", "a{color:", "}"),
        ("[", "a{color:", "}"),
        ("(", "@media ", "{}"),
        ("(", "@supports ", "{}"),
        ("a{", "", ""),
        ("@media all{", "", ""),
        (
            ":is(a b b b b b b b b b b b b b b b b b b b b b b b b b b b b b b b ",
            "",
            "",
        ),
    ];
    for depth in [super::depth::MAX_NESTING - 2, 100_000] {
        for (open, before, after) in cases {
            let text = format!("{before}{}{after}", open.repeat(depth));
            let attribute = text.clone();
            let errors = std::thread::spawn(move || {
                (
                    check_style_sheet(&text).len(),
                    check_style_attribute(&attribute).len(),
                )
            })
            .join()
            .expect("no panic");
            if depth > super::depth::MAX_NESTING {
                assert!(errors.0 > 0 && errors.1 > 0, "{open:?}: {errors:?}");
            }
        }
    }
}

/// A selector is a linked list of compound selectors, so a long chain of
/// combinators must end in an error, not a stack overflow on drop or print.
#[test]
fn long_selector_chains_do_not_overflow_the_stack() {
    use super::depth::MAX_COMBINATORS;
    for chain in [" b", ">a", " + a", " ~ a"] {
        for count in [MAX_COMBINATORS, 10_000] {
            let text = format!("a{}{{}}", chain.repeat(count));
            let attribute = format!(":is(a{})", chain.repeat(count));
            let errors = std::thread::spawn(move || {
                (
                    check_style_sheet(&text).len(),
                    check_style_attribute(&attribute).len(),
                )
            })
            .join()
            .expect("no panic");
            assert_eq!(
                errors.0 > 0,
                count > MAX_COMBINATORS,
                "{chain:?}: {errors:?}"
            );
            assert!(errors.1 > 0, "{chain:?}: {errors:?}");
        }
    }
}
