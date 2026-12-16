use std::collections::HashMap;
use std::sync::OnceLock;

use crate::number::Number;
use crate::units::{Dimension, TempScale, UnitExpr, UnitTerm};

struct UnitRegistry {
    by_name: HashMap<String, UnitExpr>,
}

static REGISTRY: OnceLock<UnitRegistry> = OnceLock::new();

pub fn lookup(name: &str) -> Option<UnitExpr> {
    registry().by_name.get(name).cloned()
}

pub fn all_unit_names() -> impl Iterator<Item = &'static str> {
    registry().by_name.keys().map(String::as_str)
}

pub fn canonical_si_unit(dim: Dimension) -> Option<(&'static str, Dimension, bool)> {
    match dim {
        Dimension::LENGTH => Some(("m", dim, true)),
        Dimension::TIME => Some(("s", dim, true)),
        Dimension::CURRENT => Some(("A", dim, true)),
        Dimension::DATA => Some(("B", dim, true)),
        Dimension::ANGLE => Some(("rad", dim, false)),
        Dimension::FREQUENCY => Some(("Hz", dim, true)),
        Dimension::FORCE => Some(("N", dim, true)),
        Dimension::PRESSURE => Some(("Pa", dim, true)),
        Dimension::ENERGY => Some(("J", dim, true)),
        Dimension::POWER => Some(("W", dim, true)),
        Dimension::CHARGE => Some(("C", dim, true)),
        Dimension::VOLTAGE => Some(("V", dim, true)),
        Dimension::RESISTANCE => Some(("ohm", dim, true)),
        Dimension::CONDUCTANCE => Some(("S", dim, true)),
        Dimension::CAPACITANCE => Some(("F", dim, true)),
        Dimension::INDUCTANCE => Some(("H", dim, true)),
        Dimension::MAGNETIC_FLUX => Some(("Wb", dim, true)),
        Dimension::MAGNETIC_FLUX_DENSITY => Some(("T", dim, true)),
        Dimension::ILLUMINANCE => Some(("lux", dim, true)),
        _ => None,
    }
}

fn registry() -> &'static UnitRegistry {
    REGISTRY.get_or_init(build_registry)
}

fn dec(s: &str) -> Number {
    Number::from_static_decimal(s)
}

fn single_unit(symbol: &str, dim: Dimension, scale: Number) -> UnitExpr {
    UnitExpr {
        dim,
        scale: scale.clone(),
        temp_scale: None,
        terms: vec![UnitTerm {
            symbol: symbol.to_string(),
            exp: 1,
            base_dim: dim,
            base_scale: scale,
        }],
    }
}

fn register_aliases(map: &mut HashMap<String, UnitExpr>, unit: UnitExpr, aliases: &[&str]) {
    for &alias in aliases {
        map.insert(alias.to_string(), unit.clone());
    }
}

fn register_si_prefixed(
    map: &mut HashMap<String, UnitExpr>,
    base_symbol: &str,
    dim: Dimension,
    base_scale: Number,
    include_centi_deci: bool,
) {
    let prefixes: &[(&str, &str)] = &[
        ("p", "0.000000000001"),
        ("n", "0.000000001"),
        ("u", "0.000001"),
        ("μ", "0.000001"),
        ("m", "0.001"),
        ("k", "1000"),
        ("M", "1000000"),
        ("G", "1000000000"),
        ("T", "1000000000000"),
        ("P", "1000000000000000"),
    ];
    map.insert(
        base_symbol.to_string(),
        single_unit(base_symbol, dim, base_scale.clone()),
    );
    for &(prefix, mult) in prefixes {
        let sym = format!("{prefix}{base_symbol}");
        let scale = base_scale.checked_mul(&dec(mult)).expect("valid SI scale");
        map.insert(sym.clone(), single_unit(&sym, dim, scale));
    }
    if include_centi_deci {
        for &(prefix, mult) in &[("c", "0.01"), ("d", "0.1")] {
            let sym = format!("{prefix}{base_symbol}");
            let scale = base_scale.checked_mul(&dec(mult)).expect("valid SI scale");
            map.insert(sym.clone(), single_unit(&sym, dim, scale));
        }
    }
}

fn register_iec_prefixed(
    map: &mut HashMap<String, UnitExpr>,
    base_symbol: &str,
    dim: Dimension,
    base_scale: Number,
) {
    let prefixes: &[(&str, &str)] = &[
        ("Ki", "1024"),
        ("Mi", "1048576"),
        ("Gi", "1073741824"),
        ("Ti", "1099511627776"),
        ("Pi", "1125899906842624"),
    ];
    for &(prefix, mult) in prefixes {
        let sym = format!("{prefix}{base_symbol}");
        let scale = base_scale.checked_mul(&dec(mult)).expect("valid IEC scale");
        map.insert(sym.clone(), single_unit(&sym, dim, scale));
    }
}

fn build_registry() -> UnitRegistry {
    let mut map = HashMap::new();

    // --- Length (SI base: m) ---
    register_si_prefixed(&mut map, "m", Dimension::LENGTH, Number::one(), true);
    register_aliases(
        &mut map,
        single_unit("m", Dimension::LENGTH, Number::one()),
        &["meter", "meters", "metre", "metres"],
    );
    register_aliases(
        &mut map,
        single_unit("in", Dimension::LENGTH, dec("0.0254")),
        &["in", "inch", "inches"],
    );
    register_aliases(
        &mut map,
        single_unit("ft", Dimension::LENGTH, dec("0.3048")),
        &["ft", "foot", "feet"],
    );
    register_aliases(
        &mut map,
        single_unit("yd", Dimension::LENGTH, dec("0.9144")),
        &["yd", "yard", "yards"],
    );
    register_aliases(
        &mut map,
        single_unit("mi", Dimension::LENGTH, dec("1609.344")),
        &["mi", "mile", "miles"],
    );
    register_aliases(
        &mut map,
        single_unit("nmi", Dimension::LENGTH, dec("1852")),
        &["nmi"],
    );
    register_aliases(
        &mut map,
        single_unit("au", Dimension::LENGTH, dec("149597870700")),
        &["au", "AU"],
    );
    register_aliases(
        &mut map,
        single_unit("ly", Dimension::LENGTH, dec("9460730472580800")),
        &["ly"],
    );
    register_aliases(
        &mut map,
        single_unit("pc", Dimension::LENGTH, dec("30856775814913673")),
        &["pc", "parsec", "parsecs"],
    );
    register_aliases(
        &mut map,
        single_unit("angstrom", Dimension::LENGTH, dec("0.0000000001")),
        &["angstrom", "angstroms", "Å"],
    );

    // --- Mass (SI base: kg, so 1 g = 0.001 kg) ---
    register_si_prefixed(&mut map, "g", Dimension::MASS, dec("0.001"), false);
    register_aliases(
        &mut map,
        single_unit("g", Dimension::MASS, dec("0.001")),
        &["gram", "grams"],
    );
    register_aliases(
        &mut map,
        single_unit("kg", Dimension::MASS, Number::one()),
        &["kilogram", "kilograms"],
    );
    register_aliases(
        &mut map,
        single_unit("t", Dimension::MASS, dec("1000")),
        &["t", "tonne", "tonnes"],
    );
    register_aliases(
        &mut map,
        single_unit("oz", Dimension::MASS, dec("0.028349523125")),
        &["oz", "ounce", "ounces"],
    );
    register_aliases(
        &mut map,
        single_unit("lb", Dimension::MASS, dec("0.45359237")),
        &["lb", "lbs", "pound", "pounds"],
    );
    register_aliases(
        &mut map,
        single_unit("st", Dimension::MASS, dec("6.35029318")),
        &["st", "stone"],
    );
    register_aliases(
        &mut map,
        single_unit("ton", Dimension::MASS, dec("907.18474")),
        &["ton", "tons", "ton_us"],
    );
    register_aliases(
        &mut map,
        single_unit("ton_uk", Dimension::MASS, dec("1016.0469088")),
        &["ton_uk", "longton"],
    );

    // --- Time (SI base: s) ---
    register_si_prefixed(&mut map, "s", Dimension::TIME, Number::one(), false);
    register_aliases(
        &mut map,
        single_unit("s", Dimension::TIME, Number::one()),
        &["sec", "secs", "second", "seconds"],
    );
    register_aliases(
        &mut map,
        single_unit("min", Dimension::TIME, dec("60")),
        &["min", "mins", "minute", "minutes"],
    );
    register_aliases(
        &mut map,
        single_unit("hr", Dimension::TIME, dec("3600")),
        &["hr", "hrs", "h", "hour", "hours"],
    );
    register_aliases(
        &mut map,
        single_unit("day", Dimension::TIME, dec("86400")),
        &["d", "day", "days"],
    );
    register_aliases(
        &mut map,
        single_unit("wk", Dimension::TIME, dec("604800")),
        &["wk", "week", "weeks"],
    );
    register_aliases(
        &mut map,
        single_unit("yr", Dimension::TIME, dec("31557600")),
        &["yr", "year", "years"],
    );

    // --- Area aliases ---
    let sq = |sym: &str, len_scale: Number| UnitExpr {
        dim: Dimension::AREA,
        scale: len_scale.checked_mul(&len_scale).expect("valid area scale"),
        temp_scale: None,
        terms: vec![UnitTerm {
            symbol: sym.to_string(),
            exp: 2,
            base_dim: Dimension::LENGTH,
            base_scale: len_scale,
        }],
    };
    register_aliases(&mut map, sq("m", Number::one()), &["m2", "sqm"]);
    register_aliases(&mut map, sq("cm", dec("0.01")), &["cm2"]);
    register_aliases(&mut map, sq("km", dec("1000")), &["km2"]);
    register_aliases(&mut map, sq("ft", dec("0.3048")), &["ft2", "sqft"]);
    register_aliases(&mut map, sq("in", dec("0.0254")), &["in2", "sqin"]);
    register_aliases(&mut map, sq("mi", dec("1609.344")), &["mi2", "sqmi"]);
    register_aliases(
        &mut map,
        single_unit("acre", Dimension::AREA, dec("4046.8564224")),
        &["acre", "acres"],
    );
    register_aliases(
        &mut map,
        single_unit("ha", Dimension::AREA, dec("10000")),
        &["ha", "hectare", "hectares"],
    );

    // --- Volume (SI base: m^3, 1 L = 0.001 m^3) ---
    register_si_prefixed(&mut map, "L", Dimension::VOLUME, dec("0.001"), true);
    register_aliases(
        &mut map,
        single_unit("L", Dimension::VOLUME, dec("0.001")),
        &["l", "liter", "liters", "litre", "litres"],
    );
    register_aliases(
        &mut map,
        single_unit("mL", Dimension::VOLUME, dec("0.000001")),
        &["ml", "cc"],
    );
    let cu = |sym: &str, len_scale: Number| UnitExpr {
        dim: Dimension::VOLUME,
        scale: len_scale.powi(3).expect("valid volume scale"),
        temp_scale: None,
        terms: vec![UnitTerm {
            symbol: sym.to_string(),
            exp: 3,
            base_dim: Dimension::LENGTH,
            base_scale: len_scale,
        }],
    };
    register_aliases(&mut map, cu("m", Number::one()), &["m3"]);
    register_aliases(&mut map, cu("cm", dec("0.01")), &["cm3"]);
    register_aliases(&mut map, cu("ft", dec("0.3048")), &["ft3"]);
    register_aliases(&mut map, cu("in", dec("0.0254")), &["in3"]);
    register_aliases(
        &mut map,
        single_unit("gal", Dimension::VOLUME, dec("0.003785411784")),
        &["gal", "gallon", "gallons", "gal_us"],
    );
    register_aliases(
        &mut map,
        single_unit("gal_uk", Dimension::VOLUME, dec("0.00454609")),
        &["gal_uk", "impgal"],
    );
    register_aliases(
        &mut map,
        single_unit("qt", Dimension::VOLUME, dec("0.000946352946")),
        &["qt", "quart", "quarts"],
    );
    register_aliases(
        &mut map,
        single_unit("pt", Dimension::VOLUME, dec("0.000473176473")),
        &["pt", "pint", "pints"],
    );
    register_aliases(
        &mut map,
        single_unit("pt_uk", Dimension::VOLUME, dec("0.00056826125")),
        &["pt_uk", "imppt"],
    );
    register_aliases(
        &mut map,
        single_unit("cup", Dimension::VOLUME, dec("0.0002365882365")),
        &["cup", "cups"],
    );
    register_aliases(
        &mut map,
        single_unit("floz", Dimension::VOLUME, dec("0.0000295735295625")),
        &["floz"],
    );
    register_aliases(
        &mut map,
        single_unit("floz_uk", Dimension::VOLUME, dec("0.0000284130625")),
        &["floz_uk", "impfloz"],
    );
    register_aliases(
        &mut map,
        single_unit("tbsp", Dimension::VOLUME, dec("0.00001478676478125")),
        &["tbsp"],
    );
    register_aliases(
        &mut map,
        single_unit("tsp", Dimension::VOLUME, dec("0.00000492892159375")),
        &["tsp"],
    );

    // --- Speed aliases (expanded into length/time terms so cancellation works automatically) ---
    let speed = |l_sym: &str, l_scale: Number, t_sym: &str, t_scale: Number| UnitExpr {
        dim: Dimension::VELOCITY,
        scale: l_scale.checked_div(&t_scale).expect("valid speed scale"),
        temp_scale: None,
        terms: vec![
            UnitTerm {
                symbol: l_sym.to_string(),
                exp: 1,
                base_dim: Dimension::LENGTH,
                base_scale: l_scale,
            },
            UnitTerm {
                symbol: t_sym.to_string(),
                exp: -1,
                base_dim: Dimension::TIME,
                base_scale: t_scale,
            },
        ],
    };
    register_aliases(
        &mut map,
        speed("mi", dec("1609.344"), "hr", dec("3600")),
        &["mph"],
    );
    register_aliases(
        &mut map,
        speed("km", dec("1000"), "hr", dec("3600")),
        &["kph"],
    );
    register_aliases(
        &mut map,
        speed("nmi", dec("1852"), "hr", dec("3600")),
        &["kt", "knot", "knots"],
    );

    // --- Temperature (affine scales) ---
    let temp = |sym: &str, ts: TempScale, scale: Number| UnitExpr {
        dim: Dimension::TEMPERATURE,
        scale: scale.clone(),
        temp_scale: Some(ts),
        terms: vec![UnitTerm {
            symbol: sym.to_string(),
            exp: 1,
            base_dim: Dimension::TEMPERATURE,
            base_scale: scale,
        }],
    };
    register_aliases(
        &mut map,
        temp("K", TempScale::Kelvin, Number::one()),
        &["K", "kelvin"],
    );
    register_aliases(
        &mut map,
        temp("degC", TempScale::Celsius, Number::one()),
        &["degC", "celsius"],
    );
    register_aliases(
        &mut map,
        temp("degF", TempScale::Fahrenheit, Number::from_ratio(5, 9)),
        &["degF", "fahrenheit"],
    );

    // --- Data (SI base: Byte = 1, bit = 0.125) ---
    register_si_prefixed(&mut map, "B", Dimension::DATA, Number::one(), false);
    register_iec_prefixed(&mut map, "B", Dimension::DATA, Number::one());
    register_aliases(
        &mut map,
        single_unit("B", Dimension::DATA, Number::one()),
        &["byte", "bytes"],
    );
    register_si_prefixed(&mut map, "b", Dimension::DATA, dec("0.125"), false);
    register_iec_prefixed(&mut map, "b", Dimension::DATA, dec("0.125"));
    register_aliases(
        &mut map,
        single_unit("b", Dimension::DATA, dec("0.125")),
        &["bit", "bits"],
    );
    let data_rate = |d_sym: &str, d_scale: Number| UnitExpr {
        dim: Dimension::DATA.checked_sub(Dimension::TIME).unwrap(),
        scale: d_scale.clone(),
        temp_scale: None,
        terms: vec![
            UnitTerm {
                symbol: d_sym.to_string(),
                exp: 1,
                base_dim: Dimension::DATA,
                base_scale: d_scale,
            },
            UnitTerm {
                symbol: "s".to_string(),
                exp: -1,
                base_dim: Dimension::TIME,
                base_scale: Number::one(),
            },
        ],
    };
    register_aliases(&mut map, data_rate("b", dec("0.125")), &["bps"]);
    register_aliases(&mut map, data_rate("kb", dec("125")), &["kbps"]);
    register_aliases(&mut map, data_rate("Mb", dec("125000")), &["Mbps"]);
    register_aliases(&mut map, data_rate("Gb", dec("125000000")), &["Gbps"]);

    // --- Angle (SI base: rad) ---
    let pi = Number::pi();
    register_aliases(
        &mut map,
        single_unit("rad", Dimension::ANGLE, Number::one()),
        &["rad", "radian", "radians"],
    );
    register_aliases(
        &mut map,
        single_unit(
            "deg",
            Dimension::ANGLE,
            pi.checked_div(&Number::from_i64(180))
                .expect("valid deg scale"),
        ),
        &["deg", "degree", "degrees"],
    );
    register_aliases(
        &mut map,
        single_unit(
            "turn",
            Dimension::ANGLE,
            pi.checked_mul(&Number::two()).expect("valid turn scale"),
        ),
        &["turn", "turns", "rev"],
    );
    register_aliases(
        &mut map,
        single_unit(
            "grad",
            Dimension::ANGLE,
            pi.checked_div(&Number::from_i64(200))
                .expect("valid grad scale"),
        ),
        &["grad", "gradian", "gradians"],
    );

    // --- SI Base (Current, Amount, Luminosity) & Derived Physics ---
    register_si_prefixed(&mut map, "A", Dimension::CURRENT, Number::one(), false);
    register_si_prefixed(&mut map, "mol", Dimension::AMOUNT, Number::one(), false);
    register_si_prefixed(&mut map, "cd", Dimension::LUMINOSITY, Number::one(), false);
    register_si_prefixed(&mut map, "lm", Dimension::LUMINOSITY, Number::one(), false);
    register_si_prefixed(
        &mut map,
        "lux",
        Dimension::ILLUMINANCE,
        Number::one(),
        false,
    );

    register_si_prefixed(&mut map, "Hz", Dimension::FREQUENCY, Number::one(), false);
    register_aliases(
        &mut map,
        single_unit("rpm", Dimension::FREQUENCY, Number::from_ratio(1, 60)),
        &["rpm"],
    );
    register_si_prefixed(&mut map, "N", Dimension::FORCE, Number::one(), false);
    register_aliases(
        &mut map,
        single_unit("lbf", Dimension::FORCE, dec("4.4482216152605")),
        &["lbf"],
    );

    register_si_prefixed(&mut map, "Pa", Dimension::PRESSURE, Number::one(), false);
    register_aliases(
        &mut map,
        single_unit("bar", Dimension::PRESSURE, dec("100000")),
        &["bar"],
    );
    register_aliases(
        &mut map,
        single_unit("mbar", Dimension::PRESSURE, dec("100")),
        &["mbar"],
    );
    register_aliases(
        &mut map,
        single_unit("atm", Dimension::PRESSURE, dec("101325")),
        &["atm"],
    );
    register_aliases(
        &mut map,
        single_unit("psi", Dimension::PRESSURE, dec("6894.757293168361")),
        &["psi"],
    );
    register_aliases(
        &mut map,
        single_unit("mmHg", Dimension::PRESSURE, dec("133.322387415")),
        &["mmHg"],
    );
    register_aliases(
        &mut map,
        single_unit(
            "Torr",
            Dimension::PRESSURE,
            Number::from_ratio(101_325, 760),
        ),
        &["Torr", "torr"],
    );

    register_si_prefixed(&mut map, "J", Dimension::ENERGY, Number::one(), false);
    register_aliases(
        &mut map,
        single_unit("Nm", Dimension::ENERGY, Number::one()),
        &["Nm"],
    );
    register_aliases(
        &mut map,
        single_unit("cal", Dimension::ENERGY, dec("4.184")),
        &["cal"],
    );
    register_aliases(
        &mut map,
        single_unit("kcal", Dimension::ENERGY, dec("4184")),
        &["kcal"],
    );
    register_aliases(
        &mut map,
        single_unit("Wh", Dimension::ENERGY, dec("3600")),
        &["Wh"],
    );
    register_aliases(
        &mut map,
        single_unit("kWh", Dimension::ENERGY, dec("3600000")),
        &["kWh"],
    );
    register_aliases(
        &mut map,
        single_unit("MWh", Dimension::ENERGY, dec("3600000000")),
        &["MWh"],
    );
    register_aliases(
        &mut map,
        single_unit("GWh", Dimension::ENERGY, dec("3600000000000")),
        &["GWh"],
    );
    register_aliases(
        &mut map,
        single_unit("BTU", Dimension::ENERGY, dec("1055.05585262")),
        &["BTU", "btu"],
    );
    register_si_prefixed(
        &mut map,
        "eV",
        Dimension::ENERGY,
        dec("0.0000000000000000001602176634"),
        false,
    );

    register_si_prefixed(&mut map, "W", Dimension::POWER, Number::one(), false);
    register_aliases(
        &mut map,
        single_unit("hp", Dimension::POWER, dec("745.6998715822702")),
        &["hp"],
    );

    register_si_prefixed(&mut map, "C", Dimension::CHARGE, Number::one(), false);
    register_si_prefixed(&mut map, "V", Dimension::VOLTAGE, Number::one(), false);
    register_si_prefixed(&mut map, "ohm", Dimension::RESISTANCE, Number::one(), false);
    register_aliases(
        &mut map,
        single_unit("ohm", Dimension::RESISTANCE, Number::one()),
        &["Ω"],
    );
    register_si_prefixed(&mut map, "S", Dimension::CONDUCTANCE, Number::one(), false);
    register_si_prefixed(&mut map, "F", Dimension::CAPACITANCE, Number::one(), false);
    register_si_prefixed(&mut map, "H", Dimension::INDUCTANCE, Number::one(), false);
    register_si_prefixed(
        &mut map,
        "Wb",
        Dimension::MAGNETIC_FLUX,
        Number::one(),
        false,
    );
    register_si_prefixed(
        &mut map,
        "T",
        Dimension::MAGNETIC_FLUX_DENSITY,
        Number::one(),
        false,
    );

    UnitRegistry { by_name: map }
}
