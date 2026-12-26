use std::{collections::HashMap, fmt::Debug};

pub trait KeyedMappingKey: Debug + Copy {
    fn from_raw(raw: usize) -> Self;
    fn into_raw(self) -> usize;
}

#[derive(Debug)]
pub struct KeyedMapping<K: KeyedMappingKey> {
    pub(crate) forward: Vec<String>,
    pub(crate) reverse: HashMap<String, K>,
}

// Remove the $order argument and use {index()} after RFC 3086 is stabilized
// https://github.com/rust-lang/rust/issues/83527
macro_rules! use_keyed_mapping_with_well_known_keys {
    ($visibility:vis $key_type:ident, $(($order:literal, $key_str:literal, $const_ident:ident)),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $visibility struct $key_type(usize);

        impl $key_type {
            $(
                pub const $const_ident: $key_type = $key_type($order);
            )*
        }

        impl $crate::keyed_mapping::KeyedMappingKey for $key_type {
            fn from_raw(raw: usize) -> Self {
                $key_type(raw)
            }

            fn into_raw(self) -> usize {
                self.0
            }
        }

        impl $crate::keyed_mapping::KeyedMapping<$key_type> {
            pub fn new() -> Self {
                let mut forward = Vec::new();
                let mut reverse = HashMap::new();
                $({
                    assert_eq!($order, forward.len());
                    forward.push($key_str.to_string());
                    reverse.insert($key_str.to_string(), $key_type($order));
                })*
                Self { forward, reverse }
            }
        }

        impl Default for $crate::keyed_mapping::KeyedMapping<$key_type> {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

pub(crate) use use_keyed_mapping_with_well_known_keys;

use crate::{RelationRoleKey, TagKey};

impl<K: KeyedMappingKey> KeyedMapping<K> {
    pub fn get_or_insert(&mut self, tag: &str) -> K {
        match self.reverse.get(tag) {
            Some(&tag_key) => tag_key,
            None => {
                let tag_key = K::from_raw(self.forward.len());
                self.forward.push(tag.to_string());
                self.reverse.insert(tag.to_string(), tag_key);
                tag_key
            }
        }
    }

    pub fn get_key(&self, tag: &str) -> Option<K> {
        self.reverse.get(tag).copied()
    }

    pub fn get_string(&self, key: K) -> &str {
        &self.forward[key.into_raw()]
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    use_keyed_mapping_with_well_known_keys!(TestingKey, (0, "zero", KEY_ZERO), (1, "one", KEY_ONE),);

    #[test]
    fn keyed_mapping_operations() {
        let mut mapping = KeyedMapping::<TestingKey>::default();
        assert_eq!(mapping.get_key("zero"), Some(TestingKey::KEY_ZERO));
        assert_eq!(mapping.get_key("one"), Some(TestingKey::KEY_ONE));
        assert_eq!(mapping.get_key("two"), None);
        assert_eq!(mapping.get_string(TestingKey::KEY_ZERO), "zero");
        assert_eq!(mapping.get_string(TestingKey::KEY_ONE), "one");

        let key2 = mapping.get_or_insert("two");
        assert_eq!(key2.0, 2);
        assert_eq!(mapping.get_key("two"), Some(key2));
        assert_eq!(mapping.get_string(key2), "two");
        assert_eq!(mapping.get_or_insert("two"), key2);

        assert_eq!(mapping.get_or_insert("zero"), TestingKey::KEY_ZERO);
    }
}
