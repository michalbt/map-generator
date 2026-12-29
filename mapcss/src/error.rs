use std::num::ParseIntError;

use nom::error::{ErrorKind, FromExternalError, ParseError};
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum MapCssErrorKind {
    #[error("internal parser error: {e}", e=.0.description())]
    Nom(ErrorKind),
    #[error("expected object type")]
    ObjectTypeExpected,
    #[error("expected tag key or 'role'")]
    TagKeyExpected,
    #[error("expected tag value (either string or number)")]
    TagValueExpected,
    #[error("expected numeric tag value")]
    TagNumericValueExpected,
    #[error("expected string tag value")]
    TagStringValueExpected,
    #[error("expected regular expression delimited by forward slashes")]
    RegexExpected,
    #[error("invalid regular expression")]
    InvalidRegex,
    #[error("expected relation role string")]
    RelationRoleExpected,
    #[error("expected test delimited by square brackets")]
    TestBlockExpected,
    #[error("expected tag key or exclamation mark")]
    TagKeyOrExclamationExpected,
    #[error("invalid token inside test")]
    InvalidTokenInsideTest,
    #[error("unclosed test")]
    UnclosedTestBlock,
    #[error("use of 'role' pseudo-tag is not allowed here")]
    InvalidPseudoTagUsage,
    #[error("expected closing parenthesis")]
    ClosingParenthesisExpected,
    #[error("unclosed string delimited by double quotes")]
    UnclosedDoubleQuotedString,
    #[error("unclosed string delimited by single quotes")]
    UnclosedSingleQuotedString,
    #[error("unclosed regular expression delimited by forward slashes")]
    UnclosedRegex,
    #[error("unclosed multiline comment")]
    UnclosedMultilineComment,
    #[error("expected integer")]
    IntegerExpected,
    #[error("expected float")]
    FloatExpected,
    #[error("expected percentage (number followed by '%' sign)")]
    PercentageExpected,
    #[error("expected float or percentage (number followed by '%' sign)")]
    FloatOrPercentageExpected,
    #[error("invalid color format")]
    InvalidHashColor,
    #[error("expected float between 0 and 1 as a color channel")]
    ColorUnitFloatExpected,
    #[error("color channel float out of range, expected float between 0 and 1")]
    ColorUnitFloatOutOfRange,
    #[error("expected comma")]
    CommaExpected,
    #[error("expected float between 0 and 1 as alpha channel")]
    ColorAlphaUnitFloatExpected,
    #[error("alpha channel float out of range, expected float between 0 and 1")]
    ColorAlphaUnitFloatOutOfRange,
    #[error("invalid color name")]
    InvalidNamedColor,
    #[error("expected color (examples of valid formats: 'red', 'rgb(1.0, 0.0, 0.0)', '#ff0000')")]
    ColorExpected,
    #[error("expected url in the format 'url(https://example.com/)'")]
    UrlExpected,
    #[error("expected comma-separated list of integers")]
    CommaSeparatedIntegerListExpected,
    #[error("comma-separated list of integers must have at least 2 elements")]
    CommaSeparatedIntegerListTooShort,
    #[error("expected font weight (valid values: 'normal', 'bold')")]
    FontWeightExpected,
    #[error("expected font style (valid values: 'normal', 'italic')")]
    FontStyleExpected,
    #[error("expected font variant (valid values: 'normal', 'small-caps')")]
    FontVariantExpected,
    #[error("expected text decoration (valid values: 'none', 'underline')")]
    TextDecorationExpected,
    #[error(
        "expected text transform (valid values: 'none', 'uppercase', 'lowercase', 'capitalize')"
    )]
    TextTransformExpected,
    #[error("expected text position (valid values: 'line', 'center')")]
    TextPositionExpected,
    #[error("expected property name")]
    PropertyNameExpected,
    #[error("property name is not supported")]
    UnsupportedPropertyName,
    #[error("expected colon")]
    ColonExpected,
    #[error("expected semicolon")]
    SemicolonExpected,
    #[error("expected declaration block delimited by curly brackets")]
    DeclarationBlockExpected,
    #[error("unclosed declaration block")]
    UnclosedDeclarationBlock,
}

#[derive(Clone, Debug, PartialEq, Error)]
#[error("MapCSS error at {input}: {kind}")]
pub struct MapCssError<I> {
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
