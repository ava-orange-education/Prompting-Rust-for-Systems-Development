let required_fields: Vec<_> = fields.iter()
    .filter(|f| !is_optional(f))
    .collect();

let optional_fields: Vec<_> = fields.iter()
    .filter(|f| is_optional(f))
    .collect();

fn is_optional(field: &syn::Field) -> bool {
    // Check for #[builder(optional)] attribute
    // or check if type is Option<T>
    has_builder_optional_attr(field) || is_option_type(&field.ty)
}
