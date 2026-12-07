pub(crate) type Integer = i32;

pub(crate) type Float = f32;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Percentage(pub f32);

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AbsoluteFloatOrRelativePercentage {
    AbsoluteFloat(Float),
    RelativePercentage(Percentage),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Url(pub String);

pub(crate) type IntegerList = Vec<Integer>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FontWeight {
    Normal,
    Bold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FontStyle {
    Normal,
    Italic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FontVariant {
    Normal,
    SmallCaps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextDecoration {
    None,
    Underline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextTransform {
    None,
    Uppercase,
    Lowercase,
    Capitalize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextPosition {
    Line,
    Center,
}
