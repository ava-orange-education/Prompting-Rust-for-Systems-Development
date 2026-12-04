for (idx, field) in required_fields.iter().enumerate() {
    let field_name = field.ident.as_ref().unwrap();
    let field_type = &field.ty;

    // Build type parameters with this field as Unset
    let mut from_params = Vec::new();
    // Build type parameters with this field as Set
    let mut to_params = Vec::new();

    for (i, state) in state_names.iter().enumerate() {
        if i == idx {
            from_params.push(quote! { Unset });
            to_params.push(quote! { Set });
        } else {
            from_params.push(quote! { #state });
            to_params.push(quote! { #state });
        }
    }

    // Generate all other field assignments
    let other_assignments = fields.iter()
        .filter(|f| f.ident != field.ident)
        .map(|f| {
            let name = &f.ident;
            quote! { #name: self.#name }
        });

    let setter = quote! {
        impl<#(#state_names),*> #builder_name<#(#from_params),*> {
            fn #field_name(
                self,
                value: #field_type
            ) -> #builder_name<#(#to_params),*> {
                #builder_name {
                    #field_name: Some(value),
                    #(#other_assignments,)*
                    _phantom: std::marker::PhantomData,
                }
            }
        }
    };
}
