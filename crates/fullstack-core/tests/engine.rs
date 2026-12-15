use fullstack_core::{
    AngleMode, CalcError, Calculator, FormatOptions, NumberBase, NumberFormat, Value,
};
use proptest::prelude::*;
use rust_decimal::Decimal;
use rust_decimal::prelude::*;

fn eval_top(lines: &[&str]) -> String {
    let mut calc = Calculator::new();
    for line in lines {
        calc.eval_line(line)
            .unwrap_or_else(|e| panic!("failed on `{line}`: {e}"));
    }
    calc.top().expect("non-empty stack").to_string()
}

fn assert_approx(actual: &Value, expected: f64, expected_unit: Option<&str>, tol: f64) {
    match (actual, expected_unit) {
        (Value::Scalar(d), None) => {
            let v = d.to_f64().unwrap();
            assert!((v - expected).abs() <= tol, "got {v}, expected {expected}");
        }
        (Value::Quantity(d, u), Some(eu)) => {
            let v = d.to_f64().unwrap();
            assert!((v - expected).abs() <= tol, "got {v}, expected {expected}");
            assert_eq!(u.to_string(), eu);
        }
        _ => panic!("unexpected value {actual:?}"),
    }
}

#[test]
fn multi_word_arithmetic() {
    assert_eq!(eval_top(&["5 3 + 2 *"]), "16");
    assert_eq!(eval_top(&["0.1 0.2 +"]), "0.3");
    assert_eq!(eval_top(&["10 3 %"]), "1");
    assert_eq!(eval_top(&["2 10 ^"]), "1024");
}

#[test]
fn bare_enter_duplicates_top() {
    let mut calc = Calculator::new();
    calc.eval_line("").unwrap();
    assert!(calc.stack().is_empty());

    calc.eval_line("7").unwrap();
    calc.eval_line("").unwrap();
    calc.eval_line("*").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "49");
}

#[test]
fn pure_unit_attachment_and_compound_conversion() {
    // 3 mi / hr -> km / hr using pure `*` and `/` attachment
    let mut calc = Calculator::new();
    calc.eval_line("3 mi hr / * km hr / to").unwrap();
    assert_approx(calc.top().unwrap(), 4.828032, Some("km/hr"), 1e-6);

    // Same using glued literal
    let mut calc2 = Calculator::new();
    calc2.eval_line("3mi hr / km hr / to").unwrap();
    assert_approx(calc2.top().unwrap(), 4.828032, Some("km/hr"), 1e-6);

    // 3 / s -> Hz
    let mut calc3 = Calculator::new();
    calc3.eval_line("3 s / Hz to").unwrap();
    assert_approx(calc3.top().unwrap(), 3.0, Some("Hz"), 1e-9);
}

#[test]
fn mixed_unit_addition_and_cancellation() {
    assert_eq!(eval_top(&["5ft 6in +"]), "5.5 ft");
    assert_eq!(eval_top(&["5 ft * 6 in * +"]), "5.5 ft");
    assert_eq!(eval_top(&["10km 500m /"]), "20");
    assert_eq!(eval_top(&["5m 100cm *"]), "5 m^2");
    assert_eq!(eval_top(&["60mph 30min *"]), "30 mi");
}

#[test]
fn area_and_sqrt_with_units() {
    let mut calc = Calculator::new();
    calc.eval_line("100 ft 2 ^ * m 2 ^ to").unwrap();
    assert_approx(calc.top().unwrap(), 9.290304, Some("m^2"), 1e-6);

    assert_eq!(eval_top(&["9 m 2 ^ * sqrt"]), "3 m");
}

#[test]
fn temperatures_and_affine_rules() {
    assert_eq!(eval_top(&["20degC degF to"]), "68 degF");
    assert_eq!(eval_top(&["32degF degC to"]), "0 degC");
    assert_eq!(eval_top(&["0degC K to"]), "273.15 K");

    let mut calc = Calculator::new();
    let err = calc.eval_line("20degC 10degC +").unwrap_err();
    assert!(matches!(err, CalcError::InvalidOperation(_)));
}

#[test]
fn data_units_si_and_iec() {
    assert_eq!(eval_top(&["1GiB MiB to"]), "1024 MiB");
    assert_eq!(eval_top(&["1GB MB to"]), "1000 MB");
    assert_eq!(eval_top(&["8b B to"]), "1 B");
    assert_eq!(eval_top(&["100Mbps MB s / to"]), "12.5 MB/s");
}

#[test]
fn simplify_si_and_scalar() {
    assert_eq!(eval_top(&["10kg 9.8m s 2 ^ / * simplify"]), "98 N");
    assert_eq!(eval_top(&["50N 2m * simplify"]), "100 J");
    assert_eq!(eval_top(&["12V 2A * simplify"]), "24 W");
    assert_eq!(eval_top(&["1000W 2hr * simplify"]), "7.2 MJ");
    assert_eq!(eval_top(&["3ft scalar"]), "3");
    assert_eq!(eval_top(&["2km si"]), "2000 m");
}

#[test]
fn trig_with_angles() {
    let mut calc = Calculator::new();
    calc.eval_line("90deg sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0, None, 1e-12);

    calc.eval_line("180deg cos").unwrap();
    assert_approx(calc.top().unwrap(), -1.0, None, 1e-12);
}

#[test]
fn atomic_rollback_and_undo_redo() {
    let mut calc = Calculator::new();
    calc.eval_line("10 20").unwrap();
    assert_eq!(calc.stack().len(), 2);

    // Line fails on unknown token after `+` — stack must remain `[10, 20]`!
    let err = calc.eval_line("+ not_a_token").unwrap_err();
    assert!(matches!(err, CalcError::UnknownToken(_)));
    assert_eq!(calc.stack().len(), 2);

    calc.eval_line("+").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "30");

    calc.eval_line("undo").unwrap();
    assert_eq!(calc.stack().len(), 2);

    calc.eval_line("redo").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "30");
}

#[test]
fn formatting_modes_and_status_pills() {
    let mut calc = Calculator::new();
    calc.eval_line("Na").unwrap();
    let (num, unit) = calc.format_value(calc.top().unwrap());
    assert_eq!(num, "6.02214076e23");
    assert_eq!(unit.as_deref(), Some("1/mol"));
    assert!(calc.status_pills().is_empty());

    calc.eval_line("clear 12345.678").unwrap();
    calc.eval_line("2 fix").unwrap();
    assert_eq!(calc.status_pills(), vec!["FIX 2"]);
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "12345.68");

    calc.eval_line("sep").unwrap();
    assert_eq!(calc.status_pills(), vec!["FIX 2", "SEP"]);
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "12,345.68");

    calc.eval_line("sci").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "1.2345678e4");

    calc.eval_line("eng").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "12.345678e3");

    calc.eval_line("norm").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "12,345.678");
}

#[test]
fn extra_stack_operations() {
    let mut calc = Calculator::new();
    calc.eval_line("10 20 30 depth").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "3");

    calc.eval_line("drop 3 pick").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "10");

    calc.eval_line("drop sum").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "60");

    let mut qcalc = Calculator::new();
    qcalc.eval_line("2ft 4ft 6ft mean").unwrap();
    assert_eq!(qcalc.top().unwrap().to_string(), "4 ft");
}

#[test]
fn number_bases_and_radix_formatting() {
    let mut calc = Calculator::new();
    calc.eval_line("0xff 0b1010_0101 0o755").unwrap();
    assert_eq!(calc.stack()[0].to_string(), "255");
    assert_eq!(calc.stack()[1].to_string(), "165");
    assert_eq!(calc.stack()[2].to_string(), "493");

    // `0b` without digits still lexes as glued quantity `0 b` (bits).
    calc.eval_line("clear 0b").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "0 b");

    // Hex, bin, oct display formatting with grouping and status pills.
    calc.eval_line("clear 0xdead_beef hex").unwrap();
    assert_eq!(calc.status_pills(), vec!["HEX"]);
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "0xdead_beef");

    calc.eval_line("clear -255 hex").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "-0xff");

    calc.eval_line("clear 0b1010_0101 bin").unwrap();
    assert_eq!(calc.status_pills(), vec!["BIN"]);
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "0b1010_0101");

    calc.eval_line("clear 0o1234 oct").unwrap();
    assert_eq!(calc.status_pills(), vec!["OCT"]);
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "0o1_234");

    // Quantities and fractional scalars remain decimal in non-dec modes.
    calc.eval_line("clear 1.5 16m").unwrap();
    assert_eq!(calc.format_value(&calc.stack()[0]).0, "1.5");
    assert_eq!(
        calc.format_value(&calc.stack()[1]),
        ("16".to_string(), Some("m".to_string()))
    );

    calc.eval_line("dec").unwrap();
    assert!(calc.status_pills().is_empty());
}

#[test]
fn bitwise_operations() {
    assert_eq!(eval_top(&["0xff 0x0f &"]), "15");
    assert_eq!(eval_top(&["0xf0 0x0f and"]), "0");
    assert_eq!(eval_top(&["0xf0 0x0f |"]), "255");
    assert_eq!(eval_top(&["0xf0 0x0f or"]), "255");
    assert_eq!(eval_top(&["0xff 0x0f xor"]), "240");
    assert_eq!(eval_top(&["0xff ~"]), "-256");
    assert_eq!(eval_top(&["-256 not"]), "255");
    assert_eq!(eval_top(&["1 8 <<"]), "256");
    assert_eq!(eval_top(&["1 8 shl"]), "256");
    assert_eq!(eval_top(&["256 4 >>"]), "16");
    assert_eq!(eval_top(&["-16 2 shr"]), "-4");

    let mut calc = Calculator::new();
    assert!(matches!(
        calc.eval_line("1.5 2 &"),
        Err(CalcError::InvalidOperation(_))
    ));
    assert!(matches!(
        calc.eval_line("1 -2 <<"),
        Err(CalcError::InvalidOperation(_))
    ));
}

#[test]
fn angle_modes_deg_and_rad() {
    let mut calc = Calculator::new();
    assert!(calc.status_pills().is_empty());

    // Switch to DEG mode.
    calc.eval_line("deg").unwrap();
    assert_eq!(calc.status_pills(), vec!["DEG"]);

    calc.eval_line("90 sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0, None, 1e-12);

    calc.eval_line("clear 180 cos").unwrap();
    assert_approx(calc.top().unwrap(), -1.0, None, 1e-12);

    calc.eval_line("clear 1 asin").unwrap();
    assert_approx(calc.top().unwrap(), 90.0, None, 1e-12);

    calc.eval_line("clear 1 atan").unwrap();
    assert_approx(calc.top().unwrap(), 45.0, None, 1e-12);

    // Explicit `1rad` overrides DEG mode.
    calc.eval_line("clear 1rad sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0f64.sin(), None, 1e-12);

    // Switch to GRAD mode (400 gradians = 2π).
    calc.eval_line("grad").unwrap();
    assert_eq!(calc.status_pills(), vec!["GRAD"]);

    calc.eval_line("clear 100 sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0, None, 1e-12);

    calc.eval_line("clear 200 cos").unwrap();
    assert_approx(calc.top().unwrap(), -1.0, None, 1e-12);

    calc.eval_line("clear 1 asin").unwrap();
    assert_approx(calc.top().unwrap(), 100.0, None, 1e-12);

    calc.eval_line("clear 1 1 atan2").unwrap();
    assert_approx(calc.top().unwrap(), 50.0, None, 1e-12);

    // Switch back to RAD mode.
    calc.eval_line("rad").unwrap();
    assert!(calc.status_pills().is_empty());

    calc.eval_line("clear pi 2 / sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0, None, 1e-12);

    // Explicit `90deg` still overrides RAD mode.
    calc.eval_line("clear 90deg sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0, None, 1e-12);
}

#[test]
fn variables_store_load_recall_vars_del_and_undo() {
    let mut calc = Calculator::new();
    calc.eval_line("42 'x store").unwrap();
    assert!(calc.stack().is_empty());
    assert_eq!(calc.vars().len(), 1);

    // Explicit load and bare recall.
    calc.eval_line("'x load x +").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "84");

    // Store a quantity using `sto` alias and recall with `ld` and bare name.
    calc.eval_line("clear 100km 'dist sto").unwrap();
    calc.eval_line("dist 2hr /").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "50 km/hr");

    // `clear` does not erase variables.
    calc.clear();
    assert!(calc.stack().is_empty());
    calc.eval_line("'dist ld").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "100 km");

    // `vars` pushes sorted identifiers onto the stack.
    calc.eval_line("clear vars").unwrap();
    assert_eq!(
        calc.stack(),
        &[Value::Ident("dist".into()), Value::Ident("x".into())]
    );

    // `del` removes binding; undo restores it.
    calc.eval_line("clear 'x del").unwrap();
    assert!(matches!(
        calc.eval_line("'x load"),
        Err(CalcError::UndefinedVariable(_))
    ));
    assert!(matches!(
        calc.eval_line("x"),
        Err(CalcError::UnknownToken(_))
    ));

    calc.undo().unwrap();
    calc.eval_line("x").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "42");

    // Atomic rollback: failed line after `store` must not persist variable.
    let err = calc.eval_line("clear 5 'tmp store +").unwrap_err();
    assert!(matches!(err, CalcError::StackUnderflow { .. }));
    assert!(!calc.vars().contains_key("tmp"));
}

#[test]
fn additional_math_functions() {
    // atan2 (RAD and DEG, scalars and quantities)
    let mut calc = Calculator::new();
    calc.eval_line("deg 1 0 atan2").unwrap();
    assert_approx(calc.top().unwrap(), 90.0, None, 1e-12);
    calc.eval_line("clear 1m 100cm atan2").unwrap();
    assert_approx(calc.top().unwrap(), 45.0, None, 1e-12);

    // hypot (scalars and quantities)
    assert_eq!(eval_top(&["3 4 hypot"]), "5");
    assert_eq!(eval_top(&["3ft 48in hypot"]), "5 ft");

    // factorial (`!` and `fact`)
    assert_eq!(eval_top(&["0 !"]), "1");
    assert_eq!(eval_top(&["5 !"]), "120");
    assert_eq!(eval_top(&["12 fact"]), "479001600");
    assert_eq!(eval_top(&["20 fact"]), "2.43290200817664e18");
    let mut fcalc = Calculator::new();
    assert!(matches!(
        fcalc.eval_line("-1 !"),
        Err(CalcError::MathDomainError(_))
    ));
    assert!(matches!(
        fcalc.eval_line("1.5 !"),
        Err(CalcError::MathDomainError(_))
    ));
    assert!(matches!(fcalc.eval_line("28 !"), Err(CalcError::Overflow)));

    // gcd & lcm
    assert_eq!(eval_top(&["48 18 gcd"]), "6");
    assert_eq!(eval_top(&["-12 18 gcd"]), "6");
    assert_eq!(eval_top(&["0 5 gcd"]), "5");
    assert_eq!(eval_top(&["12 18 lcm"]), "36");
    assert_eq!(eval_top(&["0 5 lcm"]), "0");

    // hyperbolic trig
    let mut hcalc = Calculator::new();
    hcalc.eval_line("0 sinh").unwrap();
    assert_approx(hcalc.top().unwrap(), 0.0, None, 1e-12);
    hcalc.eval_line("clear 0 cosh").unwrap();
    assert_approx(hcalc.top().unwrap(), 1.0, None, 1e-12);
    hcalc.eval_line("clear 1 sinh").unwrap();
    assert_approx(hcalc.top().unwrap(), 1.0f64.sinh(), None, 1e-12);
    hcalc.eval_line("clear 1 tanh").unwrap();
    assert_approx(hcalc.top().unwrap(), 1.0f64.tanh(), None, 1e-12);
}

#[test]
fn calculator_state_export_and_restore() {
    let mut calc = Calculator::with_defaults(
        FormatOptions {
            number_format: NumberFormat::Fixed(2),
            number_base: NumberBase::Dec,
            thousands_sep: true,
        },
        AngleMode::Degrees,
    );
    calc.eval_line("5ft 6in +").unwrap();
    calc.eval_line("42 'answer sto").unwrap();
    calc.eval_line("hex").unwrap();

    let exported = calc.export_state();
    let restored = Calculator::from_state(exported.clone());

    assert_eq!(restored.export_state(), exported);
    assert_eq!(restored.angle_mode(), AngleMode::Degrees);
    assert_eq!(restored.format_options().number_base, NumberBase::Hex);
    assert_eq!(
        restored.format_options().number_format,
        NumberFormat::Fixed(2)
    );
    assert!(restored.format_options().thousands_sep);
    assert_eq!(restored.stack().len(), 1);
    assert_eq!(
        restored.vars().get("answer"),
        Some(&Value::Scalar(Decimal::from(42)))
    );
}

#[test]
fn quick_reference_catalog_search() {
    let all = fullstack_core::all_entries();
    assert!(!all.is_empty());
    assert_eq!(fullstack_core::search_entries("").len(), all.len());

    let sin_hits = fullstack_core::search_entries("sin");
    assert_eq!(sin_hits.first().map(|e| e.name), Some("sin"));

    let alias_hits = fullstack_core::search_entries("sto");
    assert_eq!(alias_hits.first().map(|e| e.name), Some("store"));

    let multi_hits = fullstack_core::search_entries("temperature celsius");
    assert!(multi_hits.iter().any(|e| e.name == "degC"));

    assert!(fullstack_core::search_entries("nonexistent_xyzzy_token").is_empty());
}

proptest! {
    #[test]
    fn length_conversion_roundtrip(val in -1_000_000i64..1_000_000i64) {
        let mut calc = Calculator::new();
        let line = format!("{val} ft * m to ft to");
        calc.eval_line(&line).unwrap();
        if let Some(Value::Quantity(res, u)) = calc.top() {
            assert_eq!(u.to_string(), "ft");
            let diff = (*res - Decimal::from(val)).abs();
            prop_assert!(diff < Decimal::new(1, 10), "roundtrip drift: {diff}");
        } else {
            prop_assert!(false, "expected Quantity");
        }
    }

    #[test]
    fn undo_restores_exact_stack(
        a in -1000i64..1000,
        b in prop_oneof![-1000i64..0, 1i64..1000],
    ) {
        let mut calc = Calculator::new();
        calc.eval_line(&format!("{a}")).unwrap();
        let before = calc.stack().to_vec();
        calc.eval_line(&format!("{b} +")).unwrap();
        calc.undo().unwrap();
        prop_assert_eq!(calc.stack(), before.as_slice());
    }
}
