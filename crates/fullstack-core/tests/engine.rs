use fullstack_core::{CalcError, Calculator, Value};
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
    fn undo_restores_exact_stack(a in -1000i64..1000, b in -1000i64..1000) {
        let mut calc = Calculator::new();
        calc.eval_line(&format!("{a}")).unwrap();
        let before = calc.stack().to_vec();
        calc.eval_line(&format!("{b} +")).unwrap();
        calc.undo().unwrap();
        prop_assert_eq!(calc.stack(), before.as_slice());
    }
}
