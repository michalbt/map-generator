use std::str::FromStr;

use nom::{
    Parser,
    branch::alt,
    bytes::complete::{is_not, tag},
    character::complete::{alpha1, alphanumeric1, char, digit1, none_of},
    combinator::{all_consuming, cut, opt, peek, recognize, value},
    multi::{many0, many0_count, many1},
    number::complete::float as nom_float,
    sequence::delimited,
};

use crate::{
    error::MapCssErrorKind,
    parser::{
        parse::{Input, MapCssResult, WithError, input_to_string},
        whitespace::whitespace0,
    },
};

fn double_quoted_string_component(input: Input<'_>) -> MapCssResult<'_, &str> {
    alt((
        is_not("\"\\").map(input_to_string),
        value("\"", tag("\\\"")),
        value("\\", tag("\\\\")),
    ))
    .parse(input)
}

fn single_quoted_string_component(input: Input<'_>) -> MapCssResult<'_, &str> {
    alt((
        is_not("'\\").map(input_to_string),
        value("'", tag("\\'")),
        value("\\", tag("\\\\")),
    ))
    .parse(input)
}

pub(crate) fn string(input: Input) -> MapCssResult<String> {
    alt((
        delimited(
            char('"'),
            many0(double_quoted_string_component),
            cut(char('"').with_error(MapCssErrorKind::UnclosedDoubleQuotedString)),
        ),
        delimited(
            char('\''),
            many0(single_quoted_string_component),
            cut(char('\'').with_error(MapCssErrorKind::UnclosedSingleQuotedString)),
        ),
    ))
    .map(|v| v.join(""))
    .parse(input)
}

pub(crate) fn ident(input: Input<'_>) -> MapCssResult<'_, &str> {
    recognize((
        alt((alpha1, tag("_"), tag("-"))),
        many0_count(alt((alphanumeric1, tag("_"), tag("-")))),
    ))
    .map(input_to_string)
    .parse(input)
}

pub(crate) fn string_or_ident(input: Input) -> MapCssResult<String> {
    alt((string, ident.map(ToOwned::to_owned))).parse(input)
}

fn regex_component(input: Input<'_>) -> MapCssResult<'_, &str> {
    alt((
        is_not("/\\").map(input_to_string), // anything other than \ or / translates to itself
        value("/", tag("\\/")),             // \/ translates to /
        value("\\", (tag("\\"), peek(none_of("/")))), // \ followed by anything other than / translates to itself
    ))
    .parse(input)
}

pub(crate) fn regex(input: Input) -> MapCssResult<String> {
    delimited(
        char('/'),
        many1(regex_component), // empty regex is not accepted as it would be "//", which is a comment
        cut(char('/').with_error(MapCssErrorKind::UnclosedRegex)),
    )
    .map(|v| v.join(""))
    .parse(input)
}

pub(crate) fn float(input: Input) -> MapCssResult<f32> {
    nom_float.parse(input)
}

pub(crate) fn integer(input: Input) -> MapCssResult<i32> {
    // Parses a float fully and then tries to re-parse it as an integer to prevent
    // inputs like "12.3" getting parsed as 12 with ".3" as remaining input
    recognize(float)
        .and_then(all_consuming(
            recognize((opt(char('-')), digit1))
                .map(input_to_string)
                .map_res(i32::from_str),
        ))
        .parse(input)
}

pub(crate) fn comma(input: Input) -> MapCssResult<()> {
    value((), (whitespace0, char(','), whitespace0))
        .with_error(MapCssErrorKind::CommaExpected)
        .parse(input)
}

#[cfg(test)]
mod tests {
    use crate::parser::test_helpers::*;

    use super::*;

    #[test]
    fn string_or_ident_parsing() {
        expect_ok(string, "\"abc\"", "abc".into());
        expect_ok(string, "'abc'", "abc".into());
        expect_ok(string, "\"\"", "".into());
        expect_ok(string, "''", "".into());
        expect_ok(string, "\"'\"", "'".into());
        expect_ok(string, "'\"'", "\"".into());
        expect_ok(string, "\"a\\\"b\"", "a\"b".into());
        expect_ok(string, "\"a\\\\b\"", "a\\b".into());
        expect_ok(string, "'a\\'b'", "a'b".into());
        expect_ok(string, "'a\\\\b'", "a\\b".into());
        expect_error(string, "\"abc", MapCssErrorKind::UnclosedDoubleQuotedString);
        expect_error(string, "'abc", MapCssErrorKind::UnclosedSingleQuotedString);
        expect_ok(ident, "abc", "abc");
        expect_ok(ident, "_123aa", "_123aa");
        expect_ok(ident, "abc-def", "abc-def");
        expect_nom_error(ident, "123");
        expect_nom_error(ident, "");
        expect_remaining(ident, "abc@def", "@def");
        expect_ok(string_or_ident, "abc", "abc".into());
        expect_ok(string_or_ident, "\"abc\"", "abc".into());
    }
}
