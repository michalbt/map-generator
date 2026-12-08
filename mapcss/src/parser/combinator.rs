use nom::{
    Parser,
    bytes::complete::tag_no_case,
    character::complete::char,
    combinator::cut,
    multi::many0,
    sequence::{delimited, preceded},
};

use crate::{
    error::MapCssErrorKind,
    parser::{MapCssParser, parse::WithError, primitive::comma, whitespace::whitespace0},
};

pub(crate) fn function_call<'a, T>(
    function_name: &str,
    inner: impl MapCssParser<'a, T>,
) -> impl MapCssParser<'a, T> {
    delimited(
        (
            tag_no_case(function_name),
            whitespace0,
            char('('),
            whitespace0,
        ),
        cut(inner),
        (
            whitespace0,
            cut(char(')').with_error(MapCssErrorKind::ClosingParenthesisExpected)),
        ),
    )
}

pub(crate) fn comma_separated1<'a, T>(
    first_element: impl MapCssParser<'a, T>,
    other_element: impl MapCssParser<'a, T>,
) -> impl MapCssParser<'a, Vec<T>> {
    (first_element, many0(preceded(comma, cut(other_element))))
        .map(|(first, rest)| [first].into_iter().chain(rest.into_iter()).collect())
}
