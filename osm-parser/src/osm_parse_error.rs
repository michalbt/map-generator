use map_data::{GeodeticLocationCreateError, LocationProjectionError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OsmParseError {
    #[error("failed to open file: {0}")]
    File(#[from] std::io::Error),
    #[error("node {node_id} does not have a set latitude and longitude")]
    NodeLatLonUnset { node_id: i64 },
    #[error("creation of geodetic location for node {node_id} failed: {error}")]
    LocationCreation {
        node_id: i64,
        error: GeodeticLocationCreateError,
    },
    #[error("location projection for node {node_id} failed: {error}")]
    Projection {
        node_id: i64,
        error: LocationProjectionError,
    },
    #[error("node id {0} is duplicated")]
    DuplicateNodeId(i64),
    #[error("way id {0} is duplicated")]
    DuplicateWayId(i64),
    #[error("relation id {0} is duplicated")]
    DuplicateRelationId(i64),
    #[error("way {way_id} contains a node {node_id} which is not present")]
    UnknownWayNode { way_id: i64, node_id: i64 },
    #[error("relation {relation_id} contains a node {member_node_id} which is not present")]
    UnknownRelationMemberNode {
        relation_id: i64,
        member_node_id: i64,
    },
    #[error("relation {relation_id} contains a way {member_way_id} which is not present")]
    UnknownRelationMemberWay {
        relation_id: i64,
        member_way_id: i64,
    },
    #[error("relation {relation_id} contains a relation {member_relation_id} which is not present")]
    UnknownRelationMemberRelation {
        relation_id: i64,
        member_relation_id: i64,
    },
}
