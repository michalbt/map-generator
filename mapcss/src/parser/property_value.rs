use cssparser::color::{clamp_unit_f32, parse_hash_color, parse_named_color};
use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag_no_case,
    character::complete::{char, hex_digit1},
    combinator::{cut, fail, map_parser, recognize, value, verify},
    sequence::{preceded, terminated},
};

use crate::{
    error::{InvalidHashColorError, InvalidNamedColorError, MapCssErrorKind},
    parser::{
        combinator::{comma_separated1, function_call},
        parse::{MapCssParser, Parse, WithError, input_to_string},
        primitive::{comma, float, ident, integer, string},
    },
    types::property_value::{
        AbsoluteFloatOrRelativePercentage, Color, Float, FontStyle, FontVariant, FontWeight,
        Integer, IntegerList, Percentage, TextDecoration, TextPosition, TextTransform, Url,
    },
};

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
        .map(|(r, g, b, a)| Color::from_rgba(r, g, b, a))
        .map_err(|_| InvalidHashColorError)
}

fn hex_hash_color<'a>() -> impl MapCssParser<'a, Color> {
    preceded(
        char('#'),
        cut(hex_digit1
            .map(input_to_string)
            .map_res(convert_hex_hash_color)),
    )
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
            .map(|(r, _, g, _, b)| Color::from_rgb(r, g, b)),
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
            .map(|(r, _, g, _, b, _, a)| Color::from_rgba(r, g, b, a)),
    )
}

fn convert_named_color(maybe_named_color: &str) -> Result<Color, InvalidNamedColorError> {
    if maybe_named_color.to_lowercase() == "transparent" {
        Ok(Color::from_rgba(0, 0, 0, 0.0))
    } else {
        parse_named_color(maybe_named_color)
            .map(|(r, g, b)| Color::from_rgb(r, g, b))
            .map_err(|_| InvalidNamedColorError)
    }
}

fn named_color<'a>() -> impl MapCssParser<'a, Color> {
    // This uses ident twice but I found no other way with this cut
    map_parser(recognize(ident), cut(ident.map_res(convert_named_color)))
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
        comma_separated1(
            integer.with_error(MapCssErrorKind::CommaSeparatedIntegerListExpected),
            integer.with_error(MapCssErrorKind::IntegerExpected),
        )
        .map_res(|l| {
            if l.len() < 2 {
                Err(MapCssErrorKind::CommaSeparatedIntegerListTooShort)
            } else {
                Ok(l)
            }
        })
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

#[cfg(test)]
mod tests {
    use crate::parser::test_helpers::*;

    use super::*;

    #[test]
    fn integer_parsing() {
        expect_ok(Integer::parse(), "123", 123);
        expect_ok(Integer::parse(), "-15", -15);
        expect_ok(Integer::parse(), "2147483647", 2147483647);
        expect_error(Integer::parse(), "12.3", MapCssErrorKind::IntegerExpected);
        expect_error(Integer::parse(), "-", MapCssErrorKind::IntegerExpected);
        expect_error(Integer::parse(), "a", MapCssErrorKind::IntegerExpected);
    }

    #[test]
    fn float_parsing() {
        expect_ok(Float::parse(), "12.3", 12.3);
        expect_ok(Float::parse(), "-15", -15.0);
        expect_ok(Float::parse(), "1.5e-15", 1.5e-15);
        expect_ok(Float::parse(), ".7", 0.7);
        expect_error(Float::parse(), "e5", MapCssErrorKind::FloatExpected);
        expect_error(Float::parse(), "-e-1", MapCssErrorKind::FloatExpected);
        expect_error(Float::parse(), "a", MapCssErrorKind::FloatExpected);
    }

    #[test]
    fn percentage_parsing() {
        expect_ok(Percentage::parse(), "5%", Percentage(5.0));
        expect_ok(Percentage::parse(), "200.4%", Percentage(200.4));
        expect_error(
            Percentage::parse(),
            "%",
            MapCssErrorKind::PercentageExpected,
        );
        expect_error(
            Percentage::parse(),
            "7",
            MapCssErrorKind::PercentageExpected,
        );
        expect_ok(
            AbsoluteFloatOrRelativePercentage::parse(),
            "5%",
            AbsoluteFloatOrRelativePercentage::RelativePercentage(Percentage(5.0)),
        );
        expect_ok(
            AbsoluteFloatOrRelativePercentage::parse(),
            "5",
            AbsoluteFloatOrRelativePercentage::AbsoluteFloat(5.0),
        );
        expect_error(
            AbsoluteFloatOrRelativePercentage::parse(),
            "abc",
            MapCssErrorKind::FloatOrPercentageExpected,
        );
    }

    #[test]
    fn rgb_color_parsing() {
        expect_ok(
            rgb_function(),
            "rgb(0.0, 0.5, 1.0)",
            Color::from_rgb(0, 128, 255),
        );
        expect_ok(rgb_function(), "rgb(1,1,1)", Color::from_rgb(255, 255, 255));
        expect_error(
            rgb_function(),
            "rgb(255, 255, 0)",
            MapCssErrorKind::ColorUnitFloatOutOfRange,
        );
        expect_error(
            rgb_function(),
            "rgb(1, 1, ",
            MapCssErrorKind::ColorUnitFloatExpected,
        );
        expect_error(rgb_function(), "rgb(1, 1", MapCssErrorKind::CommaExpected);
        expect_error(
            rgb_function(),
            "rgb(0.5, b",
            MapCssErrorKind::ColorUnitFloatExpected,
        );
    }

    #[test]
    fn rgba_function_content_parsing() {
        expect_ok(
            rgba_function(),
            "rgba(1.0, 0.5, 0.0, 0.7)",
            Color::from_rgba(255, 128, 0, 0.7),
        );
        expect_ok(
            rgba_function(),
            "rgba(0,0,0,1)",
            Color::from_rgba(0, 0, 0, 1.0),
        );
        expect_error(
            rgba_function(),
            "rgba(0, 0, 0, 2)",
            MapCssErrorKind::ColorAlphaUnitFloatOutOfRange,
        );
        expect_error(
            rgba_function(),
            "rgba(0, 0, 0,",
            MapCssErrorKind::ColorAlphaUnitFloatExpected,
        );
        expect_error(
            rgba_function(),
            "rgba(0, 0, 0",
            MapCssErrorKind::CommaExpected,
        );
        expect_error(
            rgba_function(),
            "rgba(0, 0, 0, 0",
            MapCssErrorKind::ClosingParenthesisExpected,
        );
    }

    #[test]
    fn color_parsing() {
        expect_ok(
            Color::parse(),
            "rgb(0.5, 0.5, 0.5)",
            Color::from_rgb(128, 128, 128),
        );
        expect_ok(
            Color::parse(),
            "rgba(0, 0.5, 1, 0.5)",
            Color::from_rgba(0, 128, 255, 0.5),
        );
        expect_ok(Color::parse(), "#abcdef", Color::from_rgb(0xab, 0xcd, 0xef));
        expect_ok(Color::parse(), "#123", Color::from_rgb(0x11, 0x22, 0x33));
        expect_ok(
            Color::parse(),
            "#A1B2",
            Color::from_rgba(0xaa, 0x11, 0xbb, 2.0 / 15.0),
        );
        expect_ok(
            Color::parse(),
            "#87654321",
            Color::from_rgba(0x87, 0x65, 0x43, 0x21 as f32 / 0xff as f32),
        );
        expect_ok(Color::parse(), "red", Color::from_rgb(255, 0, 0));
        expect_error(
            Color::parse(),
            "rgb(0, 0, 0, 0)",
            MapCssErrorKind::ClosingParenthesisExpected,
        );
        expect_error(
            Color::parse(),
            "rgba(1, 1, 1, 1 something)",
            MapCssErrorKind::ClosingParenthesisExpected,
        );
        expect_error(Color::parse(), "#12345", MapCssErrorKind::InvalidHashColor);
        expect_error(
            Color::parse(),
            "#123456789",
            MapCssErrorKind::InvalidHashColor,
        );
        expect_error(
            Color::parse(),
            "supergreen",
            MapCssErrorKind::InvalidNamedColor,
        );
        expect_error(Color::parse(), "123", MapCssErrorKind::ColorExpected);
    }

    #[test]
    fn url_parsing() {
        expect_ok(
            Url::parse(),
            "url(\"https://example.com/\")",
            Url("https://example.com/".into()),
        );
        expect_ok(Url::parse(), "url('a')", Url("a".into()));
        expect_error(Url::parse(), "example.com", MapCssErrorKind::UrlExpected);
        expect_error(
            Url::parse(),
            "url(example.com)",
            MapCssErrorKind::UrlExpected,
        );
    }

    #[test]
    fn comma_separated_integer_list_parsing() {
        expect_ok(IntegerList::parse(), "1, 2", vec![1, 2]);
        expect_ok(IntegerList::parse(), "-4, 15, 0", vec![-4, 15, 0]);
        expect_error(
            IntegerList::parse(),
            "1",
            MapCssErrorKind::CommaSeparatedIntegerListTooShort,
        );
        expect_error(IntegerList::parse(), "1,", MapCssErrorKind::IntegerExpected);
        expect_error(
            IntegerList::parse(),
            "1, 2,",
            MapCssErrorKind::IntegerExpected,
        );
        expect_error(
            IntegerList::parse(),
            "1, 2, 1.0",
            MapCssErrorKind::IntegerExpected,
        );
        expect_error(
            IntegerList::parse(),
            "something",
            MapCssErrorKind::CommaSeparatedIntegerListExpected,
        );
    }

    #[test]
    fn enum_parsing() {
        expect_ok(FontWeight::parse(), "normal", FontWeight::Normal);
        expect_ok(FontWeight::parse(), "bold", FontWeight::Bold);
        expect_error(
            FontWeight::parse(),
            "invalid",
            MapCssErrorKind::FontWeightExpected,
        );
        expect_ok(FontStyle::parse(), "normal", FontStyle::Normal);
        expect_ok(FontStyle::parse(), "italic", FontStyle::Italic);
        expect_error(
            FontStyle::parse(),
            "invalid",
            MapCssErrorKind::FontStyleExpected,
        );
        expect_ok(FontVariant::parse(), "normal", FontVariant::Normal);
        expect_ok(FontVariant::parse(), "small-caps", FontVariant::SmallCaps);
        expect_error(
            FontVariant::parse(),
            "invalid",
            MapCssErrorKind::FontVariantExpected,
        );
        expect_ok(TextDecoration::parse(), "none", TextDecoration::None);
        expect_ok(
            TextDecoration::parse(),
            "underline",
            TextDecoration::Underline,
        );
        expect_error(
            TextDecoration::parse(),
            "invalid",
            MapCssErrorKind::TextDecorationExpected,
        );
        expect_ok(TextTransform::parse(), "none", TextTransform::None);
        expect_ok(
            TextTransform::parse(),
            "uppercase",
            TextTransform::Uppercase,
        );
        expect_ok(
            TextTransform::parse(),
            "lowercase",
            TextTransform::Lowercase,
        );
        expect_ok(
            TextTransform::parse(),
            "capitalize",
            TextTransform::Capitalize,
        );
        expect_error(
            TextTransform::parse(),
            "invalid",
            MapCssErrorKind::TextTransformExpected,
        );
        expect_ok(TextPosition::parse(), "line", TextPosition::Line);
        expect_ok(TextPosition::parse(), "center", TextPosition::Center);
        expect_error(
            TextPosition::parse(),
            "invalid",
            MapCssErrorKind::TextPositionExpected,
        );
    }
}
