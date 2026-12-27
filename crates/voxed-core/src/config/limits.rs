//! The largest things VoxEd accepts. They keep one bad number from an agent from using up
//! the machine's memory, and keep every model within what a `.vox` file can hold.

/// Longest side of a shape and of a part: `.vox` stores each coordinate in one byte.
pub const MAX_EXTENT: i32 = 255;

/// Furthest any coordinate may be from the origin.
pub const MAX_COORDINATE: i32 = 1024;

/// Parts in one project.
pub const MAX_PARTS: usize = 128;

/// Poses in one project.
pub const MAX_POSES: usize = 256;

/// Clips in one project.
pub const MAX_CLIPS: usize = 256;

/// Keys in one project, over all its clips.
pub const MAX_KEYS: usize = 20_000;

/// Named moments in one clip.
pub const MAX_MARKERS: usize = 256;

/// Longest clip, in seconds.
pub const MAX_DURATION: f64 = 60.0;

/// Moments in one strip.
pub const MAX_FRAMES: usize = 24;

/// Shapes in one project.
pub const MAX_SHAPES: usize = 2000;

/// Hand-painted cells in one project, over all its `voxels` shapes.
pub const MAX_PAINTED_CELLS: usize = 100_000;

/// Cells looked at to build a model once. A full 255-cube is 16.6 million of them.
pub const MAX_WORK: u64 = 100_000_000;

/// Cells in the boxes around all parts together, which are kept in memory, one byte each.
pub const MAX_ROOM: u64 = 100_000_000;

/// Cells compared to find where parts overlap, before the rest is left unchecked.
pub const MAX_COMPARED: u64 = 200_000_000;

/// Points in one project.
pub const MAX_POINTS: usize = 256;

/// Thickest round line. A box one may be as thick as any shape.
pub const MAX_THICKNESS: i32 = 32;

/// Colours: palette index 0 means empty, and the game's loader reads 255 more.
pub const MAX_COLORS: usize = 255;

/// Colours that one shape's weather mixes in.
pub const MAX_WEATHER_COLORS: usize = 8;

/// Largest patch of weather.
pub const MAX_GRAIN: i32 = 16;

/// Longest name of a shape, part, colour or project, in characters.
pub const MAX_NAME: usize = 64;

/// Operations in one batch.
pub const MAX_BATCH: usize = 500;

/// Undo steps kept.
pub const MAX_HISTORY: usize = 100;

/// Rectangles in one mesh; past this a model is noise, and drawing it takes gigabytes.
pub const MAX_QUADS: usize = 1_000_000;

/// Largest project file read, in bytes.
pub const MAX_PROJECT_BYTES: u64 = 32 * 1024 * 1024;

/// Side of a picture, in pixels.
pub const IMAGE_SIZE: std::ops::RangeInclusive<u32> = 128..=2048;

/// How far a picture may be zoomed; 1 fits the whole model.
pub const ZOOM: std::ops::RangeInclusive<f64> = 0.1..=50.0;
