let state_names: Vec<_> = required_fields.iter()
    .map(|f| {
        let name = f.ident.as_ref().unwrap();
        syn::Ident::new(
            &format!("{}State", capitalize(name)),
            name.span(),
        )
    })
    .collect();

let builder_type_params = quote! {
    <#(#state_names),*>
};

let expanded = quote! {
    struct Set;
    struct Unset;

    struct #builder_name #builder_type_params {
        #(#field_names: Option<#field_types>,)*
        _phantom: std::marker::PhantomData<(#(#state_names),*)>,
    }
};
