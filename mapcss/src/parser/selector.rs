use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag_no_case,
    character::complete::char,
    combinator::value,
    multi::{many0, separated_list1},
    sequence::preceded,
};

use crate::{
    error::MapCssErrorKind,
    parser::{
        combinator::comma_separated1,
        parse::{MapCssParser, Parse, WithError},
        tag_or_role_test::TagOrRoleTest,
        whitespace::{whitespace0, whitespace1},
    },
    types::{
        selector::{BasicSelector, ObjectType, SelectorAlternatives, SelectorChain},
        tag_or_role_test::{RawRelationRole, RawTagKey},
    },
};

impl Parse for ObjectType {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            value(ObjectType::Node, tag_no_case("node")),
            value(ObjectType::Way, tag_no_case("way")),
            value(ObjectType::Relation, tag_no_case("relation")),
            value(ObjectType::Area, tag_no_case("area")),
            value(ObjectType::Line, tag_no_case("line")),
            value(ObjectType::Canvas, tag_no_case("canvas")),
            value(ObjectType::Any, char('*')),
        ))
        .with_error(MapCssErrorKind::ObjectTypeExpected)
    }
}

impl Parse for BasicSelector<RawTagKey, RawRelationRole> {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        (
            ObjectType::parse(),
            many0(preceded(whitespace0, TagOrRoleTest::parse())),
        )
            .map(|(object_type, tests)| {
                let mut tag_tests = vec![];
                let mut role_tests = vec![];
                for test in tests {
                    match test {
                        TagOrRoleTest::TagTest(tag_test) => tag_tests.push(tag_test),
                        TagOrRoleTest::RoleTest(role_test) => role_tests.push(role_test),
                    }
                }
                BasicSelector::new(object_type, tag_tests, role_tests)
            })
    }
}

impl Parse for SelectorChain<RawTagKey, RawRelationRole> {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        separated_list1(whitespace1, BasicSelector::parse()).map(SelectorChain::new)
    }
}

impl Parse for SelectorAlternatives<RawTagKey, RawRelationRole> {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        comma_separated1(SelectorChain::parse(), SelectorChain::parse())
            .map(SelectorAlternatives::new)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        parser::test_helpers::*,
        types::tag_or_role_test::{RoleTest, TagStringValue, TagTest, TagTestOperation, TagValue},
    };

    use super::*;

    #[test]
    fn object_type_parsing() {
        expect_ok(ObjectType::parse(), "node", ObjectType::Node);
        expect_ok(ObjectType::parse(), "Way", ObjectType::Way);
        expect_ok(ObjectType::parse(), "RELATION", ObjectType::Relation);
        expect_ok(ObjectType::parse(), "aReA", ObjectType::Area);
        expect_ok(ObjectType::parse(), "line", ObjectType::Line);
        expect_ok(ObjectType::parse(), "canvas", ObjectType::Canvas);
        expect_ok(ObjectType::parse(), "*", ObjectType::Any);
        expect_error(
            ObjectType::parse(),
            "something",
            MapCssErrorKind::ObjectTypeExpected,
        );
        expect_error(ObjectType::parse(), "", MapCssErrorKind::ObjectTypeExpected);
    }

    #[test]
    fn basic_selector_parsing() {
        expect_ok(
            BasicSelector::parse(),
            "node",
            BasicSelector::new(ObjectType::Node, vec![], vec![]),
        );
        expect_ok(
            BasicSelector::parse(),
            "node [key=value]",
            BasicSelector::new(
                ObjectType::Node,
                vec![TagTest {
                    tag_key: RawTagKey("key".into()),
                    operation: TagTestOperation::Equal(TagValue::String(TagStringValue(
                        "value".into(),
                    ))),
                }],
                vec![],
            ),
        );
        expect_ok(
            BasicSelector::parse(),
            "*[key=value][role=someRole]",
            BasicSelector::new(
                ObjectType::Any,
                vec![TagTest {
                    tag_key: RawTagKey("key".into()),
                    operation: TagTestOperation::Equal(TagValue::String(TagStringValue(
                        "value".into(),
                    ))),
                }],
                vec![RoleTest::Equal(RawRelationRole("someRole".into()))],
            ),
        );
        expect_ok(
            BasicSelector::parse(),
            "node[k1][k2][k3]",
            BasicSelector::new(
                ObjectType::Node,
                vec![
                    TagTest {
                        tag_key: RawTagKey("k1".into()),
                        operation: TagTestOperation::Set,
                    },
                    TagTest {
                        tag_key: RawTagKey("k2".into()),
                        operation: TagTestOperation::Set,
                    },
                    TagTest {
                        tag_key: RawTagKey("k3".into()),
                        operation: TagTestOperation::Set,
                    },
                ],
                vec![],
            ),
        );
        expect_error(
            BasicSelector::parse(),
            "[k1]",
            MapCssErrorKind::ObjectTypeExpected,
        );
        expect_error(
            BasicSelector::parse(),
            "node[something < invalid]",
            MapCssErrorKind::TagNumericValueExpected,
        );
        expect_remaining(BasicSelector::parse(), "way node", " node");
        expect_remaining(
            BasicSelector::parse(),
            "relation [tag] way [tag]",
            " way [tag]",
        );
        expect_remaining(BasicSelector::parse(), "area[k=v] {}", " {}");
    }

    #[test]
    fn selector_chain_parsing() {
        expect_ok(
            SelectorChain::parse(),
            "node",
            SelectorChain::new(vec![BasicSelector::new(ObjectType::Node, vec![], vec![])]),
        );
        expect_ok(
            SelectorChain::parse(),
            "way node [tag]",
            SelectorChain::new(vec![
                BasicSelector::new(ObjectType::Way, vec![], vec![]),
                BasicSelector::new(
                    ObjectType::Node,
                    vec![TagTest {
                        tag_key: RawTagKey("tag".into()),
                        operation: TagTestOperation::Set,
                    }],
                    vec![],
                ),
            ]),
        );
        expect_ok(
            SelectorChain::parse(),
            "relation[k1] way[k2][k3] node[k4]",
            SelectorChain::new(vec![
                BasicSelector::new(
                    ObjectType::Relation,
                    vec![TagTest {
                        tag_key: RawTagKey("k1".into()),
                        operation: TagTestOperation::Set,
                    }],
                    vec![],
                ),
                BasicSelector::new(
                    ObjectType::Way,
                    vec![
                        TagTest {
                            tag_key: RawTagKey("k2".into()),
                            operation: TagTestOperation::Set,
                        },
                        TagTest {
                            tag_key: RawTagKey("k3".into()),
                            operation: TagTestOperation::Set,
                        },
                    ],
                    vec![],
                ),
                BasicSelector::new(
                    ObjectType::Node,
                    vec![TagTest {
                        tag_key: RawTagKey("k4".into()),
                        operation: TagTestOperation::Set,
                    }],
                    vec![],
                ),
            ]),
        );
        expect_ok(
            SelectorChain::parse(),
            "*[k1] *",
            SelectorChain::new(vec![
                BasicSelector::new(
                    ObjectType::Any,
                    vec![TagTest {
                        tag_key: RawTagKey("k1".into()),
                        operation: TagTestOperation::Set,
                    }],
                    vec![],
                ),
                BasicSelector::new(ObjectType::Any, vec![], vec![]),
            ]),
        );
        expect_remaining(SelectorChain::parse(), "node something", " something");
    }

    #[test]
    fn selector_alternatives_parsing() {
        expect_ok(
            SelectorAlternatives::parse(),
            "node",
            SelectorAlternatives::new(vec![SelectorChain::new(vec![BasicSelector::new(
                ObjectType::Node,
                vec![],
                vec![],
            )])]),
        );
        expect_ok(
            SelectorAlternatives::parse(),
            "node, way",
            SelectorAlternatives::new(vec![
                SelectorChain::new(vec![BasicSelector::new(ObjectType::Node, vec![], vec![])]),
                SelectorChain::new(vec![BasicSelector::new(ObjectType::Way, vec![], vec![])]),
            ]),
        );
        expect_ok(
            SelectorAlternatives::parse(),
            "way[k1] node, way[k2], node",
            SelectorAlternatives::new(vec![
                SelectorChain::new(vec![
                    BasicSelector::new(
                        ObjectType::Way,
                        vec![TagTest {
                            tag_key: RawTagKey("k1".into()),
                            operation: TagTestOperation::Set,
                        }],
                        vec![],
                    ),
                    BasicSelector::new(ObjectType::Node, vec![], vec![]),
                ]),
                SelectorChain::new(vec![BasicSelector::new(
                    ObjectType::Way,
                    vec![TagTest {
                        tag_key: RawTagKey("k2".into()),
                        operation: TagTestOperation::Set,
                    }],
                    vec![],
                )]),
                SelectorChain::new(vec![BasicSelector::new(ObjectType::Node, vec![], vec![])]),
            ]),
        );
        expect_error(
            SelectorAlternatives::parse(),
            "something",
            MapCssErrorKind::ObjectTypeExpected,
        );
    }
}
