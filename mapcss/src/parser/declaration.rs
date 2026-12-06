use cssparser::color::{OPAQUE, clamp_unit_f32, parse_hash_color, parse_named_color};
use nom::Parser;
use nom::branch::alt;
use nom::bytes::complete::tag_no_case;
use nom::character::complete::{char, hex_digit1};
use nom::combinator::{cut, fail, value, verify};
use nom::sequence::{delimited, preceded, terminated};

use crate::error::MapCssErrorKind::{self, IntegerExpected};
use crate::error::{InvalidHashColorError, InvalidNamedColorError};
use crate::parser::combinator::{comma_separated1, function_call};
use crate::parser::parse::{Parse, WithError};
use crate::parser::primitive::{comma, float, ident, integer, string};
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

/// Expects `hex_color` to only contain hex characters
fn convert_hex_hash_color(hex_color: &str) -> Result<Color, InvalidHashColorError> {
    parse_hash_color(hex_color.as_bytes())
        .map(|(r, g, b, a)| Color { r, g, b, a })
        .map_err(|_| InvalidHashColorError)
}

fn hex_hash_color<'a>() -> impl MapCssParser<'a, Color> {
    preceded(char('#'), cut(hex_digit1.map_res(convert_hex_hash_color)))
        .with_error(MapCssErrorKind::InvalidHashColor)
}

fn unit_float<'a>(
    invalid_error: MapCssErrorKind,
    out_of_range_error: MapCssErrorKind,
) -> impl MapCssParser<'a, f32> {
    verify(float.with_error(invalid_error), |x| (0.0..=1.0).contains(x))
        .with_error(out_of_range_error)
}

fn color_unit_float<'a>() -> impl MapCssParser<'a, u8> {
    unit_float(
        MapCssErrorKind::ColorUnitFloatExpected,
        MapCssErrorKind::ColorUnitFloatOutOfRange,
    )
    .map(clamp_unit_f32)
}

fn color_alpha_unit_float<'a>() -> impl MapCssParser<'a, f32> {
    unit_float(
        MapCssErrorKind::ColorAlphaUnitFloatExpected,
        MapCssErrorKind::ColorAlphaUnitFloatOutOfRange,
    )
}

fn rgb_function<'a>() -> impl MapCssParser<'a, Color> {
    function_call(
        "rgb",
        (
            color_unit_float(),
            comma,
            color_unit_float(),
            comma,
            color_unit_float(),
        )
            .map(|(r, _, g, _, b)| Color { r, g, b, a: OPAQUE }),
    )
}

fn rgba_function<'a>() -> impl MapCssParser<'a, Color> {
    function_call(
        "rgba",
        (
            color_unit_float(),
            comma,
            color_unit_float(),
            comma,
            color_unit_float(),
            comma,
            color_alpha_unit_float(),
        )
            .map(|(r, _, g, _, b, _, a)| Color { r, g, b, a }),
    )
}

fn convert_named_color(maybe_named_color: &str) -> Result<Color, InvalidNamedColorError> {
    if maybe_named_color.to_lowercase() == "transparent" {
        Ok(Color {
            r: 0,
            g: 0,
            b: 0,
            a: 0.0,
        })
    } else {
        parse_named_color(maybe_named_color)
            .map(|(r, g, b)| Color { r, g, b, a: OPAQUE })
            .map_err(|_| InvalidNamedColorError)
    }
}

fn named_color<'a>() -> impl MapCssParser<'a, Color> {
    ident
        .map_res(convert_named_color)
        .with_error(MapCssErrorKind::InvalidNamedColor)
}

impl Parse for Color {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            hex_hash_color(),
            rgb_function(),
            rgba_function(),
            named_color(),
            fail().with_error(MapCssErrorKind::ColorExpected),
        ))
    }
}

impl Parse for Url {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        function_call("url", string)
            .map(Url)
            .with_error(MapCssErrorKind::UrlExpected)
    }
}

/// Expects the list to have at least 2 elements.
impl Parse for IntegerList {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        comma_separated1(integer.with_error(IntegerExpected))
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
