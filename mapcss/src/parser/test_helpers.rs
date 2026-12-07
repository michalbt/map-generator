use std::fmt::Debug;

use nom::Finish;

use crate::{
    error::MapCssErrorKind,
    parser::{MapCssParser, parse::Input},
};

fn prepare_input(raw_input: &str) -> Input<'_> {
    raw_input
}

fn empty_input() -> Input<'static> {
    ""
}

pub(crate) fn expect_ok<'a, O: Debug + PartialEq>(
    mut parser: impl MapCssParser<'a, O>,
    input: &'a str,
    expected_value: O,
) {
    let result = parser.parse(prepare_input(input));
    assert_eq!(result, Ok((empty_input(), expected_value)));
}

pub(crate) fn expect_error<'a, O: Debug + PartialEq>(
    mut parser: impl MapCssParser<'a, O>,
    input: &'a str,
    expected_error_kind: MapCssErrorKind,
) {
    let result = parser.parse(prepare_input(input)).finish();
    assert_eq!(result.map_err(|e| e.kind), Err(expected_error_kind));
}

pub(crate) fn expect_remaining<'a, O: Debug + PartialEq>(
    mut parser: impl MapCssParser<'a, O>,
    input: &'a str,
    expected_remaining_input: &'a str,
) {
    let result = parser.parse(prepare_input(input));
    assert_eq!(result.map(|(i, _)| i), Ok(expected_remaining_input));
}
