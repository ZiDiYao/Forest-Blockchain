//! Geometry utilities independent of the renderer and ownership rules.

use std::{error::Error, fmt};

pub use glam::Vec3;

/// A finite, axis-aligned bounding box in world coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    min: Vec3,
    max: Vec3,
}

impl Bounds {
    /// Creates bounds, allowing zero extent but rejecting invalid coordinates.
    pub fn new(min: Vec3, max: Vec3) -> Result<Self, InvalidBounds> {
        if !min.is_finite() || !max.is_finite() || !min.cmple(max).all() {
            return Err(InvalidBounds);
        }
        Ok(Self { min, max })
    }

    pub fn min(&self) -> Vec3 {
        self.min
    }

    pub fn max(&self) -> Vec3 {
        self.max
    }
}

/// Bounds contained non-finite coordinates or an inverted axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidBounds;

impl fmt::Display for InvalidBounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bounds must be finite and min must not exceed max")
    }
}

impl Error for InvalidBounds {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_bounds_but_allows_zero_extent() {
        assert!(Bounds::new(Vec3::ZERO, Vec3::ZERO).is_ok());
        assert!(Bounds::new(Vec3::ONE, Vec3::ZERO).is_err());
        assert!(Bounds::new(Vec3::splat(f32::NAN), Vec3::ONE).is_err());
        assert!(Bounds::new(Vec3::ZERO, Vec3::splat(f32::INFINITY)).is_err());
    }
}
