let all_set = std::iter::repeat(quote! { Set })
    .take(required_fields.len());

let build_impl = quote! {
    impl #builder_name<#(#all_set),*> {
        fn build(self) -> #struct_name {
            #struct_name {
                #(
                    #required_field_names: self.#required_field_names.unwrap(),
                )*
                #(
                    #optional_field_names: self.#optional_field_names,
                )*
            }
        }
    }
};
