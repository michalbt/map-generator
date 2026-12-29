use proj::{Proj, ProjCreateError, ProjError};
use thiserror::Error;

use crate::location::GeodeticLocation;

#[derive(Debug)]
pub struct Span {
    pub x_low: f64,
    pub x_high: f64,
    pub y_low: f64,
    pub y_high: f64,
    pub projection: Proj,
}

impl Span {
    pub fn new(
        southwest_corner: GeodeticLocation,
        northeast_corner: GeodeticLocation,
        projection_string: &str,
    ) -> Result<Self, SpanCreationError> {
        if southwest_corner.latitude() > northeast_corner.latitude()
            || southwest_corner.longitude() > northeast_corner.longitude()
        {
            return Err(SpanCreationError::MismatchedCorners);
        }
        let projection = Proj::new(projection_string)?;
        let (x_low, y_low) = projection.project(southwest_corner.as_lon_lat_radians(), false)?;
        let (x_high, y_high) = projection.project(northeast_corner.as_lon_lat_radians(), false)?;
        Ok(Self {
            x_low,
            x_high,
            y_low,
            y_high,
            projection,
        })
    }
}

#[derive(Debug, Error)]
pub enum SpanCreationError {
    #[error("could not construct projection from projection string: {0}")]
    ProjectionCreation(#[from] ProjCreateError),
    #[error("projection of corners failed: {0}")]
    Projection(#[from] ProjError),
    #[error("mismatched corners in span constructor")]
    MismatchedCorners,
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use crate::location::utm_coordinates_are_close;

    #[test]
    fn prague_north_east() {
        let sw_corner = GeodeticLocation::new(49.9460, 14.1918).unwrap();
        let ne_corner = GeodeticLocation::new(50.1787, 14.7209).unwrap();
        let span = Span::new(sw_corner, ne_corner, "+proj=utm +zone=33").unwrap();
        assert!(utm_coordinates_are_close(span.y_low, 5532939.813));
        assert!(utm_coordinates_are_close(span.x_low, 442014.147));
        assert!(utm_coordinates_are_close(span.y_high, 5558536.972));
        assert!(utm_coordinates_are_close(span.x_high, 480071.973));
    }

    #[test]
    fn buenos_aires_south_west() {
        let sw_corner = GeodeticLocation::new(-35.0186, -59.2153).unwrap();
        let ne_corner = GeodeticLocation::new(-34.5346, -58.1501).unwrap();
        let span = Span::new(sw_corner, ne_corner, "+proj=utm +zone=21 +south").unwrap();
        assert!(utm_coordinates_are_close(span.y_low, 6122651.349));
        assert!(utm_coordinates_are_close(span.x_low, 297878.626));
        assert!(utm_coordinates_are_close(span.y_high, 6177965.495));
        assert!(utm_coordinates_are_close(span.x_high, 394458.174));
    }

    #[test]
    fn cayambe_ecuador_four_zones() {
        let sw_corner = GeodeticLocation::new(-0.0140, -78.0181).unwrap();
        let ne_corner = GeodeticLocation::new(0.0470, -77.9455).unwrap();
        let span = Span::new(sw_corner, ne_corner, "+proj=utm +zone=18").unwrap();
        assert!(utm_coordinates_are_close(span.y_low, -1549.533));
        assert!(utm_coordinates_are_close(span.x_low, 164004.568));
        assert!(utm_coordinates_are_close(span.y_high, 5201.831));
        assert!(utm_coordinates_are_close(span.x_high, 172094.266));
    }

    #[test]
    fn norway_exception() {
        let sw_corner = GeodeticLocation::new(61.2769, 4.5676).unwrap();
        let ne_corner = GeodeticLocation::new(61.3390, 4.7955).unwrap();
        let span = Span::new(sw_corner, ne_corner, "+proj=utm +zone=32").unwrap();
        assert!(utm_coordinates_are_close(span.y_low, 6801692.808));
        assert!(utm_coordinates_are_close(span.x_low, 262487.212));
        assert!(utm_coordinates_are_close(span.y_high, 6807792.137));
        assert!(utm_coordinates_are_close(span.x_high, 275132.659));
    }

    #[test]
    fn mismatched_corners() {
        let south_lat = 49.9460;
        let north_lat = 50.1787;
        let west_lon = 14.1918;
        let east_lon = 14.7209;
        let sw_corner = GeodeticLocation::new(south_lat, west_lon).unwrap();
        let se_corner = GeodeticLocation::new(south_lat, east_lon).unwrap();
        let nw_corner = GeodeticLocation::new(north_lat, west_lon).unwrap();
        let ne_corner = GeodeticLocation::new(north_lat, east_lon).unwrap();
        let proj = "+proj=utm +zone=33";
        assert_matches!(
            Span::new(ne_corner, sw_corner, proj),
            Err(SpanCreationError::MismatchedCorners)
        );
        assert_matches!(
            Span::new(se_corner, nw_corner, proj),
            Err(SpanCreationError::MismatchedCorners)
        );
        assert_matches!(
            Span::new(nw_corner, se_corner, proj),
            Err(SpanCreationError::MismatchedCorners)
        );
    }
}
