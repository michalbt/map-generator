use std::{collections::HashMap, fs::File, io::Read, path::Path};

use map_data::{
    GeodeticLocation, KeyedMappings, Location, Node, NodeKey, Object, ObjectKey, Relation,
    RelationKey, RelationMember, Span, Storage, Way, WayKey,
};
use osmio::{OSMObjBase, OSMObjectType, OSMReader, obj_types::StringOSMObj, xml::XMLReader};

use crate::osm_parse_error::OsmParseError;

fn add_tags<'a>(
    object: &mut impl Object,
    storage: &Storage,
    tags: impl Iterator<Item = (&'a str, &'a str)>,
) {
    for (key_str, value) in tags {
        if let Some(key) = storage.get_tag_key(key_str) {
            object.set_tag(key, value.to_owned());
        }
    }
}

fn insert_node(
    osm_node: &impl osmio::Node,
    storage: &mut Storage,
) -> Result<NodeKey, OsmParseError> {
    let node_id = osm_node.id();
    let (lat, lon) = osm_node
        .lat_lon()
        .ok_or(OsmParseError::NodeLatLonUnset { node_id })?;
    let geodetic_location = GeodeticLocation::new(lat.degrees(), lon.degrees())
        .map_err(|error| OsmParseError::LocationCreation { node_id, error })?;
    let location = Location::from_geodetic(geodetic_location, storage.span())
        .map_err(|error| OsmParseError::Projection { node_id, error })?;
    let mut node = Node::new(Some(osm_node.id()), location);
    add_tags(&mut node, storage, osm_node.tags());
    let node_key = storage.insert_node(node);
    Ok(node_key)
}

fn insert_way(osm_way: &impl osmio::Way, storage: &mut Storage) -> Result<WayKey, OsmParseError> {
    let way_id = osm_way.id();
    let mut way = Way::new(Some(way_id), vec![]);
    add_tags(&mut way, storage, osm_way.tags());
    let way_key = storage.insert_way(way);
    Ok(way_key)
}

fn insert_relation(
    osm_relation: &impl osmio::Relation,
    storage: &mut Storage,
) -> Result<RelationKey, OsmParseError> {
    let relation_id = osm_relation.id();
    let mut relation = Relation::new(Some(relation_id), vec![]);
    add_tags(&mut relation, storage, osm_relation.tags());
    let relation_key = storage.insert_relation(relation);
    Ok(relation_key)
}

fn add_way_nodes(
    osm_way: &impl osmio::Way,
    storage: &mut Storage,
    node_map: &HashMap<i64, NodeKey>,
    way_map: &HashMap<i64, WayKey>,
) -> Result<(), OsmParseError> {
    let way_id = osm_way.id();
    let way_key = *way_map
        .get(&way_id)
        .expect("all ways should have their record in way_map");
    for &node_id in osm_way.nodes() {
        let node_key = node_map
            .get(&node_id)
            .copied()
            .ok_or(OsmParseError::UnknownWayNode { way_id, node_id })?;
        storage.append_node_to_way(way_key, node_key);
    }
    Ok(())
}

fn add_relation_members(
    osm_relation: &impl osmio::Relation,
    storage: &mut Storage,
    node_map: &HashMap<i64, NodeKey>,
    way_map: &HashMap<i64, WayKey>,
    relation_map: &HashMap<i64, RelationKey>,
) -> Result<(), OsmParseError> {
    let relation_id = osm_relation.id();
    let relation_key = *relation_map
        .get(&relation_id)
        .expect("all relations should have their record in relation_map");
    for (member_type, member_id, role_str) in osm_relation.members() {
        let object_key: ObjectKey = match member_type {
            OSMObjectType::Node => ObjectKey::Node(node_map.get(&member_id).copied().ok_or(
                OsmParseError::UnknownRelationMemberNode {
                    relation_id,
                    member_node_id: member_id,
                },
            )?),
            OSMObjectType::Way => ObjectKey::Way(way_map.get(&member_id).copied().ok_or(
                OsmParseError::UnknownRelationMemberWay {
                    relation_id,
                    member_way_id: member_id,
                },
            )?),
            OSMObjectType::Relation => {
                ObjectKey::Relation(relation_map.get(&member_id).copied().ok_or(
                    OsmParseError::UnknownRelationMemberRelation {
                        relation_id,
                        member_relation_id: member_id,
                    },
                )?)
            }
        };
        let role = storage.get_relation_role_key(role_str);
        let member = RelationMember::new(object_key, role);
        storage.append_member_to_relation(relation_key, member);
    }

    Ok(())
}

fn parse_objects(
    file_reader: impl Read + Clone,
    map_span: Span,
    keyed_mappings: KeyedMappings,
) -> Result<Storage, OsmParseError> {
    let mut storage = Storage::new(
        map_span,
        keyed_mappings.tag_mapping,
        keyed_mappings.relation_role_mapping,
    );

    // First, insert objects without nodes in ways / members in relations
    let mut reader = XMLReader::new(file_reader.clone());
    let mut node_map = HashMap::new();
    let mut way_map = HashMap::new();
    let mut relation_map = HashMap::new();
    for object in reader.objects() {
        match object {
            StringOSMObj::Node(node) => {
                let node_key = insert_node(&node, &mut storage)?;
                let insert_result = node_map.insert(node.id(), node_key);
                if insert_result.is_some() {
                    return Err(OsmParseError::DuplicateNodeId(node.id()));
                }
            }
            StringOSMObj::Way(way) => {
                let way_key = insert_way(&way, &mut storage)?;
                let insert_result = way_map.insert(way.id(), way_key);
                if insert_result.is_some() {
                    return Err(OsmParseError::DuplicateWayId(way.id()));
                }
            }
            StringOSMObj::Relation(relation) => {
                let relation_key = insert_relation(&relation, &mut storage)?;
                let insert_result = relation_map.insert(relation.id(), relation_key);
                if insert_result.is_some() {
                    return Err(OsmParseError::DuplicateRelationId(relation.id()));
                }
            }
        }
    }

    // Then, iterate again and add nodes to ways and members to relations
    let mut reader = XMLReader::new(file_reader);
    for object in reader.objects() {
        match object {
            StringOSMObj::Node(_) => {}
            StringOSMObj::Way(way) => add_way_nodes(&way, &mut storage, &node_map, &way_map)?,
            StringOSMObj::Relation(relation) => {
                add_relation_members(&relation, &mut storage, &node_map, &way_map, &relation_map)?
            }
        }
    }

    Ok(storage)
}

pub fn parse_osm_xml_file(
    path: impl AsRef<Path>,
    map_span: Span,
    keyed_mappings: KeyedMappings,
) -> Result<Storage, OsmParseError> {
    let file_reader = File::open(path).map_err(OsmParseError::File)?;
    parse_objects(&file_reader, map_span, keyed_mappings)
}

#[cfg(test)]
mod tests {
    use map_data::{KeyedMapping, RelationRoleKey, TagKey};

    use super::*;

    #[test]
    fn wiki_example() {
        let xml: &[u8] = include_bytes!("test_examples/wiki.xml");
        let span = Span::new(
            GeodeticLocation::new(54.0889580, 12.2487570).unwrap(),
            GeodeticLocation::new(54.0913900, 12.2524800).unwrap(),
            "+proj=utm +zone=33",
        )
        .unwrap();
        let mut tag_mapping = KeyedMapping::<TagKey>::new();
        let name_tag = tag_mapping.get_or_insert("name");
        let network_tag = tag_mapping.get_or_insert("network");
        tag_mapping.get_or_insert("unused");
        let mut relation_role_mapping = KeyedMapping::<RelationRoleKey>::new();
        let some_role_key = relation_role_mapping.get_or_insert("some_role");
        let keyed_mappings = KeyedMappings {
            tag_mapping,
            relation_role_mapping,
        };
        let storage = parse_objects(xml, span, keyed_mappings).unwrap();

        let nodes = storage.iter_nodes().collect::<Vec<_>>();
        assert_eq!(nodes.len(), 4);
        let traffic_sign = nodes
            .iter()
            .find(|n| n.1.osm_id() == Some(1831881213))
            .unwrap()
            .1;
        assert_eq!(traffic_sign.get_tag(name_tag), Some("Neu Broderstorf"));
        let node0_key = nodes
            .iter()
            .find(|n| n.1.osm_id() == Some(298884269))
            .unwrap()
            .0;
        let node1_key = nodes
            .iter()
            .find(|n| n.1.osm_id() == Some(261728686))
            .unwrap()
            .0;

        let ways = storage.iter_ways().collect::<Vec<_>>();
        assert_eq!(ways.len(), 1);
        let (way_key, way) = ways[0];
        assert_eq!(way.nodes().len(), 2);
        assert_eq!(way.nodes()[0], node0_key);
        assert_eq!(way.nodes()[1], node1_key);
        assert_eq!(way.tags().len(), 2);
        assert_eq!(way.get_tag(TagKey::HIGHWAY_KEY), Some("unclassified"));
        assert_eq!(way.get_tag(name_tag), Some("Pastower Straße"));

        let relations = storage.iter_relations().collect::<Vec<_>>();
        assert_eq!(relations.len(), 1);
        let (relation_key, relation) = relations[0];
        assert_eq!(relation.members().len(), 3);
        assert_eq!(
            relation.members()[0],
            RelationMember::new(way_key, Some(some_role_key))
        );
        assert_eq!(
            relation.members()[1],
            RelationMember::new(relation_key, None)
        );
        assert_eq!(
            relation.members()[2],
            RelationMember::new(node0_key, Some(RelationRoleKey::EMPTY_ROLE_KEY))
        );
        assert_eq!(relation.tags().len(), 3);
        assert_eq!(relation.get_tag(name_tag), Some("Küstenbus Linie 123"));
        assert_eq!(relation.get_tag(network_tag), Some("VVW"));
        assert_eq!(relation.get_tag(TagKey::TYPE_KEY), Some("route"));
    }
}
