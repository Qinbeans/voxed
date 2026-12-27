//! The six ways a voxel's face can point.

/// `u` and `v` are the two axes along the face, in the order that makes `u` x `v` point the
/// way the face does. So corners listed around u then v are counter-clockwise from outside.
#[derive(Debug)]
pub struct Face {
    pub axis: usize,
    pub positive: bool,
    pub u: usize,
    pub v: usize,
    /// Brightness. Opposite faces differ, so that which way a cube is turned can be seen.
    pub shade: f32,
}

const fn face(axis: usize, positive: bool, u: usize, v: usize, shade: f32) -> Face {
    Face {
        axis,
        positive,
        u,
        v,
        shade,
    }
}

/// Brightness by how open a corner is, from tucked away to free.
pub const OPENNESS: [f32; 4] = [0.55, 0.72, 0.86, 1.0];

pub static FACES: [Face; 6] = [
    face(0, true, 1, 2, 0.78),
    face(0, false, 2, 1, 0.66),
    face(1, true, 2, 0, 0.70),
    face(1, false, 0, 2, 0.90),
    face(2, true, 0, 1, 1.00),
    face(2, false, 1, 0, 0.50),
];
