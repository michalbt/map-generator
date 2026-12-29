use std::ops::{Add, Mul, Neg, Sub};

use proj::ProjError;
use thiserror::Error;

use crate::span::Span;

/// Location of a point on the Earth surface. Both coordinates are in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeodeticLocation {
    latitude: f64,
    longitude: f64,
}

impl GeodeticLocation {
    pub const MIN_LATITUDE: f64 = -90.0;
    pub const MAX_LATITUDE: f64 = 90.0;
    pub const MIN_LONGITUDE: f64 = -180.0;
    pub const MAX_LONGITUDE: f64 = 180.0;

    pub fn new(latitude: f64, longitude: f64) -> Result<Self, GeodeticLocationCreateError> {
        if !(Self::MIN_LATITUDE..=Self::MAX_LATITUDE).contains(&latitude) {
            Err(GeodeticLocationCreateError::LatitudeOutsideRange(latitude))
        } else if !(Self::MIN_LONGITUDE..=Self::MAX_LONGITUDE).contains(&longitude) {
            Err(GeodeticLocationCreateError::LongitudeOutsideRange(
                longitude,
            ))
        } else {
            Ok(Self {
                latitude,
                longitude,
            })
        }
    }

    pub fn latitude(&self) -> f64 {
        self.latitude
    }

    pub fn longitude(&self) -> f64 {
        self.longitude
    }

    pub fn as_lon_lat_radians(&self) -> (f64, f64) {
        (self.longitude.to_radians(), self.latitude.to_radians())
    }

    pub fn from_lon_lat_radians(
        (lon, lat): (f64, f64),
    ) -> Result<Self, GeodeticLocationCreateError> {
        Self::new(lat.to_degrees(), lon.to_degrees())
    }
}

/// Location on a map. The X axis runs from left to right and the Y axis runs from bottom to top.
/// Location of the origin relative to the map is not specified. The scale of the units is also not specified,
/// however, it should be the same on both axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Location {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocationOffset {
    pub x: f64,
    pub y: f64,
}

impl Location {
    pub fn from_geodetic(
        geodetic_location: GeodeticLocation,
        map_span: &Span,
    ) -> Result<Self, LocationProjectionError> {
        let (x, y) = map_span
            .projection
            .project(geodetic_location.as_lon_lat_radians(), false)?;
        Ok(Location { x, y })
    }

    pub fn to_geodetic(
        self,
        map_span: &Span,
    ) -> Result<GeodeticLocation, LocationInverseProjectionError> {
        let (lon, lat) = map_span.projection.project((self.x, self.y), true)?;
        Ok(GeodeticLocation::from_lon_lat_radians((lon, lat))?)
    }
}

impl LocationOffset {
    pub fn new(y: f64, x: f64) -> Self {
        Self { y, x }
    }

    pub fn length(&self) -> f64 {
        (self.y * self.y + self.x * self.x).sqrt()
    }

    /// Get a direction in the range [-pi, +pi] such that up is 0 and right is +pi/2.
    pub fn direction(&self) -> f64 {
        f64::atan2(self.x, self.y)
    }
}

impl Add<LocationOffset> for Location {
    type Output = Location;

    fn add(self, rhs: LocationOffset) -> Self::Output {
        Location {
            y: self.y + rhs.y,
            x: self.x + rhs.x,
        }
    }
}

impl Sub<LocationOffset> for Location {
    type Output = Location;

    fn sub(self, rhs: LocationOffset) -> Self::Output {
        self + (-rhs)
    }
}

impl Add for LocationOffset {
    type Output = LocationOffset;

    fn add(self, rhs: Self) -> Self::Output {
        LocationOffset {
            y: self.y + rhs.y,
            x: self.x + rhs.x,
        }
    }
}

impl Sub for LocationOffset {
    type Output = LocationOffset;

    fn sub(self, rhs: Self) -> Self::Output {
        self + (-rhs)
    }
}

impl Neg for LocationOffset {
    type Output = LocationOffset;

    fn neg(self) -> Self::Output {
        LocationOffset {
            y: -self.y,
            x: -self.x,
        }
    }
}

impl Mul<f64> for LocationOffset {
    type Output = LocationOffset;

    fn mul(self, rhs: f64) -> Self::Output {
        LocationOffset {
            y: rhs * self.y,
            x: rhs * self.x,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Error)]
pub enum GeodeticLocationCreateError {
    #[error("latitude outside range: {0}")]
    LatitudeOutsideRange(f64),
    #[error("longitude outside range: {0}")]
    LongitudeOutsideRange(f64),
}

#[derive(Debug, Error)]
pub enum LocationProjectionError {
    #[error("coordinate projection failed: {0}")]
    Projection(#[from] ProjError),
}

#[derive(Debug, Error)]
pub enum LocationInverseProjectionError {
    #[error("inverse coordinate projection failed: {0}")]
    Projection(#[from] ProjError),
    #[error("could not construct geodetic location from inverse-projected coordinates: {0}")]
    GeodeticLocationCreation(#[from] GeodeticLocationCreateError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn prague_span() -> Span {
        let sw_corner = GeodeticLocation::new(49.9460, 14.1918).unwrap();
        let ne_corner = GeodeticLocation::new(50.1787, 14.7209).unwrap();
        Span::new(sw_corner, ne_corner, "+proj=utm +zone=33").unwrap()
    }

    pub(crate) fn utm_coordinates_are_close(left: f64, right: f64) -> bool {
        const EPSILON: f64 = 1e-1;
        (left - right).abs() < EPSILON
    }

    fn locations_are_close(left: Location, right: Location) -> bool {
        utm_coordinates_are_close(left.x, right.x) && utm_coordinates_are_close(left.y, right.y)
    }

    fn geodetic_locations_are_close(left: GeodeticLocation, right: GeodeticLocation) -> bool {
        const EPSILON: f64 = 1e-7;
        (left.latitude - right.latitude).abs() < EPSILON
            && (left.longitude - right.longitude).abs() < EPSILON
    }

    #[test]
    fn geodetic_location_creation_errors() {
        assert_eq!(
            GeodeticLocation::new(-95.0, 30.0),
            Err(GeodeticLocationCreateError::LatitudeOutsideRange(-95.0))
        );
        assert_eq!(
            GeodeticLocation::new(10.0, 190.0),
            Err(GeodeticLocationCreateError::LongitudeOutsideRange(190.0))
        );
    }

    #[test]
    fn lat_lon_to_utm_and_back() {
        let span = prague_span();
        let geodetic = GeodeticLocation::new(50.0881, 14.4044).unwrap();
        let location = Location::from_geodetic(geodetic, &span).unwrap();
        assert!(locations_are_close(
            location,
            Location {
                x: 457393.278,
                y: 5548596.002
            }
        ));
        let new_geodetic = location.to_geodetic(&span).unwrap();
        assert!(geodetic_locations_are_close(new_geodetic, geodetic));
    }

    #[test]
    fn location_operations() {
        let location = Location { y: 20.0, x: 30.0 };
        let offset = LocationOffset::new(5.0, 2.0);
        let other_offset = LocationOffset::new(-3.0, 4.0);
        assert_eq!(location + offset, Location { y: 25.0, x: 32.0 });
        assert_eq!(location - offset, Location { y: 15.0, x: 28.0 });
        assert_eq!(-offset, LocationOffset::new(-5.0, -2.0));
        assert_eq!(offset + other_offset, LocationOffset::new(2.0, 6.0));
        assert_eq!(offset - other_offset, LocationOffset::new(8.0, -2.0));
        assert!(other_offset.length() - 5.0 < 1e-9);
        assert!(other_offset.direction() - (90.0 + (3.0f64 / 4.0).atan() * 180.0 / PI) < 1e-9);
    }
}

#[cfg(test)]
pub(crate) use tests::utm_coordinates_are_close;
