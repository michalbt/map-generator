use map_data::{KeyedMappings, RelationRoleKey, TagKey};
use nom::{Finish, Parser, combinator::all_consuming};
use nom_locate::LocatedSpan;

use crate::{
    error::MapCssError,
    map_keyed_values::MapKeyedValues,
    parser::parse::{Input, Parse},
    types::stylesheet::Stylesheet,
};

pub fn parse_mapcss_stylesheet(
    stylesheet_content: &str,
) -> Result<(Stylesheet<TagKey, RelationRoleKey>, KeyedMappings), MapCssError<Input<'_>>> {
    let (_, raw_stylesheet) = all_consuming(Stylesheet::parse())
        .parse(LocatedSpan::new(stylesheet_content))
        .finish()?;
    let mut mappings = KeyedMappings::new();
    let stylesheet = raw_stylesheet.map_keyed_values(&mut mappings);
    Ok((stylesheet, mappings))
}
