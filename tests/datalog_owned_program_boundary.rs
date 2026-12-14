//! Checked catalogue extension consumes rejected ownership without aborting.
use datalog_structural_model::{
    AggregateBody, AggregateGrouping, Atom, BindExpr, EmptyGroupPolicy, Literal, LiteralIndex,
    LiteralPath, PredicateSymbol, Program, ProgramValidationError, Rule, RuleIndex, Term,
    ValidationLimits, VariableSymbol,
};
use rdf_reasoning::Preset;
use std::{env, process::Command, thread};

#[test]
fn checked_catalogue_extensions_release_invalid_owned_programs() {
    const CHILD: &str = "RDF_REASONING_OWNED_PROGRAM_CHILD";
    const DEPTH: usize = 4096;
    if let Some(mode) = env::var_os(CHILD) {
        let mode = mode.into_string().unwrap();
        let (shape, preset) = mode.split_once(':').unwrap();
        let shape = shape.to_owned();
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
                let literal = if shape == "aggregate" {
                    let mut literal = Literal::Positive(atom("urn:test:owned-input"));
                    for _ in 0..DEPTH {
                        literal = Literal::Aggregate(AggregateBody {
                            bindings: vec![],
                            grouping: AggregateGrouping::Global {
                                empty: EmptyGroupPolicy::Emit,
                            },
                            inner_body: vec![literal],
                        });
                    }
                    literal
                } else {
                    assert_eq!(shape, "scalar");
                    let mut expr = BindExpr::Term(Term::Variable(VariableSymbol::new("missing")));
                    for _ in 0..DEPTH {
                        expr = BindExpr::Pos(Box::new(expr));
                    }
                    Literal::Bind {
                        var: VariableSymbol::new("result"),
                        expr,
                    }
                };
                program
                    .rules
                    .push(Rule::new(atom("urn:test:owned-output"), vec![literal]));
                let expected = if shape == "aggregate" {
                    ProgramValidationError::BodyLengthExceeded {
                        rule,
                        length: DEPTH + 1,
                        limit: ValidationLimits::STANDARD_BODY_LITERALS,
                    }
                } else {
                    ProgramValidationError::UnsafeBind {
                        rule,
                        literal: LiteralPath::top(LiteralIndex::new(0)),
                        variables: vec![VariableSymbol::new("missing")],
                    }
                };
                let result = Program::try_new(program.rules);
                // No forgotten input: checked construction must release its ownership.
                assert_eq!(result.map(|_| ()), Err(expected));
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = 0;
    // bounded: two invalid owned extensions across six fixed rule catalogues.
    for shape in ["aggregate", "scalar"] {
        for preset in Preset::ALL {
            let mode = format!("{shape}:{}", preset.name());
            let output = Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "checked_catalogue_extensions_release_invalid_owned_programs",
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
