//! Angles.

/// Exact at right angles, so that straight views have straight edges and a part turned by a
/// quarter lands on whole cells.
pub fn sin_cos(degrees: f64) -> (f64, f64) {
    let turned = degrees.rem_euclid(360.0);
    if turned % 90.0 == 0.0 {
        return [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][(turned / 90.0) as usize % 4];
    }
    degrees.to_radians().sin_cos()
}
