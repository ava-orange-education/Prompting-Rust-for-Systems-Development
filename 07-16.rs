fn get_builder_default(field: &syn::Field) -> Option<syn::Expr> {
    for attr in &field.attrs {
        if attr.path().is_ident("builder") {
            if let Ok(syn::Meta::List(meta_list)) = &attr.meta {
                // Parse the nested tokens looking for "default = value"
                // Return the value expression
            }
        }
    }
    None
}
