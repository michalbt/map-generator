use std::{collections::HashMap, path::Path};

use map_data::{
    GeodeticLocation, KeyedMappings, Location, Node, NodeKey, Object, ObjectKey, Relation,
    RelationKey, RelationMember, Span, Storage, Way, WayKey,
};
use osmio::{OSMObjBase, OSMObjectType, OSMReader, xml::from_filename_uncompressed};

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

fn parse_node(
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

fn parse_way(
    osm_way: &impl osmio::Way,
    storage: &mut Storage,
    node_map: &HashMap<i64, NodeKey>,
) -> Result<WayKey, OsmParseError> {
    let way_id = osm_way.id();
    let nodes = osm_way
        .nodes()
        .iter()
        .map(|&node_id| {
            node_map
                .get(&node_id)
                .copied()
                .ok_or(OsmParseError::UnknownWayNode { way_id, node_id })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut way = Way::new(Some(way_id), nodes);
    add_tags(&mut way, storage, osm_way.tags());
    let way_key = storage.insert_way(way);
    Ok(way_key)
}

fn parse_relation_without_members(
    osm_relation: &impl osmio::Relation,
    storage: &mut Storage,
) -> Result<RelationKey, OsmParseError> {
    let relation_id = osm_relation.id();
    let mut relation = Relation::new(Some(relation_id), vec![]);
    add_tags(&mut relation, storage, osm_relation.tags());
    let relation_key = storage.insert_relation(relation);
    Ok(relation_key)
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

pub fn parse_objects(
    path: impl AsRef<Path>,
    map_span: Span,
    keyed_mappings: KeyedMappings,
) -> Result<Storage, OsmParseError> {
    let mut reader = from_filename_uncompressed(path).map_err(OsmParseError::File)?;
    let mut storage = Storage::new(
        map_span,
        keyed_mappings.tag_mapping,
        keyed_mappings.relation_role_mapping,
    );

    let mut node_map = HashMap::new();
    for node in reader.nodes() {
        let node_key = parse_node(&node, &mut storage)?;
        let insert_result = node_map.insert(node.id(), node_key);
        if insert_result.is_none() {
            return Err(OsmParseError::DuplicateNodeId(node.id()));
        }
    }

    let mut way_map = HashMap::new();
    for way in reader.ways() {
        let way_key = parse_way(&way, &mut storage, &node_map)?;
        let insert_result = way_map.insert(way.id(), way_key);
        if insert_result.is_none() {
            return Err(OsmParseError::DuplicateWayId(way.id()));
        }
    }

    // For relations, we first insert them without members and then add members afterwards.
    // This is to resolve potential forward- and self-references.
    let mut relation_map = HashMap::new();
    let relations = reader.relations().collect::<Vec<_>>();
    for relation in &relations {
        let relation_key = parse_relation_without_members(relation, &mut storage)?;
        let insert_result = relation_map.insert(relation.id(), relation_key);
        if insert_result.is_none() {
            return Err(OsmParseError::DuplicateRelationId(relation.id()));
        }
    }
    for relation in &relations {
        add_relation_members(relation, &mut storage, &node_map, &way_map, &relation_map)?;
    }

    Ok(storage)
}
