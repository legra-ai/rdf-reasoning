//! The OWL 2 RL/RDF clauses that read a list, for lists of a given length.
use crate::rule::Pattern;
use datalog_structural_model::{Atom, Literal, PredicateSymbol, Rule, ValidationLimits};
use std::{error::Error, fmt, num::NonZeroUsize};

/// The twelve clauses of OWL 2 RL/RDF Second Edition (2012) with a `LIST` premise.
///
/// The recommendation writes `LIST[?l, ?m1, ..., ?mn]` for the triples of a list with
/// `n` members. A clause is therefore one or more Datalog rules for each `n`, which
/// [`Self::rules`] constructs with these triples written out. An executor that knows
/// the lists of a graph uses the rules for their lengths. Existing presets select none
/// of them. [`crate::ListRuleId`] has some of these clauses for all lengths, over a
/// membership relation that an adapter supplies.
///
/// Four clauses conclude `false`. As for [`crate::OwlContradictionRuleId`], their heads
/// are diagnostic relations and never user RDF.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum OwlListRuleId {
    /// A chain of properties implies one property.
    PrpSpo2,
    /// Members of a class with the same values of its key are equal.
    PrpKey,
    /// A member of each class of an intersection is in the intersection.
    ClsInt1,
    /// A member of an intersection is in each of its classes.
    ClsInt2,
    /// A member of a class of a union is in the union.
    ClsUni,
    /// The individuals of an enumeration are its members.
    ClsOo,
    /// An intersection is a subclass of each of its classes.
    ScmInt,
    /// Each class of a union is a subclass of the union.
    ScmUni,
    /// Two of several disjoint properties share an assertion: witness
    /// `(x, pi, pj, u, v)`, where `x` is the axiom.
    PrpAdp,
    /// Two of several disjoint classes share an instance: witness `(x, ci, cj, z)`.
    CaxAdc,
    /// Two of several different individuals, listed as `owl:members`, are equal: witness
    /// `(x, zi, zj)`.
    EqDiff2,
    /// As [`Self::EqDiff2`] for `owl:distinctMembers`.
    EqDiff3,
}

/// A list has too many members for a rule of the shared Datalog model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OwlListLengthError {
    /// The clause.
    pub clause: OwlListRuleId,
    /// The number of members.
    pub length: usize,
}
impl fmt::Display for OwlListLengthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} has rules for lists of at most {} members, not {}",
            self.clause.name(),
            self.clause.longest(),
            self.length
        )
    }
}
impl Error for OwlListLengthError {}

impl OwlListRuleId {
    /// All twelve clauses.
    pub const ALL: &'static [Self] = &[
        Self::PrpSpo2,
        Self::PrpKey,
        Self::ClsInt1,
        Self::ClsInt2,
        Self::ClsUni,
        Self::ClsOo,
        Self::ScmInt,
        Self::ScmUni,
        Self::PrpAdp,
        Self::CaxAdc,
        Self::EqDiff2,
        Self::EqDiff3,
    ];

    /// Exact standard clause identity, also used by Serde.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::PrpSpo2 => "prp-spo2",
            Self::PrpKey => "prp-key",
            Self::ClsInt1 => "cls-int1",
            Self::ClsInt2 => "cls-int2",
            Self::ClsUni => "cls-uni",
            Self::ClsOo => "cls-oo",
            Self::ScmInt => "scm-int",
            Self::ScmUni => "scm-uni",
            Self::PrpAdp => "prp-adp",
            Self::CaxAdc => "cax-adc",
            Self::EqDiff2 => "eq-diff2",
            Self::EqDiff3 => "eq-diff3",
        }
    }
    /// The non-RDF diagnostic relation of a clause that concludes `false`.
    #[must_use]
    pub const fn witness_relation(self) -> Option<&'static str> {
        match self {
            Self::PrpAdp => Some("urn:rdf-reasoning:owl-violation:prp-adp"),
            Self::CaxAdc => Some("urn:rdf-reasoning:owl-violation:cax-adc"),
            Self::EqDiff2 => Some("urn:rdf-reasoning:owl-violation:eq-diff2"),
            Self::EqDiff3 => Some("urn:rdf-reasoning:owl-violation:eq-diff3"),
            _ => None,
        }
    }
    /// The IRI of the property from an axiom or a class to its list.
    #[must_use]
    pub const fn list_property(self) -> &'static str {
        match self {
            Self::PrpSpo2 => "http://www.w3.org/2002/07/owl#propertyChainAxiom",
            Self::PrpKey => "http://www.w3.org/2002/07/owl#hasKey",
            Self::ClsInt1 | Self::ClsInt2 | Self::ScmInt => {
                "http://www.w3.org/2002/07/owl#intersectionOf"
            }
            Self::ClsUni | Self::ScmUni => "http://www.w3.org/2002/07/owl#unionOf",
            Self::ClsOo => "http://www.w3.org/2002/07/owl#oneOf",
            Self::PrpAdp | Self::CaxAdc | Self::EqDiff2 => "http://www.w3.org/2002/07/owl#members",
            Self::EqDiff3 => "http://www.w3.org/2002/07/owl#distinctMembers",
        }
    }

    /// The most members of a list for which this clause has a rule. The shared Datalog
    /// model limits the premises of one rule.
    #[must_use]
    pub const fn longest(self) -> usize {
        // Premises whatever the length, and those for each member.
        let (fixed, each) = match self {
            Self::PrpSpo2 | Self::ClsInt1 => (1, 3),
            Self::PrpKey => (3, 4),
            Self::ClsInt2 | Self::ClsUni => (2, 2),
            Self::ClsOo | Self::ScmInt | Self::ScmUni => (1, 2),
            Self::PrpAdp | Self::CaxAdc => (4, 2),
            Self::EqDiff2 | Self::EqDiff3 => (3, 2),
        };
        (ValidationLimits::STANDARD_BODY_LITERALS - fixed) / each
    }
    /// Construct the checked rules of this clause for lists of `length` members.
    ///
    /// Three clauses have one rule, five one for each member and four one for each pair
    /// of members. The rules come one at a time, so a caller holds as many as it needs.
    ///
    /// The variables are the same in all of them: `?a` is the axiom or class with the
    /// list, `?l1` to `?ln` are the cells of the list and `?m1` to `?mn` its members.
    /// The premises start with those that name the list, one for `owl:AllDifferent` and
    /// the like and one for the list itself, then come the `2n` triples of the list.
    ///
    /// # Errors
    /// A list with more members than [`Self::longest`].
    pub fn rules(
        self,
        length: NonZeroUsize,
    ) -> Result<impl Iterator<Item = Rule>, OwlListLengthError> {
        let count = length.get();
        if count > self.longest() {
            return Err(OwlListLengthError {
                clause: self,
                length: count,
            });
        }
        let members = 1..=count;
        let (one, each, pairs) = match self {
            Self::PrpSpo2 | Self::PrpKey | Self::ClsInt1 => (1, 0, 0),
            Self::ClsInt2 | Self::ClsUni | Self::ClsOo | Self::ScmInt | Self::ScmUni => {
                (0, count, 0)
            }
            Self::PrpAdp | Self::CaxAdc | Self::EqDiff2 | Self::EqDiff3 => (0, 0, count),
        };
        let whole = (0..one).map(move |_| self.whole(count));
        let single = members.clone().take(each);
        let single = single.map(move |member| self.with_member(count, member));
        let pairs = members.take(pairs);
        let pairs = pairs.flat_map(move |i| (i + 1..=count).map(move |j| (i, j)));
        let pairs = pairs.map(move |(i, j)| self.with_pair(count, i, j));
        Ok(whole.chain(single).chain(pairs))
    }

    /// The premises that name a list, and those of the list itself.
    fn list(self, count: usize) -> Vec<[String; 3]> {
        let kind = match self {
            Self::PrpAdp => Some("owl:AllDisjointProperties"),
            Self::CaxAdc => Some("owl:AllDisjointClasses"),
            Self::EqDiff2 | Self::EqDiff3 => Some("owl:AllDifferent"),
            _ => None,
        };
        let property = self.list_property();
        let local = property
            .rsplit_once('#')
            .map_or(property, |(_, local)| local);
        // bounded: two triples for each member of one list, and two more.
        let mut body: Vec<_> = kind
            .map(|kind| owned(["?a", "rdf:type", kind]))
            .into_iter()
            .collect();
        body.push(owned(["?a", &format!("owl:{local}"), "?l1"]));
        for cell in 1..=count {
            let next = if cell == count {
                "rdf:nil".to_owned()
            } else {
                format!("?l{}", cell + 1)
            };
            body.push(owned([
                &format!("?l{cell}"),
                "rdf:first",
                &format!("?m{cell}"),
            ]));
            body.push(owned([&format!("?l{cell}"), "rdf:rest", &next]));
        }
        body
    }
    /// A clause that needs every member.
    fn whole(self, count: usize) -> Rule {
        let mut body = self.list(count);
        let member = |member| format!("?m{member}");
        let value = |value| format!("?z{value}");
        match self {
            Self::PrpSpo2 => {
                body.extend((1..=count).map(|n| owned([&value(n), &member(n), &value(n + 1)])));
                Self::rule(["?z1", "?a", &value(count + 1)], &body)
            }
            Self::PrpKey => {
                for one in ["?x", "?y"] {
                    body.push(owned([one, "rdf:type", "?a"]));
                    body.extend((1..=count).map(|n| owned([one, &member(n), &value(n)])));
                }
                Self::rule(["?x", "owl:sameAs", "?y"], &body)
            }
            _ => {
                body.extend((1..=count).map(|n| owned(["?x", "rdf:type", &member(n)])));
                Self::rule(["?x", "rdf:type", "?a"], &body)
            }
        }
    }
    /// The rule of a clause for one member.
    fn with_member(self, count: usize, member: usize) -> Rule {
        let mut body = self.list(count);
        let member = &format!("?m{member}");
        match self {
            Self::ClsInt2 => {
                body.push(owned(["?x", "rdf:type", "?a"]));
                Self::rule(["?x", "rdf:type", member], &body)
            }
            Self::ClsUni => {
                body.push(owned(["?x", "rdf:type", member]));
                Self::rule(["?x", "rdf:type", "?a"], &body)
            }
            Self::ClsOo => Self::rule([member, "rdf:type", "?a"], &body),
            Self::ScmInt => Self::rule(["?a", "rdfs:subClassOf", member], &body),
            _ => Self::rule([member, "rdfs:subClassOf", "?a"], &body),
        }
    }
    /// The rule of a clause that concludes `false` for two members.
    fn with_pair(self, count: usize, first: usize, second: usize) -> Rule {
        let mut body = self.list(count);
        let [first, second] = [first, second].map(|member| format!("?m{member}"));
        let shared: &[&str] = match self {
            Self::PrpAdp => {
                body.extend([&first, &second].map(|p| owned(["?u", p, "?v"])));
                &["?u", "?v"]
            }
            Self::CaxAdc => {
                body.extend([&first, &second].map(|c| owned(["?z", "rdf:type", c])));
                &["?z"]
            }
            _ => {
                body.push(owned([&first, "owl:sameAs", &second]));
                &[]
            }
        };
        let relation = self
            .witness_relation()
            .expect("only clauses that conclude false are about pairs");
        let terms = ["?a", &first, &second]
            .into_iter()
            .chain(shared.iter().copied());
        let head = Atom {
            predicate: PredicateSymbol::new(relation),
            terms: terms.map(Pattern::term).collect(),
        };
        checked(head, &body)
    }
    fn rule(head: [&str; 3], body: &[[String; 3]]) -> Rule {
        checked(Pattern(head).atom(), body)
    }
}
fn owned(terms: [&str; 3]) -> [String; 3] {
    terms.map(str::to_owned)
}
fn checked(head: Atom, body: &[[String; 3]]) -> Rule {
    let atoms = body.iter().map(|terms| {
        let [s, p, o] = terms.each_ref().map(String::as_str);
        Literal::Positive(Pattern([s, p, o]).atom())
    });
    Rule::try_new(head, atoms.collect()).expect("the list clauses are safe Datalog")
}
