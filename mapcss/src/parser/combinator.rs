use nom::{
    bytes::complete::tag_no_case, character::complete::char, multi::separated_list1,
    sequence::delimited,
};

use crate::parser::{MapCssParser, primitive::comma, whitespace::whitespace0};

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
        inner,
        (whitespace0, char(')')),
    )
}

pub(crate) fn comma_separated1<'a, T>(
    element: impl MapCssParser<'a, T>,
) -> impl MapCssParser<'a, Vec<T>> {
    separated_list1(comma, element)
}
