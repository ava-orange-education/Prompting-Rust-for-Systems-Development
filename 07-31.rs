#[test]
fn builder_requires_all_fields() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/missing_required_field.rs");
}
