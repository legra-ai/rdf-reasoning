//! Explicit nesting profiles survive catalogue extension and tuple matching.
use datalog_structural_model::{
    Atom, ConstantSymbol, DatalogCapabilities, DatalogProfile, EqualityMode, Literal,
    PredicateSymbol, Rule, Term, ValidationLimits,
};
use rdf_reasoning::{Preset, TRIPLE_RELATION};
use std::{env, process::Command, thread};

#[test]
fn catalogue_extensions_honor_explicit_term_limits_through_matching_and_profiles() {
    const CHILD: &str = "RDF_REASONING_RAISED_TERM_LIMIT_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        let mode = mode.into_string().unwrap();
        let (depth, preset) = mode.split_once(':').unwrap();
        let depth: usize = depth.parse().unwrap();
        let preset: Preset = preset.parse().unwrap();
        let mut program = preset.program();
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let nested = || {
                    let mut term = Term::Constant(ConstantSymbol::new("urn:test:leaf"));
                    for _ in 0..depth {
                        term = Term::TripleTerm(Box::new(Atom {
                            predicate: PredicateSymbol::new(TRIPLE_RELATION),
                            terms: vec![
                                Term::Constant(ConstantSymbol::new("urn:test:subject")),
                                Term::Constant(ConstantSymbol::new("urn:test:predicate")),
                                term,
                            ],
                        }));
                    }
                    term
                };
                program.rules.push(Rule::new(
                    Atom {
                        predicate: PredicateSymbol::new("urn:test:raised-input"),
                        terms: vec![nested()],
                    },
                    vec![],
                ));
                program.rules.push(Rule::new(
                    Atom {
                        predicate: PredicateSymbol::new("urn:test:raised-output"),
                        terms: vec![],
                    },
                    vec![Literal::Positive(Atom {
                        predicate: PredicateSymbol::new("urn:test:raised-input"),
                        terms: vec![nested()],
                    })],
                ));
                let limits = ValidationLimits::standard().with_triple_term_nesting(depth);
                let validation = program.validate_within(EqualityMode::Default, &limits);
                let profile = program.validate_for(
                    &DatalogProfile::new(
                        DatalogCapabilities::all_model_features(),
                        EqualityMode::Default,
                    )
                    .with_limits(limits),
                );
                // Isolate borrowed shared admission from recursive caller-owned Drop.
                std::mem::forget(program);
                assert_eq!(validation, Ok(()));
                assert_eq!(profile, Ok(()));
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = 0;
    // bounded: two depths across six finite authored catalogue extensions.
    for depth in [4, 4096] {
        for preset in Preset::ALL {
            let mode = format!("{depth}:{}", preset.name());
            let output = Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "catalogue_extensions_honor_explicit_term_limits_through_matching_and_profiles",
                    "--nocapture",
                ])
                .env(CHILD, &mode)
                .output()
                .unwrap();
            if !output.status.success() {
                eprintln!("{mode}: {}", String::from_utf8_lossy(&output.stderr));
                failures += 1;
            }
        }
    }
    assert_eq!(
        failures, 0,
        "every catalogue must preserve configured term admission"
    );
}
