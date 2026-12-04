let struct_name = &input.ident;
let fields = match &input.data {
    syn::Data::Struct(data) => match &data.fields {
        syn::Fields::Named(fields) => &fields.named,
        _ => panic!("Builder only supports structs with named fields"),
    },
    _ => panic!("Builder only supports structs"),
};

let builder_name = syn::Ident::new(
    &format!("{}Builder", struct_name),
    struct_name.span(),
);

let field_names: Vec<_> = fields.iter()
    .map(|f| &f.ident)
    .collect();

let field_types: Vec<_> = fields.iter()
    .map(|f| &f.ty)
    .collect();
