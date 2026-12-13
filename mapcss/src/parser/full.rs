use map_data::{RelationRoleKey, TagKey};
use nom::{Finish, Parser, combinator::all_consuming};

use crate::{
    error::MapCssError,
    map_keyed_values::{KeyedMappings, MapKeyedValues},
    parser::parse::Parse,
    types::stylesheet::Stylesheet,
};

// TODO: error type should be something more human-readable at this level? Use nom-locate?
pub fn parse_mapcss_stylesheet(
    stylesheet_content: &str,
) -> Result<(Stylesheet<TagKey, RelationRoleKey>, KeyedMappings), MapCssError<&str>> {
    let (_, raw_stylesheet) = all_consuming(Stylesheet::parse())
        .parse(stylesheet_content)
        .finish()?;
    let mut mappings = KeyedMappings::new();
    let stylesheet = raw_stylesheet.map_keyed_values(&mut mappings);
    Ok((stylesheet, mappings))
}
