# ADR 0036: Selected numeric literal clauses

`RdfNumericLiteralRuleId` names the opt-in numeric datatypes a caller may add
to the [default recognition map](0016-rdf12-default-datatypes.md):
`xsd:integer`, `xsd:decimal`, `xsd:float`, `xsd:double` and `xsd:int`. Each id maps to
its shared `xsd-datatypes` selector, which owns the lexical mapping and value
identity. Encountering a datatype IRI in a graph never selects it.

Each selected id supplies three clause families. `definition` is
[`GrdfD1`](0017-rdf12-generalized-literal-typing.md) over validated literal
metadata. `class_definitions` seeds the datatype as an `rdfs:Datatype` and a
subclass of `rdfs:Literal`. `conflict_definition` reports a member that is
also typed by a mandatory default datatype, following
[the default conflict decision](0020-rdf12-datatype-conflicts.md). A lexical
form with no value under the selected mapping is ill-typed; the adapter
reports it from the shared lexical error and never binds a metadata premise.

XSD 1.1 decimal, float and double are distinct primitive value spaces, and
integer values are decimal values. `xsd:int` is derived from `xsd:integer`
(through `xsd:long`), so its values are the integers from -2147483648 through
2147483647 and share their identities with integer and decimal values:
`"3"^^xsd:int` and `"3"^^xsd:integer` denote the same value. Its lexical space
admits no leading or trailing whitespace, so `" 3 "^^xsd:int` is ill-typed; XML
Schema whitespace-facet processing is not applied to RDF lexical forms.
`RdfNumericValueSpace` records that classification. `RdfNumericDatatypeConflictId`
enumerates the seven unordered selected pairs with disjoint spaces:
integer/float, integer/double, decimal/float, decimal/double, float/double,
int/float and int/double. Each checked positive clause
emits the shared member key into a dedicated unary diagnostic relation, with
the same evidence and asynchronous-access discipline as the default conflicts.
Integer/decimal, int/integer and int/decimal overlap is never a conflict.

Floating values keep their IEEE identities. `+0` and `-0` are distinct values,
each floating space has a single NaN, and `INF`, `-INF` and out-of-range
lexical forms map to signed infinities. Values of different spaces never compare
equal, so `"1"^^xsd:float`, `"1"^^xsd:double` and `"1"^^xsd:decimal` denote
three distinct values.
