use fullstack_core::{
    AngleMode, CalcError, Calculator, FormatOptions, Number, NumberBase, NumberFormat, Value,
};
use proptest::prelude::*;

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

    calc.eval_line("drop pack sum").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "60");

    let mut qcalc = Calculator::new();
    qcalc.eval_line("[2ft 4ft 6ft] mean").unwrap();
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
    calc.eval_line("degmode").unwrap();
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
    calc.eval_line("gradmode").unwrap();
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
    calc.eval_line("radmode").unwrap();
    assert!(calc.status_pills().is_empty());

    calc.eval_line("clear pi 2 / sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0, None, 1e-12);

    // Explicit `90deg` still overrides RAD mode, and bare `deg`/`rad`/`grad` push units.
    calc.eval_line("clear 90deg sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0, None, 1e-12);

    calc.eval_line("clear 90 deg * sin").unwrap();
    assert_approx(calc.top().unwrap(), 1.0, None, 1e-12);

    calc.eval_line("clear 180deg rad to").unwrap();
    assert_approx(
        calc.top().unwrap(),
        std::f64::consts::PI,
        Some("rad"),
        1e-12,
    );

    calc.eval_line("clear 90deg grad to").unwrap();
    assert_approx(calc.top().unwrap(), 100.0, Some("grad"), 1e-12);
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
    calc.eval_line("degmode 1 0 atan2").unwrap();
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
    assert_eq!(eval_top(&["28 !"]), "3.04888344611713860501504e29");
    assert!(matches!(
        fcalc.eval_line("10001 !"),
        Err(CalcError::Overflow)
    ));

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
        Some(&Value::Scalar(Number::from_i64(42)))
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

#[test]
fn affine_temperature_deltas_and_restrictions() {
    // Attaching degC via `*` works and converts properly.
    assert_eq!(eval_top(&["20 degC * degF to"]), "68 degF");

    // Subtracting two absolute temperatures produces a linear delta.
    assert_eq!(eval_top(&["20degC 10degC - K to"]), "10 K");
    assert_eq!(eval_top(&["20degC 10degC - degF to"]), "18 degF");

    // Linear Kelvin still supports compound units and scaling.
    assert_eq!(eval_top(&["100J 10K /"]), "10 J/K");

    // Multiplying, dividing, exponentiating, or taking modulo of affine temperatures is rejected.
    let mut calc = Calculator::new();
    for bad in [
        "20degC 2 *",
        "20degC 2 /",
        "10degC 50degF /",
        "32degF 1m /",
        "20degC 2 ^",
        "20degC 10degC %",
        "1 degC /",
    ] {
        assert!(
            matches!(calc.eval_line(bad), Err(CalcError::InvalidOperation(_))),
            "expected InvalidOperation for `{bad}`"
        );
    }
}

#[test]
fn bare_unit_simplify_and_sqrt_require_unitary_scale() {
    assert_eq!(eval_top(&["kg m * s 2 ^ / simplify"]), "N");
    assert_eq!(eval_top(&["m 2 ^ sqrt"]), "m");

    let mut calc = Calculator::new();
    assert!(matches!(
        calc.eval_line("ft simplify"),
        Err(CalcError::InvalidOperation(_))
    ));
    assert!(matches!(
        calc.eval_line("acre sqrt"),
        Err(CalcError::InvalidOperation(_))
    ));

    // With a numeric value attached, `acre sqrt` works with full Decimal precision.
    calc.eval_line("1 acre * sqrt").unwrap();
    assert_approx(calc.top().unwrap(), 63.61490723407525, Some("m"), 1e-12);
}

#[test]
fn bitwise_shift_overflow_and_large_right_shifts() {
    let mut calc = Calculator::new();
    // Silent wraparound regression: (1 << 95) << 33 must overflow, not wrap to 0.
    assert!(matches!(
        calc.eval_line("1 95 << 33 <<"),
        Err(CalcError::Overflow)
    ));
    assert!(matches!(
        calc.eval_line("1 96 <<"),
        Err(CalcError::Overflow)
    ));

    // Shifting 0 left by any non-negative amount stays 0.
    assert_eq!(eval_top(&["0 100 <<"]), "0");

    // Right shifts >= 96 or >= 128 saturate cleanly (arithmetic shift).
    assert_eq!(eval_top(&["1 96 >>"]), "0");
    assert_eq!(eval_top(&["0 200 >>"]), "0");
    assert_eq!(eval_top(&["-1 200 >>"]), "-1");
}

#[test]
fn formatting_edge_cases() {
    // Negative zero in Fixed mode must format as "0.00", not "-0.00".
    let mut calc = Calculator::new();
    calc.eval_line("-0.001 2 fix").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "0.00");

    // >24-digit integer in HEX must not lose low bits to round_sf(24).
    calc.eval_line("clear 0x1_0000_0000_0000_0000_0001 hex")
        .unwrap();
    assert_eq!(
        calc.format_value(calc.top().unwrap()).0,
        "0x1_0000_0000_0000_0000_0001"
    );

    // Zero in SCI/ENG and negative engineering exponent.
    calc.eval_line("clear dec 0 sci").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "0");
    calc.eval_line("clear 0.0012 eng").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "1.2e-3");
}

#[test]
fn sum_and_mean_validate_single_item_types() {
    let mut calc = Calculator::new();
    assert!(matches!(
        calc.eval_line("'x sum"),
        Err(CalcError::InvalidOperation(_))
    ));
    assert!(matches!(
        calc.eval_line("m mean"),
        Err(CalcError::InvalidOperation(_))
    ));
}

#[test]
fn undo_redo_restores_modes_and_format() {
    let mut calc = Calculator::new();
    calc.eval_line("123.456").unwrap();
    calc.eval_line("2 fix").unwrap();
    assert_eq!(calc.format_options().number_format, NumberFormat::Fixed(2));

    calc.undo().unwrap();
    assert_eq!(calc.format_options().number_format, NumberFormat::Normal);
    assert_eq!(calc.top().unwrap().to_string(), "123.456");

    calc.redo().unwrap();
    assert_eq!(calc.format_options().number_format, NumberFormat::Fixed(2));

    calc.eval_line("degmode").unwrap();
    assert_eq!(calc.angle_mode(), AngleMode::Degrees);
    calc.undo().unwrap();
    assert_eq!(calc.angle_mode(), AngleMode::Radians);
}

#[test]
fn math_and_stack_edge_cases() {
    assert_eq!(eval_top(&["4 inv"]), "0.25");
    assert_eq!(eval_top(&["1 2 over + +"]), "4");
    assert_eq!(eval_top(&["1 2 3 rot"]), "1");
    assert_eq!(eval_top(&["-2.3 floor"]), "-3");
    assert_eq!(eval_top(&["2.3 ceil"]), "3");
    assert_eq!(eval_top(&["2.6 round"]), "3");
    assert_eq!(eval_top(&["1e3Hz kHz to"]), "1 kHz");

    let mut calc = Calculator::new();
    assert!(matches!(
        calc.eval_line("0 0 /"),
        Err(CalcError::DivisionByZero)
    ));
    assert!(matches!(
        calc.eval_line("0 -1 ^"),
        Err(CalcError::DivisionByZero)
    ));
    assert!(matches!(
        calc.eval_line("0 ln"),
        Err(CalcError::MathDomainError(_))
    ));
    // Negative log10 auto-promotes to complex: ln(-1) / ln(10) = (pi / ln(10)) i.
    calc.eval_line("-1 log10").unwrap();
    assert!(matches!(calc.top(), Some(Value::Complex(_))));
    calc.clear();
    assert!(matches!(
        calc.eval_line("0 log2"),
        Err(CalcError::MathDomainError(_))
    ));
}

#[test]
fn catalog_matches_lexer_and_registry() {
    use fullstack_core::ReferenceKind;
    use fullstack_core::lexer::{Token, tokenize};
    use fullstack_core::units::registry;

    for entry in fullstack_core::all_entries() {
        match entry.kind {
            ReferenceKind::Command | ReferenceKind::Constant => {
                // Skip non-token syntax descriptions like `'name`, `help [q]`, `0xff`.
                if entry.name.contains(' ')
                    || entry.name.starts_with('\'')
                    || entry.name.starts_with("0x")
                    || entry.name.starts_with("help")
                {
                    continue;
                }
                let toks = tokenize(entry.name).unwrap_or_else(|e| {
                    panic!("catalog command `{}` failed to lex: {e}", entry.name)
                });
                assert!(
                    matches!(toks.as_slice(), [Token::Command(_)]),
                    "catalog command `{}` did not lex as Command: {toks:?}",
                    entry.name
                );
                for alias in entry
                    .aliases
                    .split(',')
                    .map(str::trim)
                    .filter(|a| !a.is_empty())
                {
                    if alias.contains(' ') || alias.starts_with("0b") || alias.starts_with("0o") {
                        continue;
                    }
                    let atoks = tokenize(alias).unwrap_or_else(|e| {
                        panic!(
                            "catalog alias `{alias}` for `{}` failed to lex: {e}",
                            entry.name
                        )
                    });
                    assert!(
                        matches!(atoks.as_slice(), [Token::Command(_)]),
                        "catalog alias `{alias}` did not lex as Command: {atoks:?}"
                    );
                }
            }
            ReferenceKind::Unit => {
                assert!(
                    registry::lookup(entry.name).is_some(),
                    "catalog unit `{}` missing from registry",
                    entry.name
                );
                for alias in entry
                    .aliases
                    .split(',')
                    .map(str::trim)
                    .filter(|a| !a.is_empty())
                {
                    assert!(
                        registry::lookup(alias).is_some(),
                        "catalog unit alias `{alias}` for `{}` missing from registry",
                        entry.name
                    );
                }
            }
            ReferenceKind::Shortcut => {}
        }
    }
}

#[test]
fn parses_help_commands_consistently() {
    assert_eq!(fullstack_core::parse_help_command("help"), Some(""));
    assert_eq!(fullstack_core::parse_help_command("  HELP  "), Some(""));
    assert_eq!(fullstack_core::parse_help_command("?"), Some(""));
    assert_eq!(fullstack_core::parse_help_command("help sin"), Some("sin"));
    assert_eq!(
        fullstack_core::parse_help_command("help   temperature celsius"),
        Some("temperature celsius")
    );
    assert_eq!(fullstack_core::parse_help_command("helper"), None);
    assert_eq!(fullstack_core::parse_help_command("5 3 +"), None);
}

proptest! {
    #[test]
    fn length_conversion_roundtrip(val in -1_000_000i64..1_000_000i64) {
        let mut calc = Calculator::new();
        let line = format!("{val} ft * m to ft to");
        calc.eval_line(&line).unwrap();
        if let Some(Value::Quantity(res, u)) = calc.top() {
            assert_eq!(u.to_string(), "ft");
            prop_assert_eq!(res, &Number::from_i64(val));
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

    #[test]
    fn failed_line_never_mutates_state(
        a in -1000i64..1000,
        b in -1000i64..1000,
    ) {
        let mut calc = Calculator::new();
        calc.eval_line(&format!("{a}")).unwrap();
        let before = calc.export_state();
        let res = calc.eval_line(&format!("{b} + degmode 1 'tmp sto bogus_token"));
        prop_assert!(res.is_err());
        prop_assert_eq!(calc.export_state(), before);
    }

    #[test]
    fn unit_mul_div_cancels_cleanly(
        a in -10_000i64..10_000,
        b in prop_oneof![-10_000i64..0, 1i64..10_000],
    ) {
        let mut calc = Calculator::new();
        calc.eval_line(&format!("{a}m {b}s * {b}s /")).unwrap();
        if let Some(Value::Quantity(res, u)) = calc.top() {
            prop_assert_eq!(u.to_string(), "m");
            prop_assert_eq!(res, &Number::from_i64(a));
        } else {
            prop_assert!(false, "expected Quantity");
        }
    }
}

#[test]
fn lastx_tracks_compute_ops_and_persists() {
    let mut calc = Calculator::new();
    // Before any compute op, lastx errors cleanly.
    assert!(matches!(
        calc.eval_line("lastx"),
        Err(CalcError::InvalidOperation(_))
    ));

    // Binary op saves top-of-stack operand (rhs).
    calc.eval_line("10 4 /").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "2.5");
    assert_eq!(calc.last_x().unwrap().to_string(), "4");

    // Pure stack shuffles and mode changes do not overwrite last_x.
    calc.eval_line("dup swap drop hex dec degmode radmode")
        .unwrap();
    assert_eq!(calc.last_x().unwrap().to_string(), "4");

    // `lastx` / `lx` recalls it without mutating last_x.
    calc.eval_line("lastx").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "4");
    calc.eval_line("drop lx").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "4");

    // Unary quantity op saves the quantity.
    calc.eval_line("clear 3m scalar").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "3");
    calc.eval_line("lastx").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "3 m");

    // Failed op does not overwrite last_x.
    assert!(calc.eval_line("0 /").is_err());
    assert_eq!(calc.last_x().unwrap().to_string(), "3 m");

    // Undo / redo restores last_x.
    calc.eval_line("clear 9 sqrt").unwrap();
    assert_eq!(calc.last_x().unwrap().to_string(), "9");
    calc.undo().unwrap();
    assert_eq!(calc.last_x().unwrap().to_string(), "3 m");
    calc.redo().unwrap();
    assert_eq!(calc.last_x().unwrap().to_string(), "9");

    // State export / import preserves last_x.
    let state = calc.export_state();
    let restored = Calculator::from_state(state);
    assert_eq!(restored.last_x().unwrap().to_string(), "9");
}

#[test]
fn stat_functions_scalars_and_units() {
    // Classic dataset: [2, 4, 4, 4, 5, 5, 7, 9] -> mean=5, pvar=4, pstdev=2, var=32/7.
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] smin"]), "2");
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] minimum"]), "2");
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] smax"]), "9");
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] max"]), "9");
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] maximum"]), "9");
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] median"]), "4.5");
    assert_eq!(eval_top(&["[10 2 8] med"]), "8");
    assert_eq!(eval_top(&["[2 3 4] prod"]), "24");
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] pvar"]), "4");
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] pstdev"]), "2");
    assert_eq!(eval_top(&["[2 4 4 4 5 5 7 9] pdev"]), "2");

    let mut calc = Calculator::new();
    calc.eval_line("[2 4 4 4 5 5 7 9] var").unwrap();
    assert_approx(calc.top().unwrap(), 32.0 / 7.0, None, 1e-9);
    calc.eval_line("clear [2 4 4 4 5 5 7 9] stdev").unwrap();
    assert_approx(calc.top().unwrap(), (32.0_f64 / 7.0).sqrt(), None, 1e-9);
    calc.eval_line("clear [2 4 4 4 5 5 7 9] sdev").unwrap();
    assert_approx(calc.top().unwrap(), (32.0_f64 / 7.0).sqrt(), None, 1e-9);

    // Stats only consume the list on TOS, preserving older stack entries.
    let mut keep = Calculator::new();
    keep.eval_line("99 [10 20 30] mean").unwrap();
    assert_eq!(keep.stack().len(), 2);
    assert_eq!(keep.stack()[0].to_string(), "99");
    assert_eq!(keep.stack()[1].to_string(), "20");

    // Single-element population variance/stdev = 0; sample variance/stdev errors.
    assert_eq!(eval_top(&["[42] pvar"]), "0");
    assert_eq!(eval_top(&["[42] pstdev"]), "0");
    let mut calc = Calculator::new();
    calc.eval_line("[42]").unwrap();
    assert!(matches!(
        calc.eval_line("var"),
        Err(CalcError::InvalidOperation(_))
    ));
    assert!(matches!(
        calc.eval_line("stdev"),
        Err(CalcError::InvalidOperation(_))
    ));

    // Unit-aware stats convert to first element's unit.
    assert_eq!(eval_top(&["[1m 50cm 200cm] smin"]), "0.5 m");
    assert_eq!(eval_top(&["[1m 50cm 200cm] smax"]), "2 m");
    assert_eq!(eval_top(&["[1m 50cm 200cm] median"]), "1 m");
    assert_eq!(eval_top(&["[2m 4m 6m] stdev"]), "2 m");
    assert_eq!(eval_top(&["[2m 4m 6m] var"]), "4 m^2");
    assert_eq!(eval_top(&["[2m 3m 4m] prod"]), "24 m^3");

    // Affine temperatures work for order stats, rejected for variance/stdev.
    assert_eq!(eval_top(&["[0degC 212degF 20degC] median"]), "20 degC");
    assert_eq!(eval_top(&["[0degC 212degF 20degC] smax"]), "100 degC");
    let mut calc = Calculator::new();
    calc.eval_line("[20degC 30degC]").unwrap();
    assert!(matches!(
        calc.eval_line("stdev"),
        Err(CalcError::InvalidOperation(_))
    ));

    // Dimension mismatch fails cleanly.
    let mut calc = Calculator::new();
    calc.eval_line("[1m 2s]").unwrap();
    assert!(matches!(
        calc.eval_line("smin"),
        Err(CalcError::DimensionMismatch { .. })
    ));
}

#[test]
fn programmer_functions_and_unit_non_collision() {
    // Unsigned & signed width casts.
    assert_eq!(eval_top(&["0x0f ~ u8"]), "240");
    assert_eq!(eval_top(&["0x1234 u8"]), "52");
    assert_eq!(eval_top(&["0x12345 u16"]), "9029");
    assert_eq!(eval_top(&["-1 u32"]), "4294967295");
    let mut calc = Calculator::new();
    calc.eval_line("-1 u64").unwrap();
    assert_eq!(calc.top(), Some(&Value::Scalar(Number::from_u64(u64::MAX))));
    calc.eval_line("hex").unwrap();
    assert_eq!(
        calc.format_value(calc.top().unwrap()).0,
        "0xffff_ffff_ffff_ffff"
    );
    assert_eq!(eval_top(&["0xff i8"]), "-1");
    assert_eq!(eval_top(&["0x80 i8"]), "-128");
    assert_eq!(eval_top(&["0x8000 i16"]), "-32768");
    assert_eq!(eval_top(&["0xffffffff i32"]), "-1");
    assert_eq!(eval_top(&["0xffffffffffffffff i64"]), "-1");

    // Bit inspection.
    assert_eq!(eval_top(&["0 popcnt"]), "0");
    assert_eq!(eval_top(&["0b101101 popcnt"]), "4");
    assert_eq!(eval_top(&["0x1000 ctz"]), "12");
    assert_eq!(eval_top(&["-8 ctz"]), "3");
    assert_eq!(eval_top(&["0 bitlen"]), "0");
    assert_eq!(eval_top(&["1 bitlen"]), "1");
    assert_eq!(eval_top(&["255 bitlen"]), "8");
    assert_eq!(eval_top(&["256 bitlen"]), "9");

    // Domain errors on popcnt/bitlen/ctz.
    let mut calc = Calculator::new();
    assert!(matches!(
        calc.eval_line("-1 popcnt"),
        Err(CalcError::MathDomainError(_))
    ));
    assert!(matches!(
        calc.eval_line("-1 bitlen"),
        Err(CalcError::MathDomainError(_))
    ));
    assert!(matches!(
        calc.eval_line("0 ctz"),
        Err(CalcError::MathDomainError(_))
    ));

    // Byte swaps.
    assert_eq!(eval_top(&["0x1234 bswap16"]), "13330"); // 0x3412
    assert_eq!(eval_top(&["0x12345678 bswap32"]), "2018915346"); // 0x78563412
    calc.eval_line("clear 0x0102030405060708 bswap64").unwrap();
    assert_eq!(
        calc.top(),
        Some(&Value::Scalar(Number::from_u64(0x0807_0605_0403_0201u64)))
    );

    // Mask & pow2 helpers.
    assert_eq!(eval_top(&["0 mask"]), "0");
    assert_eq!(eval_top(&["8 mask"]), "255");
    assert_eq!(eval_top(&["32 mask"]), "4294967295");
    calc.eval_line("clear 96 mask").unwrap();
    assert_eq!(
        calc.top(),
        Some(&Value::Scalar(Number::from_u128((1u128 << 96) - 1)))
    );
    assert_eq!(eval_top(&["0 pow2"]), "1");
    assert_eq!(eval_top(&["5 pow2"]), "32");
    assert_eq!(eval_top(&["16 pow2"]), "65536");

    assert!(matches!(
        calc.eval_line("-1 mask"),
        Err(CalcError::MathDomainError(_))
    ));
    assert!(matches!(
        calc.eval_line("97 mask"),
        Err(CalcError::Overflow)
    ));
    assert!(matches!(
        calc.eval_line("-1 pow2"),
        Err(CalcError::MathDomainError(_))
    ));
    assert!(matches!(
        calc.eval_line("96 pow2"),
        Err(CalcError::Overflow)
    ));

    // Verify `min` (minute) and `bit` (data bit) units are not shadowed by new commands.
    assert_eq!(eval_top(&["300s min to"]), "5 min");
    assert_eq!(eval_top(&["16bit B to"]), "2 B");
}

#[test]
fn blocks_macros_eval_and_scoping() {
    let mut calc = Calculator::new();

    // Push a block, inspect display, execute with `eval`/`exec`.
    calc.eval_line("{  inv   swap inv + inv }").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "{inv swap inv + inv}");
    calc.eval_line("'par sto").unwrap();
    assert!(calc.stack().is_empty());

    // Bare name auto-executes the stored block.
    calc.eval_line("100 100 par").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "50");

    // `lastx` reflects the top-level operand passed into `par`, not internal `inv` steps!
    assert_eq!(calc.last_x().unwrap().to_string(), "100");

    // `'par ld` pushes the block without executing it; `eval` runs it.
    calc.eval_line("clear 60 30 'par ld").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "{inv swap inv + inv}");
    calc.eval_line("eval").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "20");
    assert_eq!(calc.last_x().unwrap().to_string(), "30");

    // Nested blocks and no-whitespace delimiters work cleanly.
    assert_eq!(eval_top(&["5{{2 *} eval 1 +}eval"]), "11");

    // Lex-time validation catches typos immediately, while variable resolution is deferred.
    assert!(calc.eval_line("{1 2 @@@}").is_err());
    assert!(calc.eval_line("{1 2 +").is_err());
    assert!(calc.eval_line("1 2 +}").is_err());
    calc.eval_line("clear {x 2 *} 'dx sto").unwrap();
    assert!(calc.eval_line("dx").is_err()); // `x` not yet defined
    calc.eval_line("7 'x sto dx").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "14");
    calc.eval_line("clear 10 'x sto dx").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "20");

    // Deleting a session macro removes it.
    calc.eval_line("'dx del").unwrap();
    assert!(calc.eval_line("dx").is_err());

    // Self-recursion hits call-depth limit cleanly and rolls back atomically.
    calc.eval_line("clear 42 {loop} 'loop sto").unwrap();
    assert!(matches!(
        calc.eval_line("loop"),
        Err(CalcError::InvalidOperation(_))
    ));
    assert_eq!(calc.top().unwrap().to_string(), "42");

    // Non-recursive step-budget explosion (2^15 steps via doubling macros) is also bounded.
    calc.eval_line("clear {1 drop} 's0 sto").unwrap();
    for i in 1..=14 {
        let prev = i - 1;
        calc.eval_line(&format!("{{s{prev} s{prev}}} 's{i} sto"))
            .unwrap();
    }
    assert!(matches!(
        calc.eval_line("s14"),
        Err(CalcError::InvalidOperation(_))
    ));
}

#[test]
fn config_macros_fallback_and_shadowing() {
    let mut calc = Calculator::new();
    calc.set_config_macro("c2f", "degC * degF to").unwrap();
    assert!(calc.set_config_macro("sin", "1 +").is_err()); // reserved command
    assert!(calc.set_config_macro("km", "1 +").is_err()); // reserved unit
    assert!(calc.set_config_macro("1bad", "1 +").is_err()); // invalid ident
    assert!(calc.set_config_macro("badbody", "{1 +").is_err()); // syntax error

    // Config macro runs directly and can be inspected via `load`.
    calc.eval_line("100 c2f").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "212 degF");
    calc.eval_line("clear 'c2f load").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "{degC * degF to}");

    // Session `sto` shadows config macro; `'c2f del` restores config macro fallback.
    calc.eval_line("clear {2 *} 'c2f sto 10 c2f").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "20");
    calc.eval_line("clear 'c2f del 0 c2f").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "32 degF");

    // Config macros are NOT exported into CalculatorState (session persistence).
    let state = calc.export_state();
    assert!(state.vars.is_empty());
}

#[test]
fn compound_unit_and_glued_quantity_literals() {
    // Glued compound quantities & bare compound units with `to`.
    assert_eq!(eval_top(&["5mi/hr km/hr to"]), "8.04672 km/hr");
    assert_eq!(eval_top(&["100ft^2"]), "100 ft^2");
    assert_eq!(eval_top(&["9.81m/s^2"]), "9.81 m/s^2");
    assert_eq!(eval_top(&["10kW*hr J to"]), "36000000 J");
    assert_eq!(eval_top(&["3e8m/s"]), "300000000 m/s");

    // Parenthesized grouping and left-associative division.
    assert_eq!(eval_top(&["100J/(mol*K)"]), "100 J/(mol*K)");
    assert_eq!(eval_top(&["100J/mol/K"]), "100 J/(mol*K)");
    assert_eq!(eval_top(&["50W/(m^2*K)"]), "50 W/(m^2*K)");

    // Negative exponents and leading-division quantities.
    assert_eq!(eval_top(&["60/s"]), "60 1/s");
    assert_eq!(eval_top(&["60/min s^-1 to"]), "1 1/s");
    assert_eq!(eval_top(&["60/min Hz to"]), "1 Hz");

    // Copy-paste round-trip of displayed compound units works cleanly.
    let mut calc = Calculator::new();
    calc.eval_line("10N 2m *").unwrap();
    let displayed = calc.top().unwrap().to_string(); // "20 N*m"
    assert_eq!(displayed, "20 N*m");
    calc.eval_line("clear 20N*m J to").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "20 J");

    // Dimensionless cancellation in glued compound quantities yields a scalar.
    assert_eq!(eval_top(&["5km/m"]), "5000");

    // Non-unit expressions like `5/2` and `foo/bar` are NOT parsed as units.
    let mut calc = Calculator::new();
    assert!(matches!(
        calc.eval_line("5/2"),
        Err(CalcError::UnknownToken(_))
    ));
    assert!(matches!(
        calc.eval_line("foo/bar"),
        Err(CalcError::UnknownToken(_))
    ));

    // Affine temperatures cannot be used in compound unit expressions.
    assert!(matches!(
        calc.eval_line("20degC/m"),
        Err(CalcError::InvalidOperation(_))
    ));
    assert!(matches!(
        calc.eval_line("degC^2"),
        Err(CalcError::InvalidOperation(_))
    ));
}

#[test]
fn fraction_and_mixed_display_modes() {
    let mut calc = Calculator::new();
    calc.eval_line("1.375 16 frac").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "11/8");
    assert_eq!(calc.status_pills(), vec!["FRAC 16"]);

    calc.eval_line("16 mixed").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "1 3/8");
    assert_eq!(calc.status_pills(), vec!["MIXED 16"]);

    // Negative values and pure fractional values (< 1).
    calc.eval_line("clear -1.375").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "-1 3/8");
    calc.eval_line("16 frac").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "-11/8");
    calc.eval_line("clear -0.375 16 mixed").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "-3/8");

    // Divisor-grid snapping: /16 only produces denominators dividing 16 (never 2/5!).
    calc.eval_line("clear 0.4 16 frac").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "3/8");
    calc.eval_line("clear 1.99 16 mixed").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "2");
    calc.eval_line("clear 1.95 16 mixed").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "1 15/16");

    // Cooking grid (/24) cleanly represents halves, thirds, quarters, sixths, eighths.
    calc.eval_line("clear 1 3 / 24 mixed").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "1/3");
    calc.eval_line("clear 2 3 / 24 mixed").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "2/3");
    calc.eval_line("clear 0.375 24 mixed").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "3/8");

    // Works seamlessly with quantities (e.g. imperial inches).
    calc.eval_line("clear 1.37in 16 mixed").unwrap();
    let (num, unit) = calc.format_value(calc.top().unwrap());
    assert_eq!(num, "1 3/8");
    assert_eq!(unit.as_deref(), Some("in"));

    // Integers and zero stay clean without `/1`.
    calc.eval_line("clear 0").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "0");
    calc.eval_line("clear 5").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "5");

    // Invalid max denominators fail cleanly.
    assert!(matches!(
        calc.eval_line("1 frac"),
        Err(CalcError::InvalidOperation(_))
    ));
    assert!(matches!(
        calc.eval_line("100001 mixed"),
        Err(CalcError::InvalidOperation(_))
    ));
    assert!(matches!(
        calc.eval_line("2.5 frac"),
        Err(CalcError::InvalidOperation(_))
    ));
}

#[test]
fn exact_rational_identities_and_unit_conversions() {
    let mut calc = Calculator::new();
    calc.eval_line("1 3 / 3 *").unwrap();
    assert_eq!(calc.top(), Some(&Value::Scalar(Number::one())));

    calc.eval_line("clear 0.1 0.2 +").unwrap();
    assert_eq!(calc.top(), Some(&Value::Scalar(Number::from_ratio(3, 10))));

    // Perfect rational square roots stay exact.
    calc.eval_line("clear 9 4 / sqrt").unwrap();
    assert_eq!(calc.top(), Some(&Value::Scalar(Number::from_ratio(3, 2))));

    // Exact rational unit conversions: 1/3 ft == 4 in.
    calc.eval_line("clear 1 3 / ft * in to").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "4 in");
    assert!(matches!(
        calc.top(),
        Some(Value::Quantity(Number::Exact(_), _))
    ));

    // Exact affine temperature round-trip: 100 degF -> degC -> degF == 100 degF.
    calc.eval_line("clear 100degF degC to degF to").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "100 degF");
    assert!(matches!(
        calc.top(),
        Some(Value::Quantity(Number::Exact(_), _))
    ));

    // Exact Pythagorean triple in hypot stays Exact.
    calc.eval_line("clear 3 4 hypot").unwrap();
    assert_eq!(calc.top(), Some(&Value::Scalar(Number::from_i64(5))));
}

#[test]
fn scientific_dynamic_range_beyond_decimal_limits() {
    // Planck's constant (~6.626e-34) no longer underflows to zero.
    assert_eq!(eval_top(&["6.62607015e-34"]), "6.62607015e-34");
    // Solar mass (~1.98847e30 kg) no longer overflows.
    assert_eq!(eval_top(&["1.98847e30 kg *"]), "1.98847e30 kg");
    // Large products and exponentials.
    assert_eq!(eval_top(&["1e100 1e100 *"]), "1e200");
    assert_eq!(eval_top(&["100 !"]), "9.33262154439441526816992e157");
    let mut calc = Calculator::new();
    calc.eval_line("70 exp").unwrap();
    assert_approx(calc.top().unwrap(), 70.0_f64.exp(), None, 1e18);
    // Very tiny trig argument does not get falsely snapped to 0.
    assert_eq!(eval_top(&["1e-30 sin"]), "1e-30");
}

#[test]
fn high_precision_transcendentals() {
    // 256-bit precision yields clean 24-digit display without f64 artifacts.
    assert_eq!(eval_top(&["pi 6 / sin"]), "0.5");
    assert_eq!(eval_top(&["pi cos"]), "-1");
    assert_eq!(eval_top(&["pi sin"]), "0");
    assert_eq!(eval_top(&["10 exp ln"]), "10");
    assert_eq!(eval_top(&["2 0.5 ^ 2 ^"]), "2");
}

#[test]
fn rational_demotion_cap_prevents_blowup() {
    let mut calc = Calculator::new();
    // Repeatedly squaring 2/3 doubles bit length each step; after 11 squarings
    // denominator has > 1024 bits and must auto-demote to Approx cleanly.
    calc.eval_line("2 3 /").unwrap();
    for _ in 0..12 {
        calc.eval_line("dup *").unwrap();
    }
    assert!(matches!(calc.top(), Some(Value::Scalar(Number::Approx(_)))));
    assert!(!calc.top().unwrap().to_string().is_empty());
}

proptest! {
    #[test]
    fn lossless_serde_roundtrip_exact_and_approx(
        num in -1_000_000i64..1_000_000i64,
        den in 1u64..1_000_000u64,
    ) {
        let mut calc = Calculator::new();
        calc.eval_line(&format!("{num} {den} /")).unwrap();
        // Also push an Approx value derived from the rational.
        calc.eval_line(&format!("{num} {den} / sin")).unwrap();

        let state = calc.export_state();
        let json = serde_json::to_string(&state).unwrap();
        let decoded: fullstack_core::CalculatorState = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(state, decoded);
    }
}

#[test]
fn exact_rational_and_mixed_display_modes() {
    let mut calc = Calculator::new();

    // `rat` is zero-arg and does not pop the stack.
    calc.eval_line("1 3 / rat").unwrap();
    assert_eq!(calc.status_pills(), vec!["RAT"]);
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "1/3");

    // Exact improper fraction with units (100 °F = 340/9 °C).
    calc.eval_line("clear 100degF degC to").unwrap();
    let (num, unit) = calc.format_value(calc.top().unwrap());
    assert_eq!(num, "340/9");
    assert_eq!(unit.as_deref(), Some("degC"));

    // Switch to exact mixed rational (`mrat`).
    calc.eval_line("mrat").unwrap();
    assert_eq!(calc.status_pills(), vec!["MRAT"]);
    let (num, unit) = calc.format_value(calc.top().unwrap());
    assert_eq!(num, "37 7/9");
    assert_eq!(unit.as_deref(), Some("degC"));

    // Negative improper and mixed fractions.
    calc.eval_line("clear -11 8 /").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "-1 3/8");
    calc.eval_line("rat").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "-11/8");

    // Integers and zero stay clean without `/1`.
    calc.eval_line("clear 0").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "0");
    calc.eval_line("clear 42").unwrap();
    assert_eq!(calc.format_value(calc.top().unwrap()).0, "42");

    // Irrationals (`Approx`) fall back cleanly to decimal notation.
    calc.eval_line("clear 2 sqrt").unwrap();
    assert!(
        calc.format_value(calc.top().unwrap())
            .0
            .starts_with("1.414213562373095")
    );

    // Huge denominators (> 1,000,000) fall back to decimal for readability.
    calc.eval_line("clear 1 1000001 /").unwrap();
    assert!(!calc.format_value(calc.top().unwrap()).0.contains('/'));
}

fn assert_close(actual: &str, expected: f64, tol: f64) {
    let val: f64 = actual
        .parse()
        .unwrap_or_else(|e| panic!("expected float, got `{actual}`: {e}"));
    assert!(
        (val - expected).abs() <= tol,
        "expected {expected} ± {tol}, got {val} (raw `{actual}`)"
    );
}

#[test]
fn phase5_percentages() {
    let mut calc = Calculator::new();
    calc.eval_line("200 15 pct").unwrap();
    assert_eq!(calc.stack().len(), 2);
    assert_eq!(calc.stack()[0].to_string(), "200");
    assert_eq!(calc.stack()[1].to_string(), "30");
    calc.eval_line("+").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "230");

    assert_eq!(eval_top(&["200 15 pct -"]), "170");
    assert_eq!(eval_top(&["100m 15 pct +"]), "115 m");
    assert_eq!(eval_top(&["80 100 pctchg"]), "25");
    assert_eq!(eval_top(&["100 80 %chg"]), "-20");
    assert_eq!(eval_top(&["1m 150cm pctchg"]), "50");
    assert_eq!(eval_top(&["200 50 pcttot"]), "25");
    assert_eq!(eval_top(&["2km 500m %tot"]), "25");

    let mut err_calc = Calculator::new();
    assert!(matches!(
        err_calc.eval_line("0 10 pctchg"),
        Err(CalcError::DivisionByZero)
    ));
    assert!(matches!(
        err_calc.eval_line("0 10 pcttot"),
        Err(CalcError::DivisionByZero)
    ));
}

#[test]
fn phase5_expanded_math_and_number_theory() {
    // Inverse hyperbolic round-trips and domain checks.
    assert_close(&eval_top(&["1.5 sinh asinh"]), 1.5, 1e-12);
    assert_close(&eval_top(&["2.5 cosh acosh"]), 2.5, 1e-12);
    assert_close(&eval_top(&["0.4 tanh atanh"]), 0.4, 1e-12);

    let mut calc = Calculator::new();
    // 0.5 acosh auto-promotes to complex (pi/3 * i).
    calc.eval_line("0.5 acosh").unwrap();
    assert!(matches!(calc.top(), Some(Value::Complex(_))));
    calc.clear();
    assert!(matches!(
        calc.eval_line("1 atanh"),
        Err(CalcError::MathDomainError(_))
    ));

    // Cube root: scalars (including negative exact) and cubic units.
    assert_eq!(eval_top(&["27 cbrt"]), "3");
    assert_eq!(eval_top(&["-8 cbrt"]), "-2");
    assert_eq!(eval_top(&["8 27 / cbrt"]), "0.666666666666666666666667");
    assert_eq!(eval_top(&["8m3 cbrt"]), "2 m");
    assert_eq!(eval_top(&["27L cbrt"]), "0.3 m");
    assert_eq!(eval_top(&["m3 cbrt"]), "m");

    // Arbitrary-base log.
    assert_close(&eval_top(&["81 3 logn"]), 4.0, 1e-12);
    assert_close(&eval_top(&["1024 2 logb"]), 10.0, 1e-12);

    // Combinatorics.
    assert_eq!(eval_top(&["52 5 comb"]), "2598960");
    assert_eq!(eval_top(&["10 3 ncr"]), "120");
    assert_eq!(eval_top(&["10 3 perm"]), "720");
    assert_eq!(eval_top(&["5 0 npr"]), "1");

    // Binary min2/max2, clamp, sign, trunc, fract.
    assert_eq!(eval_top(&["3 7 min2"]), "3");
    assert_eq!(eval_top(&["3 7 max2"]), "7");
    assert_eq!(eval_top(&["1m 50cm min2"]), "0.5 m");
    assert_eq!(eval_top(&["15 0 10 clamp"]), "10");
    assert_eq!(eval_top(&["-5 0 10 clamp"]), "0");
    assert_eq!(eval_top(&["250cm 1m 2m clamp"]), "200 cm");
    assert_eq!(eval_top(&["-42 sign"]), "-1");
    assert_eq!(eval_top(&["0 sgn"]), "0");
    assert_eq!(eval_top(&["5m sign"]), "1");
    assert_eq!(eval_top(&["-3.75 trunc"]), "-3");
    assert_eq!(eval_top(&["-3.75 fract"]), "-0.75");
    assert_eq!(eval_top(&["3.25m trunc"]), "3 m");
    assert_eq!(eval_top(&["3.25m fract"]), "0.25 m");

    // Random in [0, 1).
    let r: f64 = eval_top(&["rand"]).parse().unwrap();
    assert!((0.0..1.0).contains(&r));

    // Primality and factorization.
    assert_eq!(eval_top(&["0 isprime"]), "0");
    assert_eq!(eval_top(&["1 isprime"]), "0");
    assert_eq!(eval_top(&["-7 isprime"]), "0");
    assert_eq!(eval_top(&["2 isprime"]), "1");
    assert_eq!(eval_top(&["999999937 isprime"]), "1");
    assert_eq!(eval_top(&["1000000007 isprime"]), "1");
    assert_eq!(eval_top(&["561 isprime"]), "0"); // Carmichael number

    let mut fcalc = Calculator::new();
    fcalc.eval_line("60 factor").unwrap();
    let factors: Vec<String> = fcalc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(factors, vec!["2", "2", "3", "5"]);

    fcalc.eval_line("clear 1000000007 factor").unwrap();
    assert_eq!(fcalc.stack().len(), 1);
    assert_eq!(fcalc.top().unwrap().to_string(), "1000000007");
    assert!(matches!(
        fcalc.eval_line("clear 1 factor"),
        Err(CalcError::MathDomainError(_))
    ));
}

#[test]
fn phase5_constants_and_engineering_units() {
    // Exact 2019 SI relationships.
    assert_eq!(eval_top(&["Na k_B * R - scalar"]), "0");
    assert_eq!(eval_top(&["Na q_e * faraday - scalar"]), "0");
    assert_close(&eval_top(&["tau pi /"]), 2.0, 1e-12);
    assert_close(&eval_top(&["phi dup * phi -"]), 1.0, 1e-12);
    assert_close(
        &eval_top(&["h_P hbar / scalar"]),
        std::f64::consts::TAU,
        1e-12,
    );
    assert_close(&eval_top(&["1 eps0 mu0 * / sqrt c / scalar"]), 1.0, 1e-9);
    assert_eq!(eval_top(&["atm0 atm to"]), "1 atm");

    // Engineering and Imperial units.
    assert_eq!(eval_top(&["60 rpm * Hz to"]), "1 Hz");
    assert_eq!(eval_top(&["3000rpm Hz to"]), "50 Hz");
    assert_eq!(eval_top(&["10Nm J to"]), "10 J");
    assert_eq!(eval_top(&["760Torr atm to"]), "1 atm");
    assert_eq!(eval_top(&["1MeV eV to"]), "1000000 eV");
    assert_eq!(eval_top(&["1GWh MWh to"]), "1000 MWh");
    assert_eq!(eval_top(&["1gal_uk L to"]), "4.54609 L");
    assert_eq!(eval_top(&["1ton_uk kg to"]), "1016.0469088 kg");
    assert_eq!(eval_top(&["10lm 2m2 / lux to"]), "5 lux");
    assert_eq!(eval_top(&["10angstrom nm to"]), "1 nm");
}

#[test]
fn phase5_stack_ops_and_hms() {
    let mut calc = Calculator::new();
    calc.eval_line("10 20 30 3 roll").unwrap();
    let s: Vec<String> = calc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(s, vec!["20", "30", "10"]);

    calc.eval_line("3 rolld").unwrap();
    let s: Vec<String> = calc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(s, vec!["10", "20", "30"]);

    calc.eval_line("nip").unwrap();
    let s: Vec<String> = calc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(s, vec!["10", "30"]);

    calc.eval_line("tuck").unwrap();
    let s: Vec<String> = calc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(s, vec!["30", "10", "30"]);

    calc.eval_line("clear 1 2 2dup").unwrap();
    let s: Vec<String> = calc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(s, vec!["1", "2", "1", "2"]);

    calc.eval_line("2drop").unwrap();
    let s: Vec<String> = calc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(s, vec!["1", "2"]);

    calc.eval_line("3 4 5 reverse").unwrap();
    let s: Vec<String> = calc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(s, vec!["5", "4", "3", "2", "1"]);

    calc.eval_line("3 dropn").unwrap();
    let s: Vec<String> = calc.stack().iter().map(ToString::to_string).collect();
    assert_eq!(s, vec!["5", "4"]);

    // `rev` remains the angle unit (revolutions/turns).
    assert_eq!(eval_top(&["1rev deg to"]), "360 deg");

    // HMS / DMS conversions.
    assert_eq!(eval_top(&["1.5 ->hms"]), "1.3");
    assert_eq!(eval_top(&["-1.5 ->hms"]), "-1.3");
    assert_eq!(eval_top(&["90min ->hms"]), "1.3");
    assert_eq!(eval_top(&["1.3015 hms-> ->hms"]), "1.3015");
    assert_eq!(eval_top(&["1.3 hms->"]), "1.5");
    assert_eq!(eval_top(&["-1.3 hms->"]), "-1.5");
}

#[test]
fn phase5_multibase_summary() {
    use fullstack_core::{Number, NumberBase, format_multibase_summary};

    let n = Number::from_i64(255);
    assert_eq!(format_multibase_summary(&n, NumberBase::Dec), None);
    assert_eq!(
        format_multibase_summary(&n, NumberBase::Hex).as_deref(),
        Some("DEC 255  ·  OCT 0o377  ·  BIN 0b1111_1111  ·  8b")
    );
    assert_eq!(
        format_multibase_summary(&n, NumberBase::Bin).as_deref(),
        Some("DEC 255  ·  HEX 0xff  ·  OCT 0o377  ·  8b")
    );
    // Non-integers return None.
    let frac = Number::from_ratio(3, 2);
    assert_eq!(format_multibase_summary(&frac, NumberBase::Hex), None);
    // Large >32-bit integers omit BIN to stay compact.
    let big = Number::from_u64(1u64 << 40);
    let summary = format_multibase_summary(&big, NumberBase::Hex).unwrap();
    assert!(!summary.contains("BIN"));
    assert!(summary.contains("41b"));
}

#[test]
fn phase6_financial_tvm_and_cashflows() {
    // 30-year mortgage: $200,000 at 6% APR (0.5%/month), FV = 0.
    let pmt = eval_top(&["0.005 360 200000 0 pmt"]);
    assert_close(&pmt, -1199.101050305505, 1e-9);

    // Round-trip PV, FV, NPER.
    let mut calc = Calculator::new();
    calc.eval_line("0.005 360 200000 0 pmt 'p store").unwrap();
    calc.eval_line("0.005 360 p 0 pv").unwrap();
    assert_close(&calc.top().unwrap().to_string(), 200000.0, 1e-9);
    calc.eval_line("clear 0.005 360 p 200000 fv").unwrap();
    assert_close(&calc.top().unwrap().to_string(), 0.0, 1e-9);
    calc.eval_line("clear 0.005 p 200000 0 nper").unwrap();
    assert_close(&calc.top().unwrap().to_string(), 360.0, 1e-9);

    // Zero-rate TVM.
    assert_eq!(eval_top(&["0 12 1200 0 pmt"]), "-100");
    assert_eq!(eval_top(&["0 12 -100 0 pv"]), "1200");
    assert_eq!(eval_top(&["0 12 -100 1200 fv"]), "0");
    assert_eq!(eval_top(&["0 -100 1200 0 nper"]), "12");

    // NPV and IRR (t = 0..n, list-scoped).
    let irr_str = eval_top(&["[-1000 300 400 500] irr"]);
    assert_close(&irr_str, 0.088963394692, 1e-9);

    // NPV at IRR is 0.
    let mut c2 = Calculator::new();
    c2.eval_line("[-1000 300 400 500] irr 'r store").unwrap();
    c2.eval_line("[-1000 300 400 500] r npv").unwrap();
    assert_close(&c2.top().unwrap().to_string(), 0.0, 1e-12);

    // Atomic rollback when IRR has no sign change.
    let mut c3 = Calculator::new();
    c3.eval_line("99 [100 200 300]").unwrap();
    assert!(matches!(
        c3.eval_line("irr"),
        Err(CalcError::MathDomainError(_))
    ));
    assert_eq!(c3.stack().len(), 2);
}

#[test]
fn phase6_numerical_solve_and_integrate() {
    // Root-finding: x^2 - 2 = 0 on [0, 2] -> sqrt(2).
    let root = eval_top(&["0 2 {dup * 2 -} solve"]);
    assert_close(&root, 2.0f64.sqrt(), 1e-14);

    // Dottie number: cos(x) - x = 0 on [0, 1].
    let dottie = eval_top(&["0 1 {dup cos swap -} solve"]);
    assert_close(&dottie, 0.7390851332151607, 1e-14);

    // Blocks can read user variables without mutating them.
    let mut calc = Calculator::new();
    calc.eval_line("9 'k store").unwrap();
    calc.eval_line("0 10 {dup * k -} solve").unwrap();
    assert_close(&calc.top().unwrap().to_string(), 3.0, 1e-14);
    assert_eq!(
        calc.vars().get("k"),
        Some(&Value::Scalar(fullstack_core::Number::from_i64(9)))
    );

    // Quadrature: sin on [0, pi] = 2, x^2 on [0, 1] = 1/3, sqrt(x) on [0, 1] = 2/3.
    assert_close(&eval_top(&["0 pi {sin} integrate"]), 2.0, 1e-14);
    assert_close(&eval_top(&["0 1 {dup *} integrate"]), 1.0 / 3.0, 1e-14);
    assert_close(&eval_top(&["0 1 {sqrt} integrate"]), 2.0 / 3.0, 1e-14);
    assert_eq!(eval_top(&["2 2 {dup *} integrate"]), "0");
    assert_close(&eval_top(&["pi 0 {sin} integrate"]), -2.0, 1e-14);

    // Unbracketed solve fails atomically.
    let mut c2 = Calculator::new();
    c2.eval_line("42").unwrap();
    assert!(matches!(
        c2.eval_line("1 2 {dup * 1 +} solve"),
        Err(CalcError::MathDomainError(_))
    ));
    assert_eq!(c2.stack().len(), 1);
    assert_eq!(c2.top().unwrap().to_string(), "42");

    // Block that promotes to complex inside real integrate fails cleanly.
    let mut c3 = Calculator::new();
    assert!(matches!(
        c3.eval_line("-1 1 {sqrt} integrate"),
        Err(CalcError::MathDomainError(_))
    ));
}

#[test]
fn phase6_complex_numbers_and_auto_promotion() {
    // Literals, construction, inspection, and demotion.
    assert_eq!(eval_top(&["i"]), "i");
    assert_eq!(eval_top(&["-i"]), "-i");
    assert_eq!(eval_top(&["3i"]), "3i");
    assert_eq!(eval_top(&["-2.5i"]), "-2.5i");
    assert_eq!(eval_top(&["3 4i +"]), "3 + 4i");
    assert_eq!(eval_top(&["3 4 rect"]), "3 + 4i");
    assert_eq!(eval_top(&["3 0 rect"]), "3");
    assert_eq!(eval_top(&["3 4i + re"]), "3");
    assert_eq!(eval_top(&["3 4i + im"]), "4");
    assert_eq!(eval_top(&["5 im"]), "0");
    assert_eq!(eval_top(&["3 4i + conj"]), "3 - 4i");
    assert_eq!(eval_top(&["3 4i + abs"]), "5");

    // Exact arithmetic & integer powers, with automatic demotion to Scalar.
    assert_eq!(eval_top(&["i dup *"]), "-1");
    assert_eq!(eval_top(&["1 i + 4 ^"]), "-4");
    assert_eq!(eval_top(&["3 4i + 3 4i - *"]), "25");
    assert_eq!(eval_top(&["1 2i + 1 2i - /"]), "-0.6 + 0.8i");

    // Euler's identity: automatic dust snapping & demotion.
    assert_eq!(eval_top(&["e i pi * ^"]), "-1");
    assert_eq!(eval_top(&["e i pi 2 / * ^"]), "i");

    // Polar construction and arg respect AngleMode and angle quantities.
    assert_eq!(eval_top(&["degmode 2 90 polar"]), "2i");
    assert_eq!(eval_top(&["2 90deg polar"]), "2i");
    assert_eq!(eval_top(&["degmode 1 i + arg"]), "45");
    assert_eq!(eval_top(&["gradmode i arg"]), "100");
    assert_close(&eval_top(&["i arg"]), std::f64::consts::FRAC_PI_2, 1e-14);

    // Automatic real-to-complex promotion.
    assert_eq!(eval_top(&["-1 sqrt"]), "i");
    assert_eq!(eval_top(&["-4 sqrt"]), "2i");
    assert_eq!(eval_top(&["-1 0.5 ^"]), "i");
    assert_eq!(eval_top(&["-1 ln im"]), eval_top(&["pi"]));
    assert_eq!(eval_top(&["-8 cbrt"]), "-2"); // Real negative cube root stays real.

    // Analytic trig/hyperbolic round-trips on complex values.
    let mut calc = Calculator::new();
    calc.eval_line("2 asin sin").unwrap();
    assert_close(&calc.top().unwrap().to_string(), 2.0, 1e-14);
    calc.eval_line("clear 2 acos cos").unwrap();
    assert_close(&calc.top().unwrap().to_string(), 2.0, 1e-14);
    calc.eval_line("clear 0.5 acosh cosh").unwrap();
    assert_close(&calc.top().unwrap().to_string(), 0.5, 1e-14);
    calc.eval_line("clear 2 atanh tanh").unwrap();
    assert_close(&calc.top().unwrap().to_string(), 2.0, 1e-14);

    // List stats sum/mean/prod work on complex lists.
    assert_eq!(eval_top(&["[1 2i + 3 4i +] sum"]), "4 + 6i");
    assert_eq!(eval_top(&["[1 2i + 3 4i +] mean"]), "2 + 3i");
    assert_eq!(eval_top(&["[1 i + 1 i -] prod"]), "2");

    // Formatting modes on complex values.
    let mut fc = Calculator::new();
    fc.eval_line("2 fix 3 1i +").unwrap();
    assert_eq!(
        fc.format_value(fc.top().unwrap()),
        ("3.00 + 1.00i".to_string(), None)
    );

    // Session serde round-trip preserves Value::Complex losslessly.
    let mut sc = Calculator::new();
    sc.eval_line("3 4i +").unwrap();
    let state = sc.export_state();
    let json = serde_json::to_string(&state).unwrap();
    let restored: fullstack_core::CalculatorState = serde_json::from_str(&json).unwrap();
    assert_eq!(state, restored);
}

#[test]
fn phase7_lists_literals_formatting_and_bridges() {
    // Mini-stack evaluation, commas, glued quantity formatting, round-tripping.
    assert_eq!(eval_top(&["[1 2 3]"]), "[1, 2, 3]");
    assert_eq!(eval_top(&["[1, 2, 3]"]), "[1, 2, 3]");
    assert_eq!(eval_top(&["[]"]), "[]");
    assert_eq!(eval_top(&["[1 2 + 3ft 4 5 *]"]), "[3, 3ft, 20]");
    assert_eq!(eval_top(&["[1m, 2m, 3km/hr]"]), "[1m, 2m, 3km/hr]");

    // Copy-paste round-trip of formatted list with glued quantities.
    let formatted = eval_top(&["[1m 2m 3km/hr]"]);
    assert_eq!(eval_top(&[&formatted]), formatted);

    // Nested lists and blocks inside lists.
    assert_eq!(eval_top(&["[[1 2] [3 4]]"]), "[[1, 2], [3, 4]]");
    assert_eq!(eval_top(&["[{1 +} {2 *}] len"]), "2");

    // Stack <-> list bridges (`pack`, `->list`, `unpack`).
    let mut calc = Calculator::new();
    calc.eval_line("10 20 30 pack").unwrap();
    assert_eq!(calc.stack().len(), 1);
    assert_eq!(calc.top().unwrap().to_string(), "[10, 20, 30]");
    calc.eval_line("unpack").unwrap();
    assert_eq!(calc.stack().len(), 3);
    assert_eq!(calc.top().unwrap().to_string(), "30");
    calc.eval_line("2 ->list").unwrap();
    assert_eq!(calc.stack().len(), 2);
    assert_eq!(calc.stack()[0].to_string(), "10");
    assert_eq!(calc.stack()[1].to_string(), "[20, 30]");

    // Purity: state-mutating and mode commands are rejected inside list literals.
    let mut p = Calculator::new();
    p.eval_line("5 'x store").unwrap();
    assert_eq!(eval_top(&["5 'x store [x x 2 *]"]), "[5, 10]");
    assert!(p.eval_line("[1 'y store]").is_err());
    assert!(p.eval_line("[degmode 90 sin]").is_err());
    assert!(p.eval_line("[1 clear]").is_err());

    // Head+tail summary formatting.
    let mut big = Calculator::new();
    big.eval_line("1 101 1 range").unwrap();
    if let Value::List(items) = big.top().unwrap() {
        let (summary, ellipsized) = Value::format_list_summary(items, big.format_options(), 8, 60);
        assert!(ellipsized);
        assert_eq!(summary, "[1, 2, 3, …, 99, 100] (100)");
    } else {
        panic!("expected list");
    }

    // Session serde round-trip preserves Value::List losslessly.
    let mut sc = Calculator::new();
    sc.eval_line("[1m 2m 3 4i +]").unwrap();
    let state = sc.export_state();
    let json = serde_json::to_string(&state).unwrap();
    let restored: fullstack_core::CalculatorState = serde_json::from_str(&json).unwrap();
    assert_eq!(state, restored);
}

#[test]
fn phase7_broadcasting_units_and_complex() {
    // Element-wise binary ops and scalar/unit broadcasting.
    assert_eq!(eval_top(&["[1 2 3] [4 5 6] +"]), "[5, 7, 9]");
    assert_eq!(eval_top(&["[1 2 3] 10 *"]), "[10, 20, 30]");
    assert_eq!(eval_top(&["10 [1 2 3] +"]), "[11, 12, 13]");
    assert_eq!(eval_top(&["[1 2 3] m *"]), "[1m, 2m, 3m]");
    assert_eq!(eval_top(&["[100cm 200cm] m to"]), "[1m, 2m]");
    assert_eq!(eval_top(&["[1m 2m] [50cm 100cm] +"]), "[1.5m, 3m]");
    assert_eq!(
        eval_top(&["[1000W 2000W] 1hr * simplify"]),
        "[3.6MJ, 7.2MJ]"
    );
    assert_eq!(eval_top(&["[1m 2m] scalar"]), "[1, 2]");

    // Length mismatch errors cleanly.
    let mut calc = Calculator::new();
    assert!(calc.eval_line("[1 2] [1 2 3] +").is_err());

    // Unary broadcasting (math, trig, rounding, complex inspection, bitwise).
    assert_eq!(eval_top(&["[-1 -2 3] abs"]), "[1, 2, 3]");
    assert_eq!(eval_top(&["[1 4 9] sqrt"]), "[1, 2, 3]");
    assert_eq!(eval_top(&["[1 2 3] neg"]), "[-1, -2, -3]");
    assert_eq!(eval_top(&["degmode [0 90 180] sin"]), "[0, 1, 0]");
    assert_eq!(eval_top(&["[1 2i + 3 4i -] conj"]), "[1-2i, 3+4i]");
    assert_eq!(eval_top(&["[1 2i + 3 4i -] re"]), "[1, 3]");
    assert_eq!(eval_top(&["[1 2i + 3 4i -] im"]), "[2, -4]");
    assert_eq!(eval_top(&["[-5 5 15] 0 10 clamp"]), "[0, 5, 10]");
    assert_eq!(eval_top(&["[0xff 0x0f] 0x0f &"]), "[15, 15]");
}

#[test]
fn phase7_vector_operations() {
    // Dot product (real, units, Hermitian complex).
    assert_eq!(eval_top(&["[1 2 3] [4 5 6] dot"]), "32");
    assert_eq!(eval_top(&["[1m 2m] [3N 4N] dot simplify"]), "11 J");
    assert_eq!(eval_top(&["[1 i] [1 i] dot"]), "2");
    assert_eq!(eval_top(&["[1 i] [i 1] dot"]), "0");
    assert_eq!(eval_top(&["[] [] dot"]), "0");

    // 3D cross product (including units: r x F = torque).
    assert_eq!(eval_top(&["[1 0 0] [0 1 0] cross"]), "[0, 0, 1]");
    assert_eq!(
        eval_top(&["[1m 0m 0m] [0N 5N 0N] cross"]),
        "[0m*N, 0m*N, 5m*N]"
    );

    // Magnitude (`mag` / `vnorm`) and `normalize`.
    assert_eq!(eval_top(&["[3 4] mag"]), "5");
    assert_eq!(eval_top(&["[3 4] vnorm"]), "5");
    assert_eq!(eval_top(&["[3m 400cm] mag"]), "5 m");
    assert_eq!(eval_top(&["[3 4i] mag"]), "5");
    assert_eq!(eval_top(&["[3m 4m] normalize"]), "[0.6, 0.8]");

    // Zero vector normalize fails with division by zero; `norm` still sets Normal format.
    let mut calc = Calculator::new();
    assert!(matches!(
        calc.eval_line("[0 0] normalize"),
        Err(CalcError::DivisionByZero)
    ));
    calc.eval_line("2 fix norm").unwrap();
    assert!(calc.status_pills().is_empty());
}

#[test]
fn phase7_list_manipulation_and_generators() {
    // Indexing with 0-based and Python-style negative indices.
    assert_eq!(eval_top(&["[10 20 30 40] len"]), "4");
    assert_eq!(eval_top(&["[10 20 30 40] 0 nth"]), "10");
    assert_eq!(eval_top(&["[10 20 30 40] -1 nth"]), "40");
    assert_eq!(eval_top(&["[10 20 30 40] -4 nth"]), "10");
    assert!(Calculator::new().eval_line("[10 20] 2 nth").is_err());
    assert!(Calculator::new().eval_line("[10 20] -3 nth").is_err());

    // Slice, concat, append, lrev, sort, cumsum, diff.
    assert_eq!(eval_top(&["[10 20 30 40] 1 3 slice"]), "[20, 30]");
    assert_eq!(eval_top(&["[10 20 30 40] 1 -1 slice"]), "[20, 30]");
    assert_eq!(eval_top(&["[1 2] [3 4] concat"]), "[1, 2, 3, 4]");
    assert_eq!(eval_top(&["[1 2] 3 append"]), "[1, 2, 3]");
    assert_eq!(eval_top(&["[1 2 3] lrev"]), "[3, 2, 1]");
    assert_eq!(eval_top(&["[1 2 3] revlist"]), "[3, 2, 1]");
    // Verify `rev` unit is not shadowed!
    assert_eq!(eval_top(&["1rev deg to"]), "360 deg");

    assert_eq!(eval_top(&["[3 1 4 1 5] sort"]), "[1, 1, 3, 4, 5]");
    assert_eq!(eval_top(&["[1m 50cm 2m] sort"]), "[50cm, 1m, 2m]");
    assert_eq!(eval_top(&["[1 2 3 4] cumsum"]), "[1, 3, 6, 10]");
    assert_eq!(eval_top(&["[1 3 6 10] diff"]), "[2, 3, 4]");

    // Generators: range, linspace, repeat.
    assert_eq!(eval_top(&["0 5 1 range"]), "[0, 1, 2, 3, 4]");
    assert_eq!(eval_top(&["5 0 -2 range"]), "[5, 3, 1]");
    assert_eq!(eval_top(&["0m 3m 1m range"]), "[0m, 1m, 2m]");
    assert_eq!(eval_top(&["0 10 5 linspace"]), "[0, 2.5, 5, 7.5, 10]");
    assert_eq!(eval_top(&["0m 10m 3 linspace"]), "[0m, 5m, 10m]");
    assert_eq!(eval_top(&["7 3 repeat"]), "[7, 7, 7]");
}

#[test]
fn phase7_higher_order_blocks() {
    assert_eq!(eval_top(&["[1 2 3 4] {dup *} map"]), "[1, 4, 9, 16]");
    assert_eq!(eval_top(&["[1 2 3 4 5 6] {2 % } filter"]), "[1, 3, 5]");
    assert_eq!(eval_top(&["[1 2 3 4] 0 {+} fold"]), "10");
    assert_eq!(eval_top(&["[] 42 {+} fold"]), "42");
    assert_eq!(eval_top(&["[1 2 3 4] {*} reduce"]), "24");
    assert!(Calculator::new().eval_line("[] {+} reduce").is_err());

    // Higher-order blocks can read user variables cleanly.
    let mut calc = Calculator::new();
    calc.eval_line("10 'k store [1 2 3] {k *} map").unwrap();
    assert_eq!(calc.top().unwrap().to_string(), "[10, 20, 30]");

    // Pure-block enforcement rejects store inside map.
    assert!(calc.eval_line("[1 2] {'bad store 1} map").is_err());
}
