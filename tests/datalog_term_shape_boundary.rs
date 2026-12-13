//! Catalogue extension admission must report excessive quoted-term depth.
use datalog_structural_model::{
    Atom, ConstantSymbol, PredicateSymbol, ProgramValidationError, Rule, Term,
};
use rdf_reasoning::{Preset, TRIPLE_RELATION};
use std::{env, process::Command, thread};

#[test]
fn catalogue_extensions_report_deep_term_shape_errors() {
    const CHILD: &str = "RDF_REASONING_TERM_SHAPE_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        let mode = mode.into_string().unwrap();
        let (depth, preset) = mode.split_once(':').unwrap();
        let depth: usize = depth.parse().unwrap();
        let preset: Preset = preset.parse().unwrap();
        let mut program = preset.program();
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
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
                program.rules.push(Rule::new(
                    Atom {
                        predicate: PredicateSymbol::new("urn:test:extension"),
                        terms: vec![term],
                    },
                    vec![],
                ));
                let result = program.validate();
                // Isolate admission from the separate recursive destruction contract.
                std::mem::forget(program);
                if depth == 4 {
                    assert_eq!(result, Ok(()));
                } else {
                    assert!(
                        matches!(
                            result,
                            Err(ProgramValidationError::TripleTermNestingExceeded {
                                depth: 4096,
                                limit: 4,
                                ..
                            })
                        ),
                        "{result:?}"
                    );
                }
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = 0;
    // bounded: two fixed depths across six finite authored catalogues.
    for depth in [4, 4096] {
        for preset in Preset::ALL {
            let mode = format!("{depth}:{}", preset.name());
            let output = Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "catalogue_extensions_report_deep_term_shape_errors",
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
        "every catalogue must preserve checked admission"
    );
}
