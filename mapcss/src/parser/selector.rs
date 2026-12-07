use nom::{
    Parser,
    branch::alt,
    bytes::complete::{tag, tag_no_case},
    character::complete::char,
    combinator::{cut, eof, fail, not, success, value},
    multi::{many0, separated_list1},
    sequence::{delimited, preceded},
};

use crate::{
    error::{MapCssError, MapCssErrorKind},
    parser::{
        combinator::comma_separated1,
        parse::{Input, Parse, WithError},
        primitive::{float, integer, regex, string_or_ident},
        whitespace::{whitespace0, whitespace1},
    },
    types::selector::{
        BasicSelector, ObjectType, RawRelationRole, RawTagKey, Regex, RoleTest,
        SelectorAlternatives, SelectorChain, TagNumericValue, TagStringValue, TagTest,
        TagTestOperation, TagValue,
    },
};

use super::parse::MapCssParser;

const ROLE_PSEUDO_TAG: &str = "role";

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

#[derive(Clone, Debug, PartialEq)]
enum TagKeyOrPseudoTag {
    TagKey(RawTagKey),
    Role,
}

impl Parse for TagKeyOrPseudoTag {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        string_or_ident
            .map(|s| {
                if s == ROLE_PSEUDO_TAG {
                    Self::Role
                } else {
                    Self::TagKey(RawTagKey(s))
                }
            })
            .with_error(MapCssErrorKind::TagKeyExpected)
    }
}

impl Parse for RawTagKey {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        TagKeyOrPseudoTag::parse().map_res(|t| match t {
            TagKeyOrPseudoTag::TagKey(tag_key) => Ok(tag_key),
            TagKeyOrPseudoTag::Role => Err(MapCssErrorKind::InvalidPseudoTagUsage),
        })
    }
}

impl Parse for TagNumericValue {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((integer.map(Self::Integer), float.map(Self::Float)))
            .with_error(MapCssErrorKind::TagNumericValueExpected)
    }
}

impl Parse for TagStringValue {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        string_or_ident
            .map(Self)
            .with_error(MapCssErrorKind::TagStringValueExpected)
    }
}

impl Parse for TagValue {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        alt((
            TagNumericValue::parse().map(Self::Numeric),
            TagStringValue::parse().map(Self::String),
            fail().with_error(MapCssErrorKind::TagValueExpected),
        ))
    }
}

impl Parse for Regex {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        regex
            .map_res(|s| Regex::new(&s))
            .with_error(MapCssErrorKind::RegexExpected)
    }
}

impl Parse for RawRelationRole {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        string_or_ident
            .map(Self)
            .with_error(MapCssErrorKind::RelationRoleExpected)
    }
}

#[derive(Clone, Debug, PartialEq)]
enum TagOrRoleTest {
    TagTest(TagTest<RawTagKey>),
    RoleTest(RoleTest<RawRelationRole>),
}

fn operator<'a>(symbols: &str) -> impl MapCssParser<'a, ()> {
    value((), (whitespace0, tag(symbols), whitespace0))
}

fn equal_operator<'a>() -> impl MapCssParser<'a, ()> {
    operator("=")
}

fn not_equal_operator<'a>() -> impl MapCssParser<'a, ()> {
    operator("!=")
}

fn less_than_operator<'a>() -> impl MapCssParser<'a, ()> {
    operator("<")
}

fn less_than_or_equal_operator<'a>() -> impl MapCssParser<'a, ()> {
    operator("<=")
}

fn greater_than_operator<'a>() -> impl MapCssParser<'a, ()> {
    operator(">")
}

fn greater_than_or_equal_operator<'a>() -> impl MapCssParser<'a, ()> {
    operator(">=")
}

fn matches_operator<'a>() -> impl MapCssParser<'a, ()> {
    operator("=~")
}

fn tests_starting_with_exclamation<'a>() -> impl MapCssParser<'a, TagOrRoleTest> {
    TagKeyOrPseudoTag::parse().map(|t| match t {
        TagKeyOrPseudoTag::Role => TagOrRoleTest::RoleTest(RoleTest::NotSet),
        TagKeyOrPseudoTag::TagKey(tag_key) => TagOrRoleTest::TagTest(TagTest {
            tag_key,
            operation: TagTestOperation::NotSet,
        }),
    })
}

fn tests_starting_with_role_pseudo_tag<'a>() -> impl MapCssParser<'a, RoleTest<RawRelationRole>> {
    alt((
        preceded(not_equal_operator(), cut(RawRelationRole::parse())).map(RoleTest::NotEqual),
        preceded(equal_operator(), cut(RawRelationRole::parse())).map(RoleTest::Equal),
        success(RoleTest::Set),
    ))
}

fn tests_starting_with_tag_key<'a>() -> impl MapCssParser<'a, TagTestOperation> {
    // Order is important: operators must come before their prefixes (e.g. "<=" before "<")
    alt((
        preceded(matches_operator(), cut(Regex::parse())).map(TagTestOperation::Matches),
        preceded(less_than_or_equal_operator(), cut(TagNumericValue::parse()))
            .map(TagTestOperation::LessThanOrEqual),
        preceded(
            greater_than_or_equal_operator(),
            cut(TagNumericValue::parse()),
        )
        .map(TagTestOperation::GreaterThanOrEqual),
        preceded(not_equal_operator(), cut(TagValue::parse())).map(TagTestOperation::NotEqual),
        preceded(less_than_operator(), cut(TagNumericValue::parse()))
            .map(TagTestOperation::LessThan),
        preceded(greater_than_operator(), cut(TagNumericValue::parse()))
            .map(TagTestOperation::GreaterThan),
        preceded(equal_operator(), cut(TagValue::parse())).map(TagTestOperation::Equal),
        success::<Input, _, MapCssError<_>>(TagTestOperation::Set),
    ))
}

fn tests_starting_with_any_key<'a>() -> impl MapCssParser<'a, TagOrRoleTest> {
    TagKeyOrPseudoTag::parse().flat_map(|t| {
        move |input| match &t {
            TagKeyOrPseudoTag::Role => cut(tests_starting_with_role_pseudo_tag())
                .map(TagOrRoleTest::RoleTest)
                .parse(input),
            TagKeyOrPseudoTag::TagKey(tag_key) => cut(tests_starting_with_tag_key())
                .map(|operation| {
                    TagOrRoleTest::TagTest(TagTest {
                        tag_key: tag_key.clone(),
                        operation,
                    })
                })
                .parse(input),
        }
    })
}

impl Parse for TagOrRoleTest {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        delimited(
            (char('['), whitespace0),
            cut(alt((
                preceded(char('!'), cut(tests_starting_with_exclamation())),
                tests_starting_with_any_key(),
                fail().with_error(MapCssErrorKind::TagKeyOrExclamationExpected),
            ))),
            (
                whitespace0,
                cut(not(eof).with_error(MapCssErrorKind::UnclosedTestBlock)),
                cut(char(']').with_error(MapCssErrorKind::InvalidTokenInsideTest)),
            ),
        )
        .with_error(MapCssErrorKind::TestBlockExpected)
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
        comma_separated1(SelectorChain::parse()).map(SelectorAlternatives::new)
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::test_helpers::*;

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
    fn tag_key_parsing() {
        expect_ok(
            TagKeyOrPseudoTag::parse(),
            "\"some key\"",
            TagKeyOrPseudoTag::TagKey(RawTagKey("some key".into())),
        );
        expect_ok(
            TagKeyOrPseudoTag::parse(),
            "\"123 + :#?\"",
            TagKeyOrPseudoTag::TagKey(RawTagKey("123 + :#?".into())),
        );
        expect_ok(
            TagKeyOrPseudoTag::parse(),
            "some_value",
            TagKeyOrPseudoTag::TagKey(RawTagKey("some_value".into())),
        );
        expect_ok(TagKeyOrPseudoTag::parse(), "role", TagKeyOrPseudoTag::Role);
        expect_remaining(TagKeyOrPseudoTag::parse(), "key=value", "=value");
        expect_error(
            TagKeyOrPseudoTag::parse(),
            "123",
            MapCssErrorKind::TagKeyExpected,
        );
    }

    #[test]
    fn tag_value_parsing() {
        expect_ok(
            TagValue::parse(),
            "\"some value\"",
            TagValue::String(TagStringValue("some value".into())),
        );
        expect_ok(
            TagValue::parse(),
            "some_value",
            TagValue::String(TagStringValue("some_value".into())),
        );
        expect_remaining(TagValue::parse(), "some value", " value");
        expect_ok(
            TagValue::parse(),
            "12.3",
            TagValue::Numeric(TagNumericValue::Float(12.3)),
        );
        expect_ok(
            TagValue::parse(),
            "8765",
            TagValue::Numeric(TagNumericValue::Integer(8765)),
        );
        expect_error(
            TagValue::parse(),
            "#ff0000",
            MapCssErrorKind::TagValueExpected,
        );
    }

    #[test]
    fn regex_parsing() {
        expect_ok(
            Regex::parse(),
            "/\\d{4}-\\d{2}-\\d{2}/",
            Regex::new("\\d{4}-\\d{2}-\\d{2}").unwrap(),
        );
        expect_error(Regex::parse(), "//", MapCssErrorKind::RegexExpected);
        expect_error(Regex::parse(), "\"abc\"", MapCssErrorKind::RegexExpected);
        expect_error(Regex::parse(), "abc", MapCssErrorKind::RegexExpected);
        expect_error(Regex::parse(), "/(/", MapCssErrorKind::InvalidRegex);
    }

    #[test]
    fn tag_or_role_test_parsing() {
        expect_ok(
            TagOrRoleTest::parse(),
            "[key=value]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("key".into()),
                operation: TagTestOperation::Equal(TagValue::String(TagStringValue(
                    "value".into(),
                ))),
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[\"key\"!=\"value\"]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("key".into()),
                operation: TagTestOperation::NotEqual(TagValue::String(TagStringValue(
                    "value".into(),
                ))),
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[ \"key\" < 3 ]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("key".into()),
                operation: TagTestOperation::LessThan(TagNumericValue::Integer(3)),
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[\"#key 123?\"<=2.7]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("#key 123?".into()),
                operation: TagTestOperation::LessThanOrEqual(TagNumericValue::Float(2.7)),
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[_key > -15]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("_key".into()),
                operation: TagTestOperation::GreaterThan(TagNumericValue::Integer(-15)),
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[KEY2 >= 4e-9]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("KEY2".into()),
                operation: TagTestOperation::GreaterThanOrEqual(TagNumericValue::Float(4e-9)),
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[key =~ /a+bc*/]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("key".into()),
                operation: TagTestOperation::Matches(Regex::new("a+bc*").unwrap()),
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[key]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("key".into()),
                operation: TagTestOperation::Set,
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[\"key\"]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("key".into()),
                operation: TagTestOperation::Set,
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[!key]",
            TagOrRoleTest::TagTest(TagTest {
                tag_key: RawTagKey("key".into()),
                operation: TagTestOperation::NotSet,
            }),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[role]",
            TagOrRoleTest::RoleTest(RoleTest::Set),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[!role]",
            TagOrRoleTest::RoleTest(RoleTest::NotSet),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[role='some role']",
            TagOrRoleTest::RoleTest(RoleTest::Equal(RawRelationRole("some role".into()))),
        );
        expect_ok(
            TagOrRoleTest::parse(),
            "[role!=r]",
            TagOrRoleTest::RoleTest(RoleTest::NotEqual(RawRelationRole("r".into()))),
        );
        expect_error(
            TagOrRoleTest::parse(),
            "something",
            MapCssErrorKind::TestBlockExpected,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[]",
            MapCssErrorKind::TagKeyOrExclamationExpected,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[key > value]",
            MapCssErrorKind::TagNumericValueExpected,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[key=]",
            MapCssErrorKind::TagValueExpected,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[!key=value]",
            MapCssErrorKind::InvalidTokenInsideTest,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[!=7]",
            MapCssErrorKind::TagKeyExpected,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[a==3]",
            MapCssErrorKind::TagValueExpected,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[a~=3]",
            MapCssErrorKind::InvalidTokenInsideTest,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[a=3",
            MapCssErrorKind::UnclosedTestBlock,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[key=value something]",
            MapCssErrorKind::InvalidTokenInsideTest,
        );
        expect_error(
            TagOrRoleTest::parse(),
            "[role>2]",
            MapCssErrorKind::InvalidTokenInsideTest,
        );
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
