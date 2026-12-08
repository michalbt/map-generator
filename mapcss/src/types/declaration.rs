use crate::{
    parser::{MapCssParser, Parse, typed_declaration},
    types::property_value::{
        AbsoluteFloatOrRelativePercentage, Color, Float, FontStyle, FontVariant, FontWeight,
        Integer, IntegerList, TextDecoration, TextPosition, TextTransform, Url,
    },
};

use nom::{Parser, branch::alt};

macro_rules! typed_declaration_properties {
    ($(($name:literal, $enum_key:ident, $type:ident)),* $(,)?) => {
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) enum Declaration<TTagKey> {
            $(
                $enum_key($type),
            )*
        }

        impl<TTagKey: Parse> Declaration<TTagKey> {
            pub fn get_inner_parser<'a>() -> impl MapCssParser<'a, Self> {
                alt([ // workaround because alt() only supports tuples up to a certain size
                    $(
                        (|input| typed_declaration($name, Declaration::$enum_key).parse(input)) as fn(_) -> _,
                    )*
                ])
            }
        }
    };
}

// Order is important: property names must come before their prefixes (e.g. "text-color" before "text")
typed_declaration_properties!(
    ("fill-color", FillColor, Color),
    ("fill-opacity", FillOpacity, Float),
    ("fill-image", FillImage, Url),
    ("z-index", ZIndex, Integer),
    ("width", Width, Float),
    ("color", Color, Color),
    ("opacity", Opacity, Float),
    ("dashes", Dashes, IntegerList),
    ("casing-width", CasingWidth, Float),
    ("casing-color", CasingColor, Color),
    ("casing-opacity", CasingOpacity, Float),
    ("casing-dashes", CasingDashes, IntegerList),
    ("icon-opacity", IconOpacity, Float),
    ("icon-image", IconImage, Url),
    ("icon-width", IconWidth, AbsoluteFloatOrRelativePercentage),
    ("icon-height", IconHeight, AbsoluteFloatOrRelativePercentage),
    ("font-size", FontSize, Integer),
    ("max-width", MaxWidth, Float),
    ("font-weight", FontWeight, FontWeight),
    ("font-style", FontStyle, FontStyle),
    ("font-variant", FontVariant, FontVariant),
    ("text-decoration", TextDecoration, TextDecoration),
    ("text-transform", TextTransform, TextTransform),
    ("text-color", TextColor, Color),
    ("text-opacity", TextOpacity, Float),
    ("text-position", TextPosition, TextPosition),
    ("text-offset", TextOffset, Float),
    ("text", Text, TTagKey),
);
