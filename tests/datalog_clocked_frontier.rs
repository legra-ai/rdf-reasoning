//! Existential witnesses inherit value invention from their entire frontier.

use datalog_structural_model::{
    Atom, ConstantSymbol, ExistentialVariables, HeadConjunction, PredicateSymbol, Term,
};
use datalog_structural_model::{
    BindExpr, DatalogCapabilities, DatalogProfile, EqualityMode, InventionKind, Literal,
    ProfileCheckError, Program, Rule, RuleHead, VariableSymbol,
};
use rdf_reasoning::Preset;

fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn constant(name: &str) -> Term {
    Term::Constant(ConstantSymbol::new(name))
}
fn atom(name: &str, terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(format!("urn:consumer:{name}")),
        terms,
    }
}
fn skolem(name: &str, args: Vec<Term>) -> Term {
    Term::Skolem {
        name: ConstantSymbol::new(name),
        args,
    }
}
fn conjunction(atoms: Vec<Atom>) -> HeadConjunction {
    HeadConjunction::try_new(atoms).unwrap()
}
fn existential(variables: &[&str], atoms: Vec<Atom>) -> RuleHead {
    RuleHead::Existential {
        variables: ExistentialVariables::try_new(
            variables.iter().copied().map(VariableSymbol::new),
        )
        .unwrap(),
        conjunction: conjunction(atoms),
    }
}
fn catalogues(extension: &Program) -> impl Iterator<Item = Program> + '_ {
    // bounded: one authored extension of each finite catalogue, never graph data.
    Preset::ALL.iter().map(move |preset| {
        let mut value = preset.program();
        value.rules.extend(extension.rules.clone());
        value.validate().unwrap();
        value
    })
}

fn bind(name: &str, expression: BindExpr) -> Literal {
    Literal::Bind {
        var: VariableSymbol::new(name),
        expr: expression,
    }
}

fn program(recursive: bool, explicit: bool, clock: bool, alias: bool) -> Program {
    let frontier = if alias { "alias" } else { "instant" };
    let witness = if explicit {
        skolem("witness", vec![var(frontier)])
    } else {
        var("w")
    };
    let atoms = vec![
        atom(if recursive { "p" } else { "output" }, vec![witness]),
        atom("observed", vec![var(frontier)]),
    ];
    let head = if explicit {
        RuleHead::Conjunction(conjunction(atoms))
    } else {
        existential(&["w"], atoms)
    };
    let mut body = vec![
        Literal::Positive(atom("p", vec![var("previous")])),
        bind(
            "instant",
            if clock {
                BindExpr::Now
            } else {
                BindExpr::Term(constant("fixed"))
            },
        ),
    ];
    if alias {
        body.push(bind(
            "alias",
            BindExpr::Str(Box::new(BindExpr::Term(var("instant")))),
        ));
    }
    Program::try_new(vec![Rule::new(head, body)]).unwrap()
}

fn assert_uncertified(extension: Program, kind: InventionKind) {
    for program in catalogues(&extension) {
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            let violation = program
                .check_weak_acyclicity_with_equality_mode(mode)
                .expect_err("frontier clocks can keep generating new witnesses");
            assert_eq!(violation.edge().kind, kind);
            let profile = DatalogProfile::new(DatalogCapabilities::all_model_features(), mode);
            assert!(matches!(
                program.validate_for(&profile),
                Err(ProfileCheckError::TerminationUncertified(_))
            ));
        }
    }
}

fn assert_finite(extension: Program, edges: usize, depth: usize) {
    for program in catalogues(&extension) {
        let certificate = program.check_weak_acyclicity().unwrap();
        assert_eq!(certificate.law_version().get(), 6);
        assert_eq!(certificate.special_edges(), edges);
        assert_eq!(certificate.skolem_depth(), depth);
        let bytes = postcard::to_allocvec(&certificate).unwrap();
        assert_eq!(
            postcard::from_bytes::<datalog_structural_model::WeakAcyclicity>(&bytes).unwrap(),
            certificate
        );
        let json = serde_json::to_string(&certificate).unwrap();
        assert_eq!(
            serde_json::from_str::<datalog_structural_model::WeakAcyclicity>(&json).unwrap(),
            certificate
        );
    }
}

#[test]
fn a_clock_frontier_in_another_head_atom_controls_recursive_witnesses() {
    assert_uncertified(
        program(true, false, true, false),
        InventionKind::Existential,
    );
}

#[test]
fn clock_frontier_aliases_still_control_recursive_witnesses() {
    assert_uncertified(program(true, false, true, true), InventionKind::Existential);
}

#[test]
fn the_explicit_skolem_counterpart_is_already_uncertified() {
    assert_uncertified(program(true, true, true, false), InventionKind::Skolem);
}

#[test]
fn an_acyclic_clock_frontier_controls_the_witness_as_well_as_its_own_slot() {
    assert_finite(program(false, false, true, false), 2, 1);
}

#[test]
fn fixed_frontiers_keep_a_finite_witness_set() {
    assert_finite(program(true, false, false, false), 0, 0);
}

#[test]
fn several_clock_frontier_variables_add_one_control_edge_per_witness_slot() {
    let head = existential(
        &["w"],
        vec![
            atom("output", vec![var("w")]),
            atom("observed", vec![var("t"), var("u")]),
        ],
    );
    let program = Program::try_new(vec![Rule::new(
        head,
        vec![
            Literal::Positive(atom("seed", vec![var("x")])),
            bind("t", BindExpr::Now),
            bind("u", BindExpr::Now),
        ],
    )])
    .unwrap();
    assert_finite(program, 3, 1);
}

#[derive(serde::Serialize)]
struct LawFourCertificate<'a> {
    law_version: u32,
    equality_mode: EqualityMode,
    positions: usize,
    special_edges: usize,
    skolem_depth: usize,
    deepest: Option<&'a datalog_structural_model::ArgumentPosition>,
}
fn assert_law_four_rejected(binary: bool) {
    for preset in Preset::ALL {
        let certificate = preset.program().check_weak_acyclicity().unwrap();
        let nested = vec![vec![LawFourCertificate {
            law_version: 4,
            equality_mode: certificate.equality_mode(),
            positions: certificate.positions(),
            special_edges: certificate.special_edges(),
            skolem_depth: certificate.skolem_depth(),
            deepest: certificate.deepest(),
        }]];
        if binary {
            let bytes = postcard::to_allocvec(&nested).unwrap();
            assert!(
                postcard::from_bytes::<Vec<Vec<datalog_structural_model::WeakAcyclicity>>>(&bytes)
                    .is_err()
            );
        } else {
            let json = serde_json::to_string(&nested).unwrap();
            assert!(
                serde_json::from_str::<Vec<Vec<datalog_structural_model::WeakAcyclicity>>>(&json)
                    .is_err()
            );
        }
    }
}

#[test]
fn cached_law_four_json_certificates_are_rejected() {
    assert_law_four_rejected(false);
}
#[test]
fn cached_law_four_postcard_certificates_are_rejected() {
    assert_law_four_rejected(true);
}
