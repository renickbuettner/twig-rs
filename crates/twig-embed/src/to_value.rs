//! `#[derive(ToValue)]`: a struct with named fields becomes an eager `Array`.

use crate::codegen::{array_body, impl_header, krate};
use crate::error::Error;
use crate::parse;
use proc_macro::TokenStream;

pub fn expand(input: TokenStream) -> Result<TokenStream, Error> {
    let item = parse::item(input, "ToValue")?;
    let k = krate(&item)?;
    let trait_impl = impl_header(&item, &k, &format!("{k}::ToValue"));
    let inherent = impl_header(&item, &k, "");
    let body = array_body(&item, &k);
    let code = format!(
        "{trait_impl} {{ fn to_value(&self) -> {k}::Value {{ {k}::Value::array(self.to_array()) }} }} \
         {inherent} {{ /// The fields as an array (field name, or the `rename`, to value).\n \
         pub fn to_array(&self) -> {k}::Array {{ {body} }} }}"
    );
    code.parse().map_err(|_| {
        Error::new(
            item.name_span,
            "internal error in #[derive(ToValue)]: generated code does not parse",
        )
    })
}
