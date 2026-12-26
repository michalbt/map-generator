use map_data::{GeodeticLocationCreateError, LocationProjectionError};

#[derive(Debug)]
pub enum OsmParseError {
    File(std::io::Error),
    NodeLatLonUnset {
        node_id: i64,
    },
    LocationCreation {
        node_id: i64,
        error: GeodeticLocationCreateError,
    },
    Projection {
        node_id: i64,
        error: LocationProjectionError,
    },
    DuplicateNodeId(i64),
    DuplicateWayId(i64),
    DuplicateRelationId(i64),
    UnknownWayNode {
        way_id: i64,
        node_id: i64,
    },
    UnknownRelationMemberNode {
        relation_id: i64,
        member_node_id: i64,
    },
    UnknownRelationMemberWay {
        relation_id: i64,
        member_way_id: i64,
    },
    UnknownRelationMemberRelation {
        relation_id: i64,
        member_relation_id: i64,
    },
}
