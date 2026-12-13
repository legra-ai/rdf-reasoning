//! Catalogue extensions retain checked rejection of invalid aggregate depth.
use datalog_structural_model::{
    AggregateBody, AggregateGrouping, Atom, EmptyGroupPolicy, EqualityMode, Literal, LiteralIndex,
    LiteralPath, PredicateSymbol, ProgramValidationError, Rule, RuleIndex, ValidationLimits,
};
use rdf_reasoning::Preset;
use std::{env, process::Command, thread};

#[test]
fn catalogue_extensions_reject_deep_aggregate_bodies_without_aborting() {
    const CHILD: &str = "RDF_REASONING_AGGREGATE_REJECTION_CHILD";
    const DEPTH: usize = 4096;
    if let Some(mode) = env::var_os(CHILD) {
        let mode = mode.into_string().unwrap();
        let (operation, preset) = mode.split_once(':').unwrap();
        let operation = operation.to_owned();
        let preset: Preset = preset.parse().unwrap();
        let mut program = preset.program();
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                program.validate().unwrap();
                let rule = RuleIndex::new(program.rules.len());
                let atom = |name| Atom {
                    predicate: PredicateSymbol::new(name),
                    terms: vec![],
                };
                let mut literal = Literal::Positive(atom("urn:test:aggregate-input"));
                for _ in 0..DEPTH {
                    literal = Literal::Aggregate(AggregateBody {
                        bindings: vec![],
                        grouping: AggregateGrouping::Global {
                            empty: EmptyGroupPolicy::Emit,
                        },
                        inner_body: vec![literal],
                    });
                }
                program
                    .rules
                    .push(Rule::new(atom("urn:test:aggregate-output"), vec![literal]));
                let limits = if operation == "limit" {
                    ValidationLimits::standard()
                } else {
                    assert_eq!(operation, "nesting");
                    ValidationLimits::standard().with_body_literals(DEPTH + 1)
                };
                let result = program.validate_within(EqualityMode::Default, &limits);
                // Isolate borrowed shared validation from caller-owned recursive Drop.
                std::mem::forget(program);
                let expected = if operation == "limit" {
                    ProgramValidationError::BodyLengthExceeded {
                        rule,
                        length: DEPTH + 1,
                        limit: ValidationLimits::STANDARD_BODY_LITERALS,
                    }
                } else {
                    ProgramValidationError::NestedAggregateInInnerBody {
                        rule,
                        literal: LiteralPath::top(LiteralIndex::new(0)).inner(LiteralIndex::new(0)),
                    }
                };
                assert_eq!(result, Err(expected));
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = 0;
    // bounded: two invalid extension forms across six fixed rule catalogues.
    for operation in ["limit", "nesting"] {
        for preset in Preset::ALL {
            let mode = format!("{operation}:{}", preset.name());
            let output = Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "catalogue_extensions_reject_deep_aggregate_bodies_without_aborting",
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
        "every catalogue must preserve checked rejection"
    );
}
