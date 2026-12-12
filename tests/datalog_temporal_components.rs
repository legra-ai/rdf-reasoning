//! Temporal component admission and transport; no value evaluation is asserted.
use datalog_structural_model::*;
use rdf_reasoning::Preset;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const SPECS: &[(&str, &str, bool)] = &[
    ("Duration", "years,months,days,hours,minutes,seconds", false),
    ("YearMonthDuration", "years,months", false),
    ("DayTimeDuration", "days,hours,minutes,seconds", false),
    ("DateTime", "year,month,day,hour,minute,second", true),
    (
        "DateTimeStamp",
        "year,month,day,hour,minute,second,offset",
        false,
    ),
    ("Time", "hour,minute,second", true),
    ("Date", "year,month,day", true),
    ("GDay", "day", true),
    ("GMonth", "month", true),
    ("GMonthDay", "month,day", true),
    ("GYearMonth", "year,month", true),
    ("GYear", "year", true),
];
const NAMES: &[&str] = &[
    "Duration:years",
    "Duration:months",
    "Duration:days",
    "Duration:hours",
    "Duration:minutes",
    "Duration:seconds",
    "YearMonthDuration:years",
    "YearMonthDuration:months",
    "DayTimeDuration:days",
    "DayTimeDuration:hours",
    "DayTimeDuration:minutes",
    "DayTimeDuration:seconds",
    "DateTime:year",
    "DateTime:month",
    "DateTime:day",
    "DateTime:hour",
    "DateTime:minute",
    "DateTime:second",
    "DateTime:offset",
    "DateTimeStamp:year",
    "DateTimeStamp:month",
    "DateTimeStamp:day",
    "DateTimeStamp:hour",
    "DateTimeStamp:minute",
    "DateTimeStamp:second",
    "DateTimeStamp:offset",
    "Time:hour",
    "Time:minute",
    "Time:second",
    "Time:offset",
    "Date:year",
    "Date:month",
    "Date:day",
    "Date:offset",
    "GDay:day",
    "GDay:offset",
    "GMonth:month",
    "GMonth:offset",
    "GMonthDay:month",
    "GMonthDay:day",
    "GMonthDay:offset",
    "GYearMonth:year",
    "GYearMonth:month",
    "GYearMonth:offset",
    "GYear:year",
    "GYear:offset",
];
fn component(name: &str, field: &str, operand: &str, present: bool) -> String {
    let (_, csv, optional) = SPECS.iter().find(|r| r.0 == name).unwrap();
    // bounded: at most seven authored component and offset roles.
    let mut fields: Vec<_> = csv.split(',').collect();
    if *optional && present {
        fields.push("offset");
    }
    // bounded: at most seven authored scalar operands.
    let parts: Vec<_> = fields
        .iter()
        .map(|key| format!("\"{key}\":{}", if *key == field { operand } else { FIXED }))
        .collect();
    format!(
        r#"{{"ConstructTemporal":{{"{name}":{{{}}}}}}}"#,
        parts.join(",")
    )
}
fn expression(name: &str, operand: &str) -> String {
    if name.starts_with("Cast") {
        return format!(r#"{{"{name}":{operand}}}"#);
    }
    let (target, field) = name.split_once(':').unwrap();
    component(target, field, operand, true)
}
fn extend(preset: &Preset, wire: &str) -> Program {
    let expr: BindExpr =
        serde_json::from_str(wire).expect("missing temporal construction operation");
    let mut p = preset.program();
    p.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:adoption:temporal-components-result"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("urn:adoption:temporal-components-input"),
                terms: vec![
                    Term::Variable(VariableSymbol::new("x")),
                    Term::Variable(VariableSymbol::new("y")),
                ],
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    ));
    p
}
fn verify(p: &Program) {
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let bin: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(bin, *p);
    assert_eq!(bin.digest(), p.digest());
}

#[test]
fn catalogue_extensions_retain_component_roles_and_opaque_operands() {
    let text = serde_json::to_string(" not a valid typed value é ").unwrap();
    let payload = format!(r#"{{"Term":{{"Constant":{text}}}}}"#);
    for preset in Preset::ALL {
        // bounded: 46 authored component and offset roles, not input facts.
        let mut identities = std::collections::BTreeSet::new();
        for name in NAMES {
            let wire = expression(name, &payload);
            let expected: BindExpr = serde_json::from_str(&wire).unwrap();
            let p = extend(preset, &wire);
            assert!(identities.insert(p.digest().to_string()));
            verify(&p);
            let Literal::Bind { expr, .. } = &p.rules.last().unwrap().body[1] else {
                panic!("bind")
            };
            assert_eq!(expr, &expected);
            let failing = expression(name, r#"{"Coalesce":[]}"#);
            verify(&extend(
                preset,
                &format!(r#"{{"Coalesce":[{failing},{X}]}}"#),
            ));
        }
        for (target, _, optional) in SPECS {
            if *optional {
                verify(&extend(preset, &component(target, "", X, false)));
            }
        }
        assert_eq!(identities.len(), 46);
    }
}
#[test]
fn other_capabilities_do_not_admit_construction_in_catalogues() {
    for name in NAMES {
        let kind: BindingKind =
            serde_json::from_str(&format!("\"Construct{}\"", name.split_once(':').unwrap().0))
                .unwrap();
        let missing = DatalogFeature::Binding(kind);
        for preset in Preset::ALL {
            let p = extend(preset, &expression(name, X));
            let supported = DatalogCapabilities::all_model_features();
            let supported = supported
                .iter()
                .filter(|feature| **feature != missing)
                .fold(DatalogCapabilities::positive(), |set, feature| {
                    set.with(*feature)
                });
            match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(missing)
                ),
                other => panic!("incorrect construction admission {other:?}"),
            }
        }
    }
}
#[test]
fn unsourced_components_remain_invalid_in_catalogues() {
    let ghost = r#"{"Term":{"Variable":"ghost"}}"#;
    for name in NAMES {
        for preset in Preset::ALL {
            let p = extend(preset, &expression(name, ghost));
            assert!(matches!(
                p.validate(),
                Err(ProgramValidationError::UnsafeBind { .. })
            ));
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}
#[test]
fn original_primitive_casts_are_positive_controls() {
    for name in ["CastInteger", "CastString"] {
        for preset in Preset::ALL {
            verify(&extend(preset, &expression(name, X)));
        }
    }
}
