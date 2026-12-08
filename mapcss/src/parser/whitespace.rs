use nom::{
    Parser,
    branch::alt,
    bytes::complete::{is_not, tag, take_until},
    character::complete::multispace1,
    combinator::{cut, rest, value},
    multi::{many0_count, many1_count},
};

use crate::{
    error::MapCssErrorKind,
    parser::parse::{Input, MapCssResult, WithError},
};

fn single_line_comment(input: Input) -> MapCssResult<()> {
    value((), (tag("//"), alt((is_not("\n\r"), rest)))).parse(input)
}

fn multi_line_comment(input: Input) -> MapCssResult<()> {
    value(
        (),
        (
            tag("/*"),
            cut(take_until("*/").with_error(MapCssErrorKind::UnclosedMultilineComment)),
            tag("*/"),
        ),
    )
    .parse(input)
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

#[cfg(test)]
mod tests {
    use crate::parser::test_helpers::*;

    use super::*;

    #[test]
    fn whitespace_and_comment_parsing() {
        expect_ok(whitespace0, "", ());
        expect_ok(whitespace0, "  ", ());
        expect_ok(whitespace0, " \n\r\r\t", ());
        expect_ok(whitespace0, " /* hello! \n */\t", ());
        expect_ok(whitespace0, "// hi\n", ());
        expect_ok(whitespace0, "// hi", ());
        expect_remaining(whitespace0, "// hi hi \n\r\t a", "a");
        expect_remaining(whitespace0, "/* // */// /*\n x", "x");
        expect_nom_error(whitespace1, "");
        expect_error(
            whitespace0,
            "/* a \n",
            MapCssErrorKind::UnclosedMultilineComment,
        );
    }
}
