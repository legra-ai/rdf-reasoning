//! Catalogue extensions retain stack-safe shared-model admission and discovery.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, BuiltinFilter, DatalogCapabilities, DatalogFeature,
    DatalogProfile, EqualityMode, FilterKind, Literal, PredicateSymbol, Rule, Term, VariableSymbol,
};
use rdf_reasoning::{Preset, TRIPLE_RELATION};
use std::{env, process::Command, thread};

#[test]
fn catalogue_extensions_validate_and_discover_deep_scalar_requirements() {
    const CHILD: &str = "RDF_REASONING_DEEP_CATALOGUE_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        let mode = mode.into_string().expect("UTF-8 fixture mode");
        let mut parts = mode.split(':');
        let depth: usize = parts.next().expect("depth").parse().expect("integer depth");
        let operation = parts.next().expect("operation").to_owned();
        let preset: Preset = parts.next().expect("preset").parse().expect("known preset");
        assert!(parts.next().is_none());
        let mut program = preset.program();
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let variable = |name: &str| Term::Variable(VariableSymbol::new(name));
                let mut expr = BindExpr::Term(variable("input"));
                for _ in 0..depth {
                    expr = BindExpr::Boolean(Box::new(BuiltinFilter::Bound(expr)));
                }
                program.rules.push(Rule::new(
                    Atom {
                        predicate: PredicateSymbol::new("urn:test:catalogue-depth-result"),
                        terms: vec![variable("output")],
                    },
                    vec![
                        Literal::Positive(Atom {
                            predicate: PredicateSymbol::new(TRIPLE_RELATION),
                            terms: vec![
                                variable("input"),
                                variable("predicate"),
                                variable("object"),
                            ],
                        }),
                        Literal::Bind {
                            var: VariableSymbol::new("output"),
                            expr,
                        },
                    ],
                ));
                let correct = match operation.as_str() {
                    "validate" => program.validate().is_ok(),
                    "profile" => program
                        .validate_for(&DatalogProfile::new(
                            DatalogCapabilities::all_model_features(),
                            EqualityMode::Default,
                        ))
                        .is_ok(),
                    "requirements" => {
                        let requirements = program.required_capabilities();
                        requirements.contains(&DatalogFeature::Binding(BindingKind::Boolean))
                            && requirements.contains(&DatalogFeature::Filter(FilterKind::Bound))
                    }
                    _ => panic!("unknown fixture operation"),
                };
                // Isolate shared-model inspection from recursive derived Drop.
                std::mem::forget(program);
                assert!(correct, "{preset:?} must preserve the extension contract");
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    // bounded: two fixed depths and three inspection operations across six finite catalogues.
    for depth in [4, 4096] {
        for operation in ["validate", "requirements", "profile"] {
            for preset in Preset::ALL {
                let mode = format!("{depth}:{operation}:{}", preset.name());
                let output = Command::new(env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "catalogue_extensions_validate_and_discover_deep_scalar_requirements",
                        "--nocapture",
                    ])
                    .env(CHILD, &mode)
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{mode} child failed: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
        }
    }
}
