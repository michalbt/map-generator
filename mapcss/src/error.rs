use std::num::ParseIntError;

use nom::error::{ErrorKind, FromExternalError, ParseError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapCssErrorKind {
    Nom(ErrorKind),
    ObjectTypeExpected,
    TagKeyExpected,
    TagValueExpected,
    TagNumericValueExpected,
    TagStringValueExpected,
    RegexExpected,
    InvalidRegex,
    RelationRoleExpected,
    TestBlockExpected,
    TagKeyOrExclamationExpected,
    InvalidTokenInsideTagTest,
    InvalidTokenInsideRoleTest,
    ClosingSquareBracketExpected,
    InvalidPseudoTagUsage,
    ClosingParenthesisExpected,
    UnclosedDoubleQuotedString,
    UnclosedSingleQuotedString,
    UnclosedRegex,
    UnclosedMultilineComment,
    IntegerExpected,
    FloatExpected,
    PercentageExpected,
    FloatOrPercentageExpected,
    InvalidHashColor,
    ColorUnitFloatExpected,
    ColorUnitFloatOutOfRange,
    CommaExpected,
    ColorAlphaUnitFloatExpected,
    ColorAlphaUnitFloatOutOfRange,
    InvalidNamedColor,
    ColorExpected,
    UrlExpected,
    CommaSeparatedIntegerListExpected,
    CommaSeparatedIntegerListTooShort,
    FontWeightExpected,
    FontStyleExpected,
    FontVariantExpected,
    TextDecorationExpected,
    TextTransformExpected,
    TextPositionExpected,
    PropertyNameExpected,
    UnsupportedPropertyName,
    ColonExpected,
    SemicolonExpected,
    DeclarationBlockExpected,
    UnclosedDeclarationBlock,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MapCssError<I> {
    pub input: I,
    pub kind: MapCssErrorKind,
}

impl<I> ParseError<I> for MapCssError<I> {
    fn from_error_kind(input: I, kind: ErrorKind) -> Self {
        Self {
            input,
            kind: MapCssErrorKind::Nom(kind),
        }
    }

    fn append(_input: I, _kind: ErrorKind, other: Self) -> Self {
        other
    }
}

impl<I> FromExternalError<I, MapCssErrorKind> for MapCssError<I> {
    fn from_external_error(input: I, _kind: ErrorKind, e: MapCssErrorKind) -> Self {
        Self { input, kind: e }
    }
}

impl<I> FromExternalError<I, ParseIntError> for MapCssError<I> {
    fn from_external_error(input: I, kind: ErrorKind, _e: ParseIntError) -> Self {
        Self {
            input,
            kind: MapCssErrorKind::Nom(kind),
        }
    }
}

impl<I> FromExternalError<I, regex::Error> for MapCssError<I> {
    fn from_external_error(input: I, _kind: ErrorKind, _e: regex::Error) -> Self {
        Self {
            input,
            kind: MapCssErrorKind::InvalidRegex,
        }
    }
}

pub(crate) struct InvalidHashColorError;

impl<I> FromExternalError<I, InvalidHashColorError> for MapCssError<I> {
    fn from_external_error(input: I, _kind: ErrorKind, _e: InvalidHashColorError) -> Self {
        Self {
            input,
            kind: MapCssErrorKind::InvalidHashColor,
        }
    }
}

pub(crate) struct InvalidNamedColorError;

impl<I> FromExternalError<I, InvalidNamedColorError> for MapCssError<I> {
    fn from_external_error(input: I, _kind: ErrorKind, _e: InvalidNamedColorError) -> Self {
        Self {
            input,
            kind: MapCssErrorKind::InvalidNamedColor,
        }
    }
}
