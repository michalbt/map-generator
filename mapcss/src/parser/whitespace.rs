use nom::{
    Parser,
    branch::alt,
    bytes::complete::{is_not, tag, take_until},
    character::complete::multispace1,
    combinator::value,
    multi::{many0_count, many1_count},
};

use crate::parser::parse::{Input, MapCssResult};

fn single_line_comment(input: Input) -> MapCssResult<()> {
    value((), (tag("//"), is_not("\n\r"))).parse(input)
}

fn multi_line_comment(input: Input) -> MapCssResult<()> {
    value((), (tag("/*"), take_until("*/"), tag("*/"))).parse(input)
}

fn whitespace_component(input: Input) -> MapCssResult<()> {
    alt((
        single_line_comment,
        multi_line_comment,
        value((), multispace1),
    ))
    .parse(input)
}

pub(crate) fn whitespace0(input: Input) -> MapCssResult<()> {
    value((), many0_count(whitespace_component)).parse(input)
}

pub(crate) fn whitespace1(input: Input) -> MapCssResult<()> {
    value((), many1_count(whitespace_component)).parse(input)
}
