use nom::{
    Parser,
    character::complete::char,
    combinator::{cut, peek},
    multi::separated_list0,
    sequence::{delimited, preceded},
};

use crate::{
    error::MapCssErrorKind,
    parser::{
        MapCssParser,
        parse::{Parse, WithError},
        primitive::ident,
        whitespace::whitespace0,
    },
    types::{
        declaration::Declaration,
        selector::SelectorAlternatives,
        stylesheet::{Rule, Stylesheet},
        tag_or_role_test::{RawRelationRole, RawTagKey},
    },
};

impl Parse for Rule<RawTagKey, RawRelationRole> {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        (
            SelectorAlternatives::parse(),
            delimited(
                (
                    whitespace0,
                    char('{').with_error(MapCssErrorKind::DeclarationBlockExpected),
                    whitespace0,
                ),
                cut(separated_list0(
                    whitespace0,
                    preceded(peek(ident), cut(Declaration::parse())),
                )),
                (
                    whitespace0,
                    cut(char('}').with_error(MapCssErrorKind::UnclosedDeclarationBlock)),
                ),
            ),
        )
            .map(|(selector, declarations)| Self {
                selector,
                declarations,
            })
    }
}

impl Parse for Stylesheet<RawTagKey, RawRelationRole> {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        delimited(
            whitespace0,
            separated_list0(whitespace0, Rule::parse()),
            whitespace0,
        )
        .map(|rules| Self { rules })
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        parser::test_helpers::*,
        types::{
            property_value::Color,
            selector::{BasicSelector, ObjectType, SelectorChain},
            tag_or_role_test::{TagStringValue, TagTest, TagTestOperation, TagValue},
        },
    };

    use super::*;

    #[test]
    fn rule_parsing() {
        expect_ok(
            Rule::parse(),
            "node { z-index: 4; text: name; }",
            Rule {
                selector: SelectorAlternatives::new(vec![SelectorChain::new(vec![
                    BasicSelector::new(ObjectType::Node, vec![], vec![]),
                ])]),
                declarations: vec![
                    Declaration::ZIndex(4),
                    Declaration::Text(RawTagKey("name".into())),
                ],
            },
        );
        expect_ok(
            Rule::parse(),
            "node, way [key=value] {}",
            Rule {
                selector: SelectorAlternatives::new(vec![
                    SelectorChain::new(vec![BasicSelector::new(ObjectType::Node, vec![], vec![])]),
                    SelectorChain::new(vec![BasicSelector::new(
                        ObjectType::Way,
                        vec![TagTest {
                            tag_key: RawTagKey("key".into()),
                            operation: TagTestOperation::Equal(TagValue::String(TagStringValue(
                                "value".into(),
                            ))),
                        }],
                        vec![],
                    )]),
                ]),
                declarations: vec![],
            },
        );
        expect_error(
            Rule::parse(),
            "* { width: 5 }",
            MapCssErrorKind::SemicolonExpected,
        );
        expect_error(
            Rule::parse(),
            "node [key=] {}",
            MapCssErrorKind::TagValueExpected,
        );
        expect_error(
            Rule::parse(),
            "node",
            MapCssErrorKind::DeclarationBlockExpected,
        );
        expect_error(
            Rule::parse(),
            "node {",
            MapCssErrorKind::UnclosedDeclarationBlock,
        );
        expect_remaining(Rule::parse(), "node {} way {}", " way {}");
    }

    #[test]
    fn stylesheet_parsing() {
        expect_ok(Stylesheet::parse(), "", Stylesheet { rules: vec![] });
        expect_ok(
            Stylesheet::parse(),
            "node { color: red; } way { color: blue; }",
            Stylesheet {
                rules: vec![
                    Rule {
                        selector: SelectorAlternatives::new(vec![SelectorChain::new(vec![
                            BasicSelector::new(ObjectType::Node, vec![], vec![]),
                        ])]),
                        declarations: vec![Declaration::Color(Color::from_rgb(255, 0, 0))],
                    },
                    Rule {
                        selector: SelectorAlternatives::new(vec![SelectorChain::new(vec![
                            BasicSelector::new(ObjectType::Way, vec![], vec![]),
                        ])]),
                        declarations: vec![Declaration::Color(Color::from_rgb(0, 0, 255))],
                    },
                ],
            },
        );
        expect_remaining(Stylesheet::parse(), "node {} {}", "{}");
        expect_error(
            Stylesheet::parse(),
            "node {opacity}",
            MapCssErrorKind::ColonExpected,
        );
        expect_error(
            Stylesheet::parse(),
            "node { icon-width: 3; way { fill-color: #abcdef; }",
            MapCssErrorKind::UnsupportedPropertyName,
        );
    }
}
