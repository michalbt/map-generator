use std::{collections::HashMap, str::FromStr};

use map_data::{ObjectKey, RelationRoleKey, Storage, TagKey};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SelectorAlternatives<TTagKey, TRelationRole> {
    alternatives: Vec<SelectorChain<TTagKey, TRelationRole>>,
}

impl<TTagKey, TRelationRole> SelectorAlternatives<TTagKey, TRelationRole> {
    pub fn new(alternatives: Vec<SelectorChain<TTagKey, TRelationRole>>) -> Self {
        Self { alternatives }
    }
}

impl SelectorAlternatives<TagKey, RelationRoleKey> {
    fn matches(&self, key: ObjectKey, storage: &Storage) -> bool {
        self.alternatives
            .iter()
            .any(|chain| chain.matches(key, storage))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SelectorChain<TTagKey, TRelationRole> {
    chain: Vec<BasicSelector<TTagKey, TRelationRole>>,
}

impl<TTagKey, TRelationRole> SelectorChain<TTagKey, TRelationRole> {
    pub fn new(chain: Vec<BasicSelector<TTagKey, TRelationRole>>) -> Self {
        Self { chain }
    }
}

impl SelectorChain<TagKey, RelationRoleKey> {
    fn relation_role_matches(
        role_tests: &[RoleTest<RelationRoleKey>],
        parent_key: ObjectKey,
        child_key: ObjectKey,
        storage: &Storage,
    ) -> bool {
        if role_tests.is_empty() {
            true
        } else if let ObjectKey::Relation(relation_key) = parent_key {
            let relation_role = storage[relation_key]
                .members()
                .iter()
                .find(|m| m.object == child_key)
                .expect("child must be contained in parent")
                .role;
            role_tests.iter().all(|t| t.matches(relation_role))
        } else {
            // Not in a relation => all role tests fail
            false
        }
    }

    fn selector_subchain_matches(
        selector: &BasicSelector<TagKey, RelationRoleKey>,
        parent_subchain: &[BasicSelector<TagKey, RelationRoleKey>],
        child_role_tests: Option<(ObjectKey, &[RoleTest<RelationRoleKey>])>,
        key: ObjectKey,
        storage: &Storage,
    ) -> bool {
        selector.matches(key, storage)
            && child_role_tests.is_none_or(|(child_key, role_tests)| {
                Self::relation_role_matches(role_tests, key, child_key, storage)
            })
            && if let Some((parent_selector, parent_subchain_rest)) = parent_subchain.split_last() {
                let mut parent_objects = storage[key]
                    .containing_relations()
                    .iter()
                    .map(|&k| ObjectKey::Relation(k))
                    .collect::<Vec<_>>();
                if let ObjectKey::Node(node_key) = key {
                    parent_objects.extend(
                        storage[node_key]
                            .containing_ways()
                            .iter()
                            .map(|&k| ObjectKey::Way(k)),
                    );
                }
                parent_objects.iter().any(|&parent_key| {
                    Self::selector_subchain_matches(
                        parent_selector,
                        parent_subchain_rest,
                        Some((key, &selector.role_tests)),
                        parent_key,
                        storage,
                    )
                })
            } else {
                true
            }
    }

    fn matches(&self, key: ObjectKey, storage: &Storage) -> bool {
        if let Some((last_selector, parent_subchain)) = self.chain.split_last() {
            Self::selector_subchain_matches(last_selector, parent_subchain, None, key, storage)
        } else {
            false
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BasicSelector<TTagKey, TRelationRole> {
    object_type: ObjectType,
    tests: Vec<TagTest<TTagKey>>,
    role_tests: Vec<RoleTest<TRelationRole>>,
}

impl<TTagKey, TRelationRole> BasicSelector<TTagKey, TRelationRole> {
    pub fn new(
        object_type: ObjectType,
        tests: Vec<TagTest<TTagKey>>,
        role_tests: Vec<RoleTest<TRelationRole>>,
    ) -> Self {
        Self {
            object_type,
            tests,
            role_tests,
        }
    }
}

impl BasicSelector<TagKey, RelationRoleKey> {
    fn matches(&self, key: ObjectKey, storage: &Storage) -> bool {
        self.object_type.matches(key, storage) && {
            let object_tags = storage[key].tags();
            self.tests.iter().all(|test| test.matches(object_tags))
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObjectType {
    Node,
    Way,
    Relation,
    Area,
    Line,
    Canvas,
    Any,
}

impl ObjectType {
    fn matches(&self, key: ObjectKey, storage: &Storage) -> bool {
        match (*self, key) {
            (Self::Node, ObjectKey::Node(_)) => true,
            (Self::Node, _) => false,
            (Self::Way, ObjectKey::Way(_)) => true,
            (Self::Way, _) => false,
            (Self::Relation, ObjectKey::Relation(_)) => true,
            (Self::Relation, _) => false,
            (Self::Area, ObjectKey::Way(way_key)) => storage[way_key].defines_area(),
            (Self::Area, ObjectKey::Relation(relation_key)) => storage[relation_key].defines_area(),
            (Self::Area, _) => false,
            (Self::Line, ObjectKey::Way(way_key)) => !storage[way_key].defines_area(),
            (Self::Line, _) => false,
            (Self::Canvas, _) => false,
            (Self::Any, _) => true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TagTest<TTagKey> {
    pub tag_key: TTagKey,
    pub operation: TagTestOperation,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TagTestOperation {
    Set,
    NotSet,
    Equal(TagValue),
    NotEqual(TagValue),
    LessThan(TagNumericValue),
    LessThanOrEqual(TagNumericValue),
    GreaterThan(TagNumericValue),
    GreaterThanOrEqual(TagNumericValue),
    Matches(Regex),
}

impl TagTest<TagKey> {
    fn matches(&self, object_tags: &HashMap<TagKey, String>) -> bool {
        match &self.operation {
            TagTestOperation::Set => object_tags.contains_key(&self.tag_key),
            TagTestOperation::NotSet => !object_tags.contains_key(&self.tag_key),
            TagTestOperation::Equal(tag_value) => object_tags
                .get(&self.tag_key)
                .is_some_and(|val| *tag_value == **val),
            TagTestOperation::NotEqual(tag_value) => object_tags
                .get(&self.tag_key)
                .is_some_and(|val| *tag_value != **val),
            TagTestOperation::LessThan(tag_value) => object_tags
                .get(&self.tag_key)
                .and_then(|s| s.parse::<TagNumericValue>().ok())
                .is_some_and(|val| val < *tag_value),
            TagTestOperation::LessThanOrEqual(tag_value) => object_tags
                .get(&self.tag_key)
                .and_then(|s| s.parse::<TagNumericValue>().ok())
                .is_some_and(|val| val <= *tag_value),
            TagTestOperation::GreaterThan(tag_value) => object_tags
                .get(&self.tag_key)
                .and_then(|s| s.parse::<TagNumericValue>().ok())
                .is_some_and(|val| val > *tag_value),
            TagTestOperation::GreaterThanOrEqual(tag_value) => object_tags
                .get(&self.tag_key)
                .and_then(|s| s.parse::<TagNumericValue>().ok())
                .is_some_and(|val| val >= *tag_value),
            TagTestOperation::Matches(regex) => object_tags
                .get(&self.tag_key)
                .is_some_and(|val| regex.is_full_match(val)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RawTagKey(pub String);

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum RoleTest<TRelationRole> {
    Set,
    NotSet,
    Equal(TRelationRole),
    NotEqual(TRelationRole),
}

impl RoleTest<RelationRoleKey> {
    fn matches(&self, role: Option<RelationRoleKey>) -> bool {
        const EMPTY_ROLE_KEY: RelationRoleKey = RelationRoleKey::EMPTY_ROLE_KEY;
        match self {
            Self::Set => role != Some(EMPTY_ROLE_KEY),
            Self::NotSet => role == Some(EMPTY_ROLE_KEY),
            Self::Equal(key) => role == Some(*key),
            Self::NotEqual(key) => role != Some(*key),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RawRelationRole(pub String);

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TagValue {
    Numeric(TagNumericValue),
    String(TagStringValue),
}

impl PartialEq<str> for TagValue {
    fn eq(&self, other: &str) -> bool {
        match self {
            TagValue::Numeric(numeric_value) => other
                .parse::<TagNumericValue>()
                .is_ok_and(|val| val == *numeric_value),
            TagValue::String(TagStringValue(string_value)) => *other == *string_value,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TagNumericValue {
    Integer(i32),
    Float(f32),
}

impl FromStr for TagNumericValue {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(integer) = s.parse::<i32>() {
            Ok(Self::Integer(integer))
        } else if let Ok(float) = s.parse::<f32>() {
            Ok(Self::Float(float))
        } else {
            Err(())
        }
    }
}

impl PartialOrd<Self> for TagNumericValue {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match (self, other) {
            (Self::Integer(left), Self::Integer(right)) => left.partial_cmp(right),
            (Self::Float(left), Self::Float(right)) => left.partial_cmp(right),
            (Self::Integer(left), Self::Float(right)) => {
                (*left as f64).partial_cmp(&(*right as f64))
            }
            (Self::Float(left), Self::Integer(right)) => {
                (*left as f64).partial_cmp(&(*right as f64))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TagStringValue(pub String);

#[derive(Clone, Debug)]
pub(crate) struct Regex(regex::Regex);

impl Regex {
    pub fn new(regex_string: &str) -> Result<Self, regex::Error> {
        regex::Regex::new(regex_string).map(Self)
    }

    pub fn is_full_match(&self, string: &str) -> bool {
        self.0.find(string).is_some_and(|m| m.len() == string.len())
    }
}

impl PartialEq for Regex {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_str() == other.0.as_str()
    }
}
