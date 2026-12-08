use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag_no_case,
    character::complete::char,
    combinator::{cut, fail, peek},
    sequence::{delimited, preceded},
};

use crate::{
    error::MapCssErrorKind,
    parser::{
        parse::{MapCssParser, Parse, WithError},
        primitive::ident,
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
            tag_no_case(property_name),
            whitespace0,
            cut(char(':').with_error(MapCssErrorKind::ColonExpected)),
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
        preceded(
            peek(ident).with_error(MapCssErrorKind::PropertyNameExpected),
            alt((
                Self::get_inner_parser(),
                fail().with_error(MapCssErrorKind::UnsupportedPropertyName),
            )),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        parser::test_helpers::*,
        types::property_value::{
            AbsoluteFloatOrRelativePercentage, Color, FontWeight, Percentage, Url,
        },
    };

    use super::*;

    #[test]
    fn declaration_parsing() {
        expect_ok(Declaration::parse(), "z-index: 5;", Declaration::ZIndex(5));
        expect_ok(Declaration::parse(), "width: 4.5;", Declaration::Width(4.5));
        expect_ok(
            Declaration::parse(),
            "icon-width: 30%;",
            Declaration::IconWidth(AbsoluteFloatOrRelativePercentage::RelativePercentage(
                Percentage(30.0),
            )),
        );
        expect_ok(
            Declaration::parse(),
            "casing-color: red;",
            Declaration::CasingColor(Color::from_rgb(255, 0, 0)),
        );
        expect_ok(
            Declaration::parse(),
            "text-color: #123456;",
            Declaration::TextColor(Color::from_rgb(0x12, 0x34, 0x56)),
        );
        expect_ok(
            Declaration::parse(),
            "fill-image: url('a');",
            Declaration::FillImage(Url("a".into())),
        );
        expect_ok(
            Declaration::parse(),
            "dashes: 1, 2, 3;",
            Declaration::Dashes(vec![1, 2, 3]),
        );
        expect_ok(
            Declaration::parse(),
            "text: \"name\";",
            Declaration::Text(RawTagKey("name".into())),
        );
        expect_ok(
            Declaration::parse(),
            "font-weight: normal;",
            Declaration::FontWeight(FontWeight::Normal),
        );
        expect_error(
            Declaration::parse(),
            "text color: value;",
            MapCssErrorKind::ColonExpected,
        );
        expect_error(
            Declaration::parse(),
            "123name: value;",
            MapCssErrorKind::PropertyNameExpected,
        );
        expect_error(
            Declaration::parse(),
            "color: ;",
            MapCssErrorKind::ColorExpected,
        );
        expect_error(
            Declaration::parse(),
            "color: rgb(-5);",
            MapCssErrorKind::ColorUnitFloatOutOfRange,
        );
        expect_error(
            Declaration::parse(),
            "font-size: 12",
            MapCssErrorKind::SemicolonExpected,
        );
        expect_error(
            Declaration::parse(),
            "font-size: 12 value2;",
            MapCssErrorKind::SemicolonExpected,
        );
        expect_error(
            Declaration::parse(),
            "color: rgb(0, 0, 0;",
            MapCssErrorKind::ClosingParenthesisExpected,
        );
        expect_error(
            Declaration::parse(),
            "text-decoration: 7;",
            MapCssErrorKind::TextDecorationExpected,
        );
        expect_error(
            Declaration::parse(),
            "unknown-property: 4.3;",
            MapCssErrorKind::UnsupportedPropertyName,
        );
        expect_remaining(Declaration::parse(), "color: red; width: 2;", " width: 2;");
    }
}
