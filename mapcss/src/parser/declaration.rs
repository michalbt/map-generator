use nom::{
    Parser, bytes::complete::tag_no_case, character::complete::char, combinator::cut,
    sequence::delimited,
};

use crate::{
    error::MapCssErrorKind,
    parser::{
        parse::{MapCssParser, Parse, WithError},
        whitespace::whitespace0,
    },
    types::{declaration::Declaration, tag_or_role_test::RawTagKey},
};

pub(crate) fn typed_declaration<'a, TValue: Parse, TTagKey: Parse>(
    property_name: &'static str,
    mapping: impl FnMut(TValue) -> Declaration<TTagKey>,
) -> impl MapCssParser<'a, Declaration<TTagKey>> {
    delimited(
        (
            tag_no_case(property_name).with_error(MapCssErrorKind::PropertyNameExpected),
            whitespace0,
            char(':').with_error(MapCssErrorKind::ColonExpected),
            whitespace0,
        ),
        cut(TValue::parse()),
        (
            whitespace0,
            cut(char(';').with_error(MapCssErrorKind::SemicolonExpected)),
        ),
    )
    .map(mapping)
}

impl Parse for Declaration<RawTagKey> {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        Self::get_inner_parser().with_error(MapCssErrorKind::UnsupportedPropertyName)
    }
}
