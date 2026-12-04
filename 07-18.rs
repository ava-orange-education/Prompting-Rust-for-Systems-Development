let build_fields = fields.iter().map(|f| {
    let name = &f.ident;
    let default = get_builder_default(f);

    if let Some(default_val) = default {
        quote! {
            #name: self.#name.unwrap_or(#default_val)
        }
    } else {
        quote! {
            #name: self.#name.ok_or(concat!(
                stringify!(#name),
                " is required"
            ))?
        }
    }
});
