use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A box in the model's 0..1000 coordinate scale, as `[x1, y1, x2, y2]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bbox {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

impl Bbox {
    /// Convert the 0..1000 box to absolute pixel coordinates for a `w`x`h` frame.
    pub fn to_pixels(&self, w: u32, h: u32) -> (f32, f32, f32, f32) {
        let sx = w as f32 / 1000.0;
        let sy = h as f32 / 1000.0;
        (
            self.x1 as f32 * sx,
            self.y1 as f32 * sy,
            self.x2 as f32 * sx,
            self.y2 as f32 * sy,
        )
    }
}

impl Serialize for Bbox {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        (self.x1, self.y1, self.x2, self.y2).serialize(s)
    }
}

impl<'de> Deserialize<'de> for Bbox {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let (x1, y1, x2, y2) = <(i32, i32, i32, i32)>::deserialize(d)?;
        Ok(Bbox { x1, y1, x2, y2 })
    }
}
