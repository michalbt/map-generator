use map_data::{KeyedMapping, RelationRoleKey, TagKey};

use crate::types::{
    declaration::Declaration,
    selector::{BasicSelector, SelectorAlternatives, SelectorChain},
    stylesheet::{Rule, Stylesheet},
    tag_or_role_test::{RawRelationRole, RawTagKey, RoleTest, TagTest},
};

#[derive(Debug, Default)]
pub struct KeyedMappings {
    pub tag_mapping: KeyedMapping<TagKey>,
    pub relation_role_mapping: KeyedMapping<RelationRoleKey>,
}

impl KeyedMappings {
    pub fn new() -> Self {
        Default::default()
    }
}

pub(crate) trait MapKeyedValues {
    type Output;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output;
}

impl MapKeyedValues for RawTagKey {
    type Output = TagKey;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        mappings.tag_mapping.get_or_insert(&self.0)
    }
}

impl MapKeyedValues for RawRelationRole {
    type Output = RelationRoleKey;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        mappings.relation_role_mapping.get_or_insert(&self.0)
    }
}

impl MapKeyedValues for TagTest<RawTagKey> {
    type Output = TagTest<TagKey>;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        Self::Output {
            tag_key: self.tag_key.map_keyed_values(mappings),
            operation: self.operation,
        }
    }
}

impl MapKeyedValues for RoleTest<RawRelationRole> {
    type Output = RoleTest<RelationRoleKey>;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        match self {
            Self::Set => Self::Output::Set,
            Self::NotSet => Self::Output::NotSet,
            Self::Equal(role) => Self::Output::Equal(role.map_keyed_values(mappings)),
            Self::NotEqual(role) => Self::Output::NotEqual(role.map_keyed_values(mappings)),
        }
    }
}

impl MapKeyedValues for BasicSelector<RawTagKey, RawRelationRole> {
    type Output = BasicSelector<TagKey, RelationRoleKey>;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        Self::Output::new(
            self.object_type,
            self.tests
                .into_iter()
                .map(|t| t.map_keyed_values(mappings))
                .collect(),
            self.role_tests
                .into_iter()
                .map(|t| t.map_keyed_values(mappings))
                .collect(),
        )
    }
}

impl MapKeyedValues for SelectorChain<RawTagKey, RawRelationRole> {
    type Output = SelectorChain<TagKey, RelationRoleKey>;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        Self::Output::new(
            self.chain
                .into_iter()
                .map(|s| s.map_keyed_values(mappings))
                .collect(),
        )
    }
}

impl MapKeyedValues for SelectorAlternatives<RawTagKey, RawRelationRole> {
    type Output = SelectorAlternatives<TagKey, RelationRoleKey>;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        Self::Output::new(
            self.alternatives
                .into_iter()
                .map(|s| s.map_keyed_values(mappings))
                .collect(),
        )
    }
}

impl MapKeyedValues for Declaration<RawTagKey> {
    type Output = Declaration<TagKey>;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        self.map_tag_key(|t| t.map_keyed_values(mappings))
    }
}

impl MapKeyedValues for Rule<RawTagKey, RawRelationRole> {
    type Output = Rule<TagKey, RelationRoleKey>;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        Rule {
            selector: self.selector.map_keyed_values(mappings),
            declarations: self
                .declarations
                .into_iter()
                .map(|d| d.map_keyed_values(mappings))
                .collect(),
        }
    }
}

impl MapKeyedValues for Stylesheet<RawTagKey, RawRelationRole> {
    type Output = Stylesheet<TagKey, RelationRoleKey>;

    fn map_keyed_values(self, mappings: &mut KeyedMappings) -> Self::Output {
        Stylesheet {
            rules: self
                .rules
                .into_iter()
                .map(|r| r.map_keyed_values(mappings))
                .collect(),
        }
    }
}
