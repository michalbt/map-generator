mod combinator;
mod declaration;
mod parse;
mod primitive;
mod property_value;
mod selector;
mod stylesheet;
mod tag_or_role_test;
#[cfg(test)]
mod test_helpers;
mod whitespace;

pub(crate) use declaration::typed_declaration;
pub(crate) use parse::{MapCssParser, Parse};
