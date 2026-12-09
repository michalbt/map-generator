use map_data::{ObjectKey, RelationRoleKey, Storage, TagKey};

use crate::types::tag_or_role_test::{RoleTest, TagTest};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SelectorAlternatives<TTagKey, TRelationRole> {
    pub alternatives: Vec<SelectorChain<TTagKey, TRelationRole>>,
}

impl<TTagKey, TRelationRole> SelectorAlternatives<TTagKey, TRelationRole> {
    pub fn new(alternatives: Vec<SelectorChain<TTagKey, TRelationRole>>) -> Self {
        Self { alternatives }
    }
}

impl SelectorAlternatives<TagKey, RelationRoleKey> {
    pub fn matches(&self, key: ObjectKey, storage: &Storage) -> bool {
        self.alternatives
            .iter()
            .any(|chain| chain.matches(key, storage))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SelectorChain<TTagKey, TRelationRole> {
    pub chain: Vec<BasicSelector<TTagKey, TRelationRole>>,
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
    pub object_type: ObjectType,
    pub tests: Vec<TagTest<TTagKey>>,
    pub role_tests: Vec<RoleTest<TRelationRole>>,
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
