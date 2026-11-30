use cssparser::color::{OPAQUE, clamp_unit_f32, parse_hash_color, parse_named_color};
use nom::Parser;
use nom::branch::alt;
use nom::bytes::complete::tag_no_case;
use nom::character::complete::char;
use nom::combinator::{fail, value};
use nom::multi::separated_list1;
use nom::sequence::{delimited, terminated};

use crate::error::MapCssErrorKind::{self, IntegerExpected};
use crate::parser::parse::{Parse, WithError};
use crate::parser::primitive::{float, integer, string};
use crate::parser::whitespace::whitespace0;
use crate::types::declaration::{
    AbsoluteFloatOrRelativePercentage, Color, Declaration, Float, FontStyle, FontVariant,
    FontWeight, Integer, IntegerList, Percentage, TextDecoration, TextPosition, TextTransform, Url,
};
use crate::types::selector::RawTagKey;

use super::parse::MapCssParser;

impl Parse for Integer {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        integer.with_error(MapCssErrorKind::IntegerExpected)
    }
}

impl Parse for Float {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        float.with_error(MapCssErrorKind::FloatExpected)
    }
}

impl Parse for Percentage {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        terminated(float, char('%'))
            .map(Percentage)
            .with_error(MapCssErrorKind::PercentageExpected)
    }
}

impl Parse for AbsoluteFloatOrRelativePercentage {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            Percentage::parse().map(Self::RelativePercentage),
            Float::parse().map(Self::AbsoluteFloat),
            fail().with_error(MapCssErrorKind::FloatOrPercentageExpected),
        ))
    }
}

/*
fn parse_hash_token(input: &mut Parser) -> Result<String, ()> {
    match input.next().map_err(|_| ())? {
        Token::IDHash(s) | Token::Hash(s) => Ok(s.to_string()),
        _ => Err(()),
    }
}

fn parse_color_unit_float<'i>(input: &mut Parser<'i, '_>) -> Result<u8, MapCssParseError<'i>> {
    let value = input
        .try_parse(|inp| inp.expect_number())
        .map_err(|_| input.new_custom_error(MapCssErrorKind::ColorUnitFloatExpected))?;
    if !(0.0..=1.0).contains(&value) {
        Err(input.new_custom_error(MapCssErrorKind::ColorUnitFloatOutOfRange))
    } else {
        Ok(clamp_unit_f32(value))
    }
}

fn parse_alpha<'i>(input: &mut Parser<'i, '_>) -> Result<f32, MapCssParseError<'i>> {
    let value = input
        .try_parse(|inp| inp.expect_number())
        .map_err(|_| input.new_custom_error(MapCssErrorKind::ColorAlphaUnitFloatExpected))?;
    if !(0.0..=1.0).contains(&value) {
        Err(input.new_custom_error(MapCssErrorKind::ColorAlphaUnitFloatOutOfRange))
    } else {
        Ok(value)
    }
}

fn parse_comma<'i>(input: &mut Parser<'i, '_>) -> Result<(), MapCssParseError<'i>> {
    input
        .try_parse(|inp| inp.expect_comma())
        .map_err(|_| input.new_custom_error(MapCssErrorKind::CommaExpected))
}

fn parse_rgb_function_content<'i>(
    input: &mut Parser<'i, '_>,
) -> Result<Color, MapCssParseError<'i>> {
    let r = parse_color_unit_float(input)?;
    parse_comma(input)?;
    let g = parse_color_unit_float(input)?;
    parse_comma(input)?;
    let b = parse_color_unit_float(input)?;
    Ok(Color { r, g, b, a: OPAQUE })
}

fn parse_rgba_function_content<'i>(
    input: &mut Parser<'i, '_>,
) -> Result<Color, MapCssParseError<'i>> {
    let Color { r, g, b, a: _ } = parse_rgb_function_content(input)?;
    parse_comma(input)?;
    let a = parse_alpha(input)?;
    Ok(Color { r, g, b, a })
}
*/

impl Parse for Color {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        todo!() as fn(_) -> _
    }
    /*fn parse<'i>(
        input: &mut Parser<'i, '_>,
        _ctx: &mut ParseContext,
    ) -> Result<Self, MapCssParseError<'i>> {
        if let Ok(hash_string) = input.try_parse(parse_hash_token) {
            parse_hash_color(hash_string.as_bytes())
                .map(|(r, g, b, a)| Color { r, g, b, a })
                .map_err(|_| input.new_custom_error(MapCssErrorKind::InvalidHashColor))
        } else if input
            .try_parse(|inp| inp.expect_function_matching("rgb"))
            .is_ok()
        {
            input.parse_nested_block(parse_rgb_function_content)
        } else if input
            .try_parse(|inp| inp.expect_function_matching("rgba"))
            .is_ok()
        {
            input.parse_nested_block(parse_rgba_function_content)
        } else if let Ok(color_name) =
            input.try_parse(|inp| inp.expect_ident().map(ToString::to_string))
        {
            parse_named_color(&color_name)
                .map(|(r, g, b)| Color { r, g, b, a: OPAQUE })
                .map_err(|_| input.new_custom_error(MapCssErrorKind::InvalidNamedColor))
        } else {
            Err(input.new_custom_error(MapCssErrorKind::ColorExpected))
        }
    }*/
}

impl Parse for Url {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        delimited(
            (tag_no_case("url"), whitespace0, char('('), whitespace0),
            string,
            (whitespace0, char(')')),
        )
        .map(Url)
        .with_error(MapCssErrorKind::UrlExpected)
    }
}

/// Expects the list to have at least 2 elements.
impl Parse for IntegerList {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        separated_list1(
            (whitespace0, char(','), whitespace0),
            integer.with_error(IntegerExpected),
        )
        .map_res(|l| {
            if l.len() < 2 {
                Err(MapCssErrorKind::CommaSeparatedIntegerListTooShort)
            } else {
                Ok(l)
            }
        })
        .with_error(MapCssErrorKind::CommaSeparatedIntegerListExpected)
    }
}

impl Parse for FontWeight {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            value(Self::Normal, tag_no_case("normal")),
            value(Self::Bold, tag_no_case("bold")),
        ))
        .with_error(MapCssErrorKind::FontWeightExpected)
    }
}

impl Parse for FontStyle {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            value(Self::Normal, tag_no_case("normal")),
            value(Self::Italic, tag_no_case("italic")),
        ))
        .with_error(MapCssErrorKind::FontStyleExpected)
    }
}

impl Parse for FontVariant {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            value(Self::Normal, tag_no_case("normal")),
            value(Self::SmallCaps, tag_no_case("small-caps")),
        ))
        .with_error(MapCssErrorKind::FontVariantExpected)
    }
}

impl Parse for TextDecoration {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            value(Self::None, tag_no_case("none")),
            value(Self::Underline, tag_no_case("underline")),
        ))
        .with_error(MapCssErrorKind::TextDecorationExpected)
    }
}

impl Parse for TextTransform {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            value(Self::None, tag_no_case("none")),
            value(Self::Uppercase, tag_no_case("uppercase")),
            value(Self::Lowercase, tag_no_case("lowercase")),
            value(Self::Capitalize, tag_no_case("capitalize")),
        ))
        .with_error(MapCssErrorKind::TextTransformExpected)
    }
}

impl Parse for TextPosition {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            value(Self::Line, tag_no_case("line")),
            value(Self::Center, tag_no_case("center")),
        ))
        .with_error(MapCssErrorKind::TextPositionExpected)
    }
}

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
        TValue::parse(),
        (
            whitespace0,
            char(';').with_error(MapCssErrorKind::SemicolonExpected),
        ),
    )
    .map(mapping)
}

impl Parse for Declaration<RawTagKey> {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        Self::get_inner_parser().with_error(MapCssErrorKind::UnsupportedPropertyName)
    }
}
