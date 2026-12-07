# ADR 0032: Exact XSD duration lexical values

Status: Accepted

## Decision

`rdf-reasoning` interprets the raw lexical spaces of
[duration](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#duration),
[yearMonthDuration](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#yearMonthDuration),
and [dayTimeDuration](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#dayTimeDuration).
A common value consists of arbitrary-precision integer months and exact decimal
seconds. Equality and hashing compare this pair, including across derived
selectors; calendar-dependent conversion of months to seconds is not defined.
The original lexical spelling and selected datatype are retained separately.
Checked text and binary Serde carries both and reapplies lexical membership.

The defining durationLexicalRep productions in XSD 1.1 §3.3.6.2 govern
membership, including `PT.5S` and `PT1.S`. The later claimed-equivalent regex
requires digits on both sides of a decimal point and conflicts with those
productions. [Michael Kay's September 2023 comment](https://lists.w3.org/Archives/Public/www-xml-schema-comments/2023JulSep/0000.html)
identifies the discrepancy; it is not an approved erratum. This contract selects
the explicit defining productions, without claiming that the conflict is resolved.
Derived datatype restrictions reject excluded components even when zero.
XML Schema pre-lexical whitespace processing does not alter raw RDF lexical input.

The input limit is 1,048,576 UTF-8 bytes and the total numeric digit limit is
4,096. Both are resource refusals distinct from malformed lexical syntax.
All intermediate integers and strings are bounded by those per-literal limits.
No canonical encoding, order relation, addition operation, datatype map or
entailment preset is supplied by this interpretation contract.
