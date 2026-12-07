use std::{collections::HashMap, str::FromStr};

use map_data::{RelationRoleKey, TagKey};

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
    pub fn matches(&self, object_tags: &HashMap<TagKey, String>) -> bool {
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
    pub fn matches(&self, role: Option<RelationRoleKey>) -> bool {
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
