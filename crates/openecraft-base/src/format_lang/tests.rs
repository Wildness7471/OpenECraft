use super::*;
use std::collections::BTreeMap;

const SUITE: &str = include_str!("suite.txt");

/// A resolver over a map; the key of a path is its names joined by `.` with `[index]`.
#[derive(Default)]
struct Names {
    values: BTreeMap<String, Value>,
}

fn key(steps: &[Step]) -> String {
    let parts: Vec<String> = steps
        .iter()
        .map(|s| match &s.index {
            Some(i) => format!("{}[{}]", s.name, i.text()),
            None => s.name.clone(),
        })
        .collect();
    parts.join(".")
}

impl Resolve for Names {
    fn path(&mut self, steps: &[Step]) -> Result<Value, ResolveError> {
        self.values.get(&key(steps)).cloned().ok_or(ResolveError::Unknown)
    }
}

struct Case {
    title: String,
    inputs: Vec<(String, String)>,
    budget: Option<u64>,
    kind: Option<String>,
    format: String,
    expected: String,
}

fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    let mut open: Option<Case> = None;
    for line in SUITE.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            assert!(open.is_none(), "case without an expected result before {title}");
            open = Some(Case {
                title: title.to_string(),
                inputs: Vec::new(),
                budget: None,
                kind: None,
                format: String::new(),
                expected: String::new(),
            });
            continue;
        }
        let Some(case) = open.as_mut() else { continue };
        if let Some(rest) = line.strip_prefix("=>") {
            case.expected = rest.strip_prefix(' ').unwrap_or(rest).to_string();
            out.push(open.take().unwrap());
        } else if let Some(rest) = line.strip_prefix("in: ") {
            let (name, expr) = rest.split_once(" = ").expect("in: name = expression");
            case.inputs.push((name.to_string(), expr.to_string()));
        } else if let Some(rest) = line.strip_prefix("budget: ") {
            case.budget = Some(rest.parse().unwrap());
        } else if let Some(rest) = line.strip_prefix("type: ") {
            case.kind = Some(rest.to_string());
        } else {
            case.format.push_str(line);
            case.format.push('\n');
        }
    }
    assert!(open.is_none(), "the last case has no expected result");
    out
}

fn run(case: &Case, source: &str) -> Outcome {
    let mut names = Names::default();
    for (name, expr) in &case.inputs {
        let v = evaluate(&parse(expr).unwrap(), &mut Names::default(), &Options::default()).value;
        names.values.insert(name.clone(), v);
    }
    let expr = parse(source).unwrap_or_else(|e| panic!("{}: {e}", case.title));
    let options = Options { budget: case.budget.unwrap_or(DEFAULT_BUDGET), ..Options::default() };
    evaluate(&expr, &mut names, &options)
}

fn check(case: &Case, outcome: &Outcome, what: &str) {
    let text = outcome.value.text();
    let want = case.expected.replace("\\n", "\n");
    match want.strip_prefix("error: ") {
        Some(part) => {
            assert!(matches!(outcome.value, Value::Error(_)), "{} {what}: expected an error, got {text:?}", case.title);
            assert!(text.contains(part), "{} {what}: {text:?} lacks {part:?}", case.title);
        }
        None => {
            assert!(!matches!(outcome.value, Value::Error(_)), "{} {what}: {text}", case.title);
            assert_eq!(text, want, "{} {what}", case.title);
        }
    }
    if let Some(kind) = &case.kind {
        assert_eq!(outcome.value.kind(), kind, "{} {what}", case.title);
    }
}

/// A case that does not parse: its text is an error from `parse` (the suite checks the message).
fn parse_error(case: &Case) -> Option<FormatError> {
    parse(&case.format).err()
}

#[test]
fn the_suite_runs() {
    let cases = cases();
    assert!(cases.len() >= 100, "{} cases", cases.len());
    for case in &cases {
        match parse_error(case) {
            Some(e) => {
                let want = case.expected.strip_prefix("error: ").unwrap_or_else(|| panic!("{}: {e}", case.title));
                assert!(e.message.contains(want), "{}: {:?} lacks {want:?}", case.title, e.message);
            }
            None => check(case, &run(case, &case.format), "tree"),
        }
    }
}

#[test]
fn printing_a_suite_format_reads_back_as_the_same_tree_and_value() {
    for case in cases() {
        let Ok(tree) = parse(&case.format) else { continue };
        let printed = print(&tree);
        let again = parse(&printed).unwrap_or_else(|e| panic!("{}: {printed}: {e}", case.title));
        assert_eq!(tree, again, "{}: {printed}", case.title);
        assert_eq!(print(&again), printed, "{}: the printer is stable", case.title);
        let (a, b) = (run(&case, &case.format), run(&case, &printed));
        assert_eq!(a, b, "{}: the printed text computes the same", case.title);
    }
}

#[test]
fn a_format_over_the_budget_gives_an_error_and_stops() {
    let mut items = String::from("[");
    for _ in 0..20_000 {
        items.push_str("1, ");
    }
    items.push(']');
    let tree = parse(&items).unwrap();
    let out = evaluate(&tree, &mut Names::default(), &Options::default());
    let Value::Error(message) = &out.value else { panic!("{:?}", out.value) };
    assert!(message.contains("10000 steps"), "{message}");
    assert_eq!(out.steps, DEFAULT_BUDGET, "it stops at the budget");
    // The next evaluation is not affected.
    let ok = evaluate(&parse("1 + 1").unwrap(), &mut Names::default(), &Options::default());
    assert_eq!((ok.value, ok.steps), (Value::Num(2.0), 3));
}

#[test]
fn golden_bits_of_power_and_square_root() {
    let bits = |source: &str| match evaluate(&parse(source).unwrap(), &mut Names::default(), &Options::default()).value {
        Value::Num(x) => x.to_bits(),
        other => panic!("{source}: {other:?}"),
    };
    // sqrt is correctly rounded; these are the bits of the IEEE results.
    assert_eq!(bits("sqrt(2)"), 0x3FF6_A09E_667F_3BCD);
    assert_eq!(bits("sqrt(3)"), 0x3FFB_B67A_E858_4CAA);
    assert_eq!(bits("sqrt(0.5)"), 0x3FE6_A09E_667F_3BCD);
    // libm's pow, the same on every platform.
    assert_eq!(bits("2 ^ 10"), 1024f64.to_bits());
    assert_eq!(bits("2 ^ 0.5"), 0x3FF6_A09E_667F_3BCD);
    assert_eq!(bits("10 ^ -2"), 0x3F84_7AE1_47AE_147B);
    assert_eq!(bits("3 ^ 0.5"), 0x3FFB_B67A_E858_4CAA);
    assert_eq!(bits("1.1 ^ 10"), 0x4004_BFFC_0C03_023E);
    assert_eq!(bits("7.5 ^ 2.5"), 0x4063_4180_C5C2_0783);
    assert_eq!(bits("1.0000001 ^ 1000000"), 0x3FF1_AEC7_B1E2_B426);
    assert_eq!(bits("2 ^ 3 ^ 2"), 512f64.to_bits());
}

#[test]
fn the_names_a_format_reads() {
    let tree = parse("let a = x + 1\nmatch y.z[w] { < a => q, _ => 0 } & a").unwrap();
    assert_eq!(names(&tree), ["x", "y", "w", "q"]);
}

#[test]
fn the_version_of_the_language_is_set() {
    assert_eq!(LANGUAGE_VERSION, 1);
}

/// The deepest accepted nesting parses, prints and evaluates on a one megabyte stack (the main
/// thread of Windows has one megabyte, and a debug build uses most of it).
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_deepest_format_fits_a_small_stack() {
    let deep = format!("{}1{}", "(".repeat(MAX_DEPTH - 2), ")".repeat(MAX_DEPTH - 2));
    let minus = format!("{}1", "- ".repeat(MAX_DEPTH - 4));
    let chain = vec!["1"; MAX_DEPTH - 4].join(" + ");
    let handle = std::thread::Builder::new()
        .stack_size(1024 * 1024)
        .spawn(move || {
            for source in [deep, minus, chain] {
                let tree = parse(&source).unwrap();
                let printed = print(&tree);
                assert_eq!(parse(&printed).unwrap(), tree);
                let out = evaluate(&tree, &mut Names::default(), &Options::default());
                assert!(!matches!(out.value, Value::Error(_)), "{:?}", out.value);
            }
        })
        .unwrap();
    handle.join().unwrap();
}
