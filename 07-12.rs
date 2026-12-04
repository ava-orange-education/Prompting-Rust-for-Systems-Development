let expanded = quote! {
    struct #builder_name {
        #(#field_names: Option<#field_types>,)*
    }

    impl #builder_name {
        fn new() -> Self {
            Self {
                #(#field_names: None,)*
            }
        }

        #(
            fn #field_names(mut self, value: #field_types) -> Self {
                self.#field_names = Some(value);
                self
            }
        )*

        fn build(self) -> Result<#struct_name, String> {
            Ok(#struct_name {
                #(
                    #field_names: self.#field_names
                        .ok_or(concat!(
                            stringify!(#field_names),
                            " is required"
                        ))?,
                )*
            })
        }
    }

    impl #struct_name {
        fn builder() -> #builder_name {
            #builder_name::new()
        }
    }
};
