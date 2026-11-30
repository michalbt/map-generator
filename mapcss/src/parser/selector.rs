use nom::{
    Parser,
    branch::alt,
    bytes::complete::{tag, tag_no_case},
    character::complete::char,
    combinator::{success, value},
    multi::{many0, separated_list1},
    sequence::{delimited, preceded},
};

use crate::{
    error::{MapCssError, MapCssErrorKind},
    parser::{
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
        ))
        .with_error(MapCssErrorKind::TagValueExpected)
    }
}

impl Parse for Regex {
    fn parse<'a>() -> impl MapCssParser<'a, Self> {
        regex
            .map_res(|s| Regex::new(&s))
            .with_error(MapCssErrorKind::RegexExpected)
    }
}

/*fn parse_equal_operator(input: &mut Parser) -> Result<(), ()> {
    input.expect_delim('=').map_err(|_| ())
}

fn parse_not_equal_operator(input: &mut Parser) -> Result<(), ()> {
    input.expect_delim('!').map_err(|_| ())?;
    input.expect_delim('=').map_err(|_| ())
}

fn parse_less_than_operator(input: &mut Parser) -> Result<(), ()> {
    input.expect_delim('<').map_err(|_| ())
}

fn parse_less_than_or_equal_operator(input: &mut Parser) -> Result<(), ()> {
    input.expect_delim('<').map_err(|_| ())?;
    input.expect_delim('=').map_err(|_| ())
}

fn parse_greater_than_operator(input: &mut Parser) -> Result<(), ()> {
    input.expect_delim('>').map_err(|_| ())
}

fn parse_greater_than_or_equal_operator(input: &mut Parser) -> Result<(), ()> {
    input.expect_delim('>').map_err(|_| ())?;
    input.expect_delim('=').map_err(|_| ())
}

fn parse_matches_operator(input: &mut Parser) -> Result<(), ()> {
    input.expect_delim('=').map_err(|_| ())?;
    input.expect_delim('~').map_err(|_| ())
}*/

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
        preceded(not_equal_operator(), RawRelationRole::parse()).map(RoleTest::NotEqual),
        preceded(equal_operator(), RawRelationRole::parse()).map(RoleTest::Equal),
        success(RoleTest::Set),
    ))
    .with_error(MapCssErrorKind::InvalidTokenInsideRoleTest)
}

fn tests_starting_with_tag_key<'a>() -> impl MapCssParser<'a, TagTestOperation> {
    alt((
        preceded(matches_operator(), Regex::parse()).map(TagTestOperation::Matches),
        preceded(less_than_or_equal_operator(), TagNumericValue::parse())
            .map(TagTestOperation::LessThanOrEqual),
        preceded(greater_than_or_equal_operator(), TagNumericValue::parse())
            .map(TagTestOperation::GreaterThanOrEqual),
        preceded(not_equal_operator(), TagValue::parse()).map(TagTestOperation::NotEqual),
        preceded(less_than_operator(), TagNumericValue::parse()).map(TagTestOperation::LessThan),
        preceded(greater_than_operator(), TagNumericValue::parse())
            .map(TagTestOperation::GreaterThan),
        preceded(equal_operator(), TagValue::parse()).map(TagTestOperation::Equal),
        success::<Input, _, MapCssError<_>>(TagTestOperation::Set),
    ))
    .with_error(MapCssErrorKind::InvalidTokenInsideTagTest)
}

fn tests_starting_with_any_key<'a>() -> impl MapCssParser<'a, TagOrRoleTest> {
    TagKeyOrPseudoTag::parse().flat_map(|t| {
        move |input| match &t {
            TagKeyOrPseudoTag::Role => tests_starting_with_role_pseudo_tag()
                .map(TagOrRoleTest::RoleTest)
                .parse(input),
            TagKeyOrPseudoTag::TagKey(tag_key) => tests_starting_with_tag_key()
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
            alt((
                preceded(char('!'), tests_starting_with_exclamation()),
                tests_starting_with_any_key(),
            ))
            .with_error(MapCssErrorKind::TagKeyOrExclamationExpected),
            (whitespace0, char(']')),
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
        separated_list1(
            delimited(whitespace0, char(','), whitespace0),
            SelectorChain::parse(),
        )
        .map(SelectorAlternatives::new)
    }
}
/*
#[cfg(test)]
mod tests {
    use cssparser::{BasicParseErrorKind, Token};

    use crate::parser::test_helpers::*;

    use super::*;

    #[test]
    fn object_type_parsing() {
        parse_all_and_expect(ObjectType::parse, "node", ObjectType::Node);
        parse_all_and_expect(ObjectType::parse, "Way", ObjectType::Way);
        parse_all_and_expect(ObjectType::parse, "RELATION", ObjectType::Relation);
        parse_all_and_expect(ObjectType::parse, "aReA", ObjectType::Area);
        parse_all_and_expect(ObjectType::parse, "line", ObjectType::Line);
        parse_all_and_expect(ObjectType::parse, "canvas", ObjectType::Canvas);
        parse_all_and_expect(ObjectType::parse, "*", ObjectType::Any);
        parse_all_and_expect_error(
            ObjectType::parse,
            "something",
            MapCssErrorKind::ObjectTypeExpected,
        );
        parse_all_and_expect_error(ObjectType::parse, "", MapCssErrorKind::ObjectTypeExpected);
    }

    #[test]
    fn tag_key_parsing() {
        parse_all_and_expect(TagKey::parse, "\"some key\"", TagKey("some key".into()));
        parse_all_and_expect(TagKey::parse, "\"123 + :#?\"", TagKey("123 + :#?".into()));
        parse_all_and_expect(TagKey::parse, "some_value", TagKey("some_value".into()));
        parse_all_and_expect_remaining(TagKey::parse, "key=value", "=value");
        parse_all_and_expect_error(TagKey::parse, "123", MapCssErrorKind::TagKeyExpected);
    }

    #[test]
    fn tag_value_parsing() {
        parse_all_and_expect(
            TagValue::parse,
            "\"some value\"",
            TagValue::String(TagStringValue("some value".into())),
        );
        parse_all_and_expect(
            TagValue::parse,
            "some_value",
            TagValue::String(TagStringValue("some_value".into())),
        );
        parse_all_and_expect_remaining(TagValue::parse, "some value", " value");
        parse_all_and_expect(
            TagValue::parse,
            "12.3",
            TagValue::Numeric(TagNumericValue::Float(12.3)),
        );
        parse_all_and_expect(
            TagValue::parse,
            "8765",
            TagValue::Numeric(TagNumericValue::Integer(8765)),
        );
        parse_all_and_expect_error(TagValue::parse, "123a", MapCssErrorKind::TagValueExpected);
    }

    #[test]
    fn regex_parsing() {
        parse_all_and_expect(
            Regex::parse,
            "\"\\\\d{4}-\\\\d{2}-\\\\d{2}\"", // Double escaping: one for Rust, one for MapCSS
            Regex(regex::Regex::new("^\\d{4}-\\d{2}-\\d{2}$").unwrap()),
        );
        parse_all_and_expect_error(Regex::parse, "/abc/", MapCssErrorKind::RegexExpected);
        parse_all_and_expect_error(Regex::parse, "abc", MapCssErrorKind::RegexExpected);
        parse_all_and_expect_error(Regex::parse, "\"(\"", MapCssErrorKind::InvalidRegex);
    }

    #[test]
    fn test_parsing() {
        parse_all_and_expect(
            Test::parse,
            "[key=value]",
            Test::Equal(
                TagKey("key".into()),
                TagValue::String(TagStringValue("value".into())),
            ),
        );
        parse_all_and_expect(
            Test::parse,
            "[\"key\"!=\"value\"]",
            Test::NotEqual(
                TagKey("key".into()),
                TagValue::String(TagStringValue("value".into())),
            ),
        );
        parse_all_and_expect(
            Test::parse,
            "[ \"key\" < 3 ]",
            Test::LessThan(TagKey("key".into()), TagNumericValue::Integer(3)),
        );
        parse_all_and_expect(
            Test::parse,
            "[\"#key 123?\"<=2.7]",
            Test::LessThanOrEqual(TagKey("#key 123?".into()), TagNumericValue::Float(2.7)),
        );
        parse_all_and_expect(
            Test::parse,
            "[_key > -15]",
            Test::GreaterThan(TagKey("_key".into()), TagNumericValue::Integer(-15)),
        );
        parse_all_and_expect(
            Test::parse,
            "[KEY2 >= 4e-9]",
            Test::GreaterThanOrEqual(TagKey("KEY2".into()), TagNumericValue::Float(4e-9)),
        );
        parse_all_and_expect(
            Test::parse,
            "[key =~ \"a+bc*\"]",
            Test::Matches(
                TagKey("key".into()),
                Regex(regex::Regex::new("^a+bc*$").unwrap()),
            ),
        );
        parse_all_and_expect(Test::parse, "[key]", Test::Set(TagKey("key".into())));
        parse_all_and_expect(Test::parse, "[\"key\"]", Test::Set(TagKey("key".into())));
        parse_all_and_expect(Test::parse, "[!key]", Test::NotSet(TagKey("key".into())));
        parse_all_and_expect_error(Test::parse, "something", MapCssErrorKind::TestBlockExpected);
        parse_all_and_expect_error(
            Test::parse,
            "[]",
            MapCssErrorKind::TagKeyOrExclamationExpected,
        );
        parse_all_and_expect_error(
            Test::parse,
            "[key > value]",
            MapCssErrorKind::TagNumericValueExpected,
        );
        parse_all_and_expect_error(Test::parse, "[key=]", MapCssErrorKind::TagValueExpected);
        parse_all_and_expect_basic_error(
            Test::parse,
            "[!key=value]",
            BasicParseErrorKind::UnexpectedToken(Token::Delim('=')),
        );
        parse_all_and_expect_error(Test::parse, "[!=7]", MapCssErrorKind::TagKeyExpected);
        parse_all_and_expect_error(Test::parse, "[a==3]", MapCssErrorKind::TagValueExpected);
        parse_all_and_expect_error(
            Test::parse,
            "[a~=3]",
            MapCssErrorKind::InvalidTokenInsideTest,
        );
        parse_all_and_expect_basic_error(
            Test::parse,
            "[key=value something]",
            BasicParseErrorKind::UnexpectedToken(Token::Ident("something".into())),
        );
    }

    #[test]
    fn basic_selector_parsing() {
        parse_all_and_expect(
            BasicSelector::parse,
            "node",
            BasicSelector::new(ObjectType::Node, vec![]),
        );
        parse_all_and_expect(
            BasicSelector::parse,
            "node [key=value]",
            BasicSelector::new(
                ObjectType::Node,
                vec![Test::Equal(
                    TagKey("key".into()),
                    TagValue::String(TagStringValue("value".into())),
                )],
            ),
        );
        parse_all_and_expect(
            BasicSelector::parse,
            "*[key=value]",
            BasicSelector::new(
                ObjectType::Any,
                vec![Test::Equal(
                    TagKey("key".into()),
                    TagValue::String(TagStringValue("value".into())),
                )],
            ),
        );
        parse_all_and_expect(
            BasicSelector::parse,
            "node[k1][k2][k3]",
            BasicSelector::new(
                ObjectType::Node,
                vec![
                    Test::Set(TagKey("k1".into())),
                    Test::Set(TagKey("k2".into())),
                    Test::Set(TagKey("k3".into())),
                ],
            ),
        );
        parse_all_and_expect_error(
            BasicSelector::parse,
            "[k1]",
            MapCssErrorKind::ObjectTypeExpected,
        );
        parse_all_and_expect_error(
            BasicSelector::parse,
            "node[something < invalid]",
            MapCssErrorKind::TagNumericValueExpected,
        );
        parse_all_and_expect_remaining(BasicSelector::parse, "way node", " node");
        parse_all_and_expect_remaining(
            BasicSelector::parse,
            "relation [tag] way [tag]",
            " way [tag]",
        );
        parse_all_and_expect_remaining(BasicSelector::parse, "area[k=v] {}", " {}");
    }

    #[test]
    fn selector_chain_parsing() {
        parse_all_and_expect(
            SelectorChain::parse,
            "node",
            SelectorChain::new(vec![BasicSelector::new(ObjectType::Node, vec![])]),
        );
        parse_all_and_expect(
            SelectorChain::parse,
            "way node [tag]",
            SelectorChain::new(vec![
                BasicSelector::new(ObjectType::Way, vec![]),
                BasicSelector::new(ObjectType::Node, vec![Test::Set(TagKey("tag".into()))]),
            ]),
        );
        parse_all_and_expect(
            SelectorChain::parse,
            "relation[k1]way[k2][k3]node[k4]",
            SelectorChain::new(vec![
                BasicSelector::new(ObjectType::Relation, vec![Test::Set(TagKey("k1".into()))]),
                BasicSelector::new(
                    ObjectType::Way,
                    vec![
                        Test::Set(TagKey("k2".into())),
                        Test::Set(TagKey("k3".into())),
                    ],
                ),
                BasicSelector::new(ObjectType::Node, vec![Test::Set(TagKey("k4".into()))]),
            ]),
        );
        parse_all_and_expect(
            SelectorChain::parse,
            "*[k1]*",
            SelectorChain::new(vec![
                BasicSelector::new(ObjectType::Any, vec![Test::Set(TagKey("k1".into()))]),
                BasicSelector::new(ObjectType::Any, vec![]),
            ]),
        );
        parse_all_and_expect_error(
            SelectorChain::parse,
            "node something",
            MapCssErrorKind::ObjectTypeExpected,
        );
    }

    #[test]
    fn selector_alternatives_parsing() {
        parse_all_and_expect(
            SelectorAlternatives::parse,
            "node",
            SelectorAlternatives::new(vec![SelectorChain::new(vec![BasicSelector::new(
                ObjectType::Node,
                vec![],
            )])]),
        );
        parse_all_and_expect(
            SelectorAlternatives::parse,
            "node, way",
            SelectorAlternatives::new(vec![
                SelectorChain::new(vec![BasicSelector::new(ObjectType::Node, vec![])]),
                SelectorChain::new(vec![BasicSelector::new(ObjectType::Way, vec![])]),
            ]),
        );
        parse_all_and_expect(
            SelectorAlternatives::parse,
            "way[k1] node, way[k2], node",
            SelectorAlternatives::new(vec![
                SelectorChain::new(vec![
                    BasicSelector::new(ObjectType::Way, vec![Test::Set(TagKey("k1".into()))]),
                    BasicSelector::new(ObjectType::Node, vec![]),
                ]),
                SelectorChain::new(vec![BasicSelector::new(
                    ObjectType::Way,
                    vec![Test::Set(TagKey("k2".into()))],
                )]),
                SelectorChain::new(vec![BasicSelector::new(ObjectType::Node, vec![])]),
            ]),
        );
        parse_all_and_expect_error(
            SelectorAlternatives::parse,
            "something",
            MapCssErrorKind::ObjectTypeExpected,
        );
    }
}*/
