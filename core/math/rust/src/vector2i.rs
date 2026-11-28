#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Vector2i {
    pub x: i32,
    pub y: i32,
}

const _: () = assert!(std::mem::size_of::<Vector2i>() == 2 * std::mem::size_of::<i32>());

impl Vector2i {
    #[inline]
    pub const fn new(x: i32, y: i32) -> Self { Self { x, y } }

    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self::new(clamp(self.x, min.x, max.x), clamp(self.y, min.y, max.y))
    }

    #[inline]
    pub fn clampi(self, min: i32, max: i32) -> Self {
        Self::new(clamp(self.x, min, max), clamp(self.y, min, max))
    }

    #[inline]
    pub fn snapped(self, step: Self) -> Self {
        Self::new(snapped(self.x, step.x), snapped(self.y, step.y))
    }

    #[inline]
    pub fn snappedi(self, step: i32) -> Self {
        Self::new(snapped(self.x, step), snapped(self.y, step))
    }

    #[inline]
    pub fn length_squared(self) -> i64 {
        let x = self.x as i64;
        let y = self.y as i64;
        x.wrapping_mul(x).wrapping_add(y.wrapping_mul(y))
    }

    #[inline]
    pub fn length(self) -> f64 { (self.length_squared() as f64).sqrt() }
}

// Same semantics as the CLAMP macro: no panic when lo > hi.
#[inline]
fn clamp(v: i32, lo: i32, hi: i32) -> i32 { if v < lo { lo } else if v > hi { hi } else { v } }

// Same semantics as Math::snapped(double, double) with int arguments:
// the computation is done in f64, the result is converted back to i32.
#[inline]
fn snapped(v: i32, step: i32) -> i32 {
    if step == 0 {
        return v;
    }
    (((v as f64) / (step as f64) + 0.5).floor() * (step as f64)) as i32
}

// C ABI: pointers for all Vector2i arguments/results, as in vector2.rs.
#[no_mangle] pub unsafe extern "C" fn godot_vector2i_clamp(v: *const Vector2i, min: *const Vector2i, max: *const Vector2i, out: *mut Vector2i) { *out = (*v).clamp(*min, *max); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2i_clampi(v: *const Vector2i, min: i32, max: i32, out: *mut Vector2i) { *out = (*v).clampi(min, max); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2i_snapped(v: *const Vector2i, step: *const Vector2i, out: *mut Vector2i) { *out = (*v).snapped(*step); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2i_snappedi(v: *const Vector2i, step: i32, out: *mut Vector2i) { *out = (*v).snappedi(step); }
#[no_mangle] pub unsafe extern "C" fn godot_vector2i_length_squared(v: *const Vector2i) -> i64 { (*v).length_squared() }
#[no_mangle] pub unsafe extern "C" fn godot_vector2i_length(v: *const Vector2i) -> f64 { (*v).length() }
