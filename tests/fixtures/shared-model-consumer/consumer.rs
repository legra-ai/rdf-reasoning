//! Checked IRI roles must remain coherent with the shared RDF model.
//!
//! ```compile_fail
//! use iri_rfc3987::Iri;
//! use rdf_structural_model::Term;
//! let iri: Iri<String> = Default::default();
//! let _: Term = Term::iri(iri);
//! ```

#[cfg(test)]
mod tests {
    use datalog_structural_model::Program;
    use iri_rfc3987::{Iri, IriRef};
    use rdf_reasoning::Preset;
    use rdf_structural_model::Term;

    #[test]
    fn shared_iri_and_rdf_types_resolve_with_every_catalogue() {
        let _: Term = Term::iri(Iri::parse_owned("urn:consumer:checked".to_owned()).unwrap());
        for preset in Preset::ALL {
            let program: Program = preset.program();
            program.validate().unwrap();
        }
    }

    #[test]
    fn empty_reference_and_absolute_iri_have_distinct_admission() {
        let reference: IriRef<String> = Default::default();
        assert_eq!(reference.as_str(), "");
        assert!(IriRef::parse(reference.as_str()).is_ok());
        assert!(Iri::parse("").is_err());
    }
}
