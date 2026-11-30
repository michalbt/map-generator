use map_data::{KeyedMapping, RelationRoleKey, TagKey};
use nom::{IResult, Parser};

use crate::error::{MapCssError, MapCssErrorKind};

pub(crate) type Input<'a> = &'a str;

pub(crate) type MapCssResult<'a, O> = IResult<Input<'a>, O, MapCssError<Input<'a>>>;

pub(crate) trait MapCssParser<'a, O>:
    Parser<Input<'a>, Output = O, Error = MapCssError<Input<'a>>>
{
}

impl<'a, O, T: Parser<Input<'a>, Output = O, Error = MapCssError<Input<'a>>>> MapCssParser<'a, O>
    for T
{
}

pub(crate) trait WithError<'a, O> {
    fn with_error(self, kind: MapCssErrorKind) -> impl MapCssParser<'a, O>;
}

impl<'a, O, T: MapCssParser<'a, O> + 'a> WithError<'a, O> for T {
    fn with_error(mut self, kind: MapCssErrorKind) -> impl MapCssParser<'a, O> {
        move |input| {
            self.parse(input).map_err(|err| {
                err.map(|e| MapCssError {
                    input: e.input,
                    kind: match e.kind {
                        MapCssErrorKind::Nom(_) => kind,
                        other => other,
                    },
                })
            })
        }
    }
}

pub(crate) trait Parse {
    fn parse<'a>() -> impl MapCssParser<'a, Self>
    where
        Self: Sized;
}

#[derive(Debug, Default)]
pub(crate) struct ParseContext {
    pub tag_mapping: KeyedMapping<TagKey>,
    pub relation_role_mapping: KeyedMapping<RelationRoleKey>,
}

impl ParseContext {
    pub fn new() -> Self {
        Default::default()
    }
}
