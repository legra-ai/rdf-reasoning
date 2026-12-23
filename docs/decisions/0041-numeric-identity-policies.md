# ADR 0041: Policies for equal numbers

Products that compare literals by value need one answer to the question which numbers are
the same number. There are three useful ones. `NumericIdentityPolicy` names them, so that
products that use this crate have the same names with the same meaning:

| Policy | Name in options | Numbers that are the same |
| --- | --- | --- |
| `XsdStrict` | `xsd-strict` | Same value and same written datatype |
| `XsdValueSpaces` | `xsd-value-spaces` | Same value in XSD 1.1: one space for `xsd:decimal` and the datatypes derived from it, one for `xsd:float` and one for `xsd:double` |
| `ExactNumber` | `exact-number` | Same exact value, whatever the datatype |

Each policy keeps the equal numbers of the one before it and adds more.

`XsdValueSpaces` is the identity of `RdfSelectedValue`
([ADR 0038](0038-selected-datatype-catalogue.md)), and what the rules of a standard mean.
`ExactNumber` compares the mathematical value. A float has the value that it was rounded
to, so `0.5` is one number in all datatypes and `0.1` is not. Both zeros are one number, and
float and double share their infinities and `NaN`.

The policy is only about numbers. All other values have their XSD identity under every
policy, so two times with different offsets stay different values.

`RdfSelectedValue::into_identity` gives an `RdfValueIdentity` to compare, hash and sort into
groups. Its hash depends on the hasher, so it is no format to store.

There is no default. The choice belongs to a product: a database fixes it for a workspace,
and a reasoner that implements a standard starts with `XsdValueSpaces`.

`owl:rational` is no datatype of this catalogue. A product that has it puts it in the value
space of `xsd:decimal`, which OWL 2 has as a part of it.

## Rules

`OwlDatatypeRuleId` has `dt-eq` and `dt-diff` of OWL 2 RL for literals of every datatype. An
adapter supplies `OWL_LITERAL_VALUE_RELATION`, with the identity above as the value of each
literal. A literal without a known value is not in it, and the rules say nothing about it.
[`numeric/dt-eq` and `numeric/dt-diff`](0008-numeric-identity-clauses.md) are for numbers
only, with the identity of `OwlNumericValue`, and do not change.

`dt-diff` gives a conclusion for every ordered pair of different values. An executor can
leave it out and compare values where it matters.

## Cases

`NumericIdentityCase::ALL` has pairs of numbers with the answer of each policy. It is part
of the library, so that a product with a comparison of its own can test that one too.
