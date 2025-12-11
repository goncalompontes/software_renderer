use glam::{Mat2, Mat3, Mat4, Quat, Vec2, Vec3, Vec4, DVec2, DVec3, DVec4, IVec2, IVec3, IVec4, UVec2, UVec3, UVec4, Vec3A, BVec4A};
use std::ops::{Add, Mul};
use crate::OutputVertex;

pub type Triplet<T> = (T, T, T);

pub trait Interpolable {
    type Result;
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result;
}

pub trait InterpolateBaseImpl
where
        for<'a> &'a Self: Mul<f32, Output = Self>,
        Self: Sized + Add<Output = Self>,
{
}

impl<T> Interpolable for T
where
    T: InterpolateBaseImpl,
    for<'a> &'a T: Mul<f32, Output = T>,
    T: Sized + Add<Output = T>,
{
    type Result = T;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        values.0 * weights.x + values.1 * weights.y + values.2 * weights.z
    }
}

impl InterpolateBaseImpl for f32 {}
impl InterpolateBaseImpl for Vec2 {}
impl InterpolateBaseImpl for Vec3 {}
impl InterpolateBaseImpl for Vec3A {}
impl InterpolateBaseImpl for Vec4 {}

impl Interpolable for i8 {
    type Result = i8;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for i16 {
    type Result = i16;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for i32 {
    type Result = i32;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for i64 {
    type Result = i64;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for i128 {
    type Result = i128;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for u8 {
    type Result = u8;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for u16 {
    type Result = u16;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for u32 {
    type Result = u32;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for u64 {
    type Result = u64;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for u128 {
    type Result = u128;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0 as f32) * weights.x + (*values.1 as f32) * weights.y + (*values.2 as f32) * weights.z).round() as Self
    }
}

impl Interpolable for f64 {
    type Result = f64;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        ((*values.0) * weights.x as f64 + (*values.1) * weights.y as f64 + (*values.2) * weights.z as f64).round()
    }
}

impl Interpolable for DVec2 {
    type Result = DVec2;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        *values.0 * weights.x as f64 + *values.1 * weights.y as f64 + *values.2 * weights.z as f64
    }
}

impl Interpolable for DVec3 {
    type Result = DVec3;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        *values.0 * weights.x as f64 + *values.1 * weights.y as f64 + *values.2 * weights.z as f64
    }
}

impl Interpolable for DVec4 {
    type Result = DVec4;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        *values.0 * weights.x as f64 + *values.1 * weights.y as f64 + *values.2 * weights.z as f64
    }
}

impl Interpolable for IVec2 {
    type Result = IVec2;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (values.0.as_vec2() * weights.x + values.1.as_vec2() * weights.y + values.2.as_vec2() * weights.z)
            .round()
            .as_ivec2()
    }
}

impl Interpolable for IVec3 {
    type Result = IVec3;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (values.0.as_vec3() * weights.x + values.1.as_vec3() * weights.y + values.2.as_vec3() * weights.z)
            .round()
            .as_ivec3()
    }
}

impl Interpolable for IVec4 {
    type Result = IVec4;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (values.0.as_vec4() * weights.x + values.1.as_vec4() * weights.y + values.2.as_vec4() * weights.z)
            .round()
            .as_ivec4()
    }
}

impl Interpolable for UVec2 {
    type Result = UVec2;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (values.0.as_vec2() * weights.x + values.1.as_vec2() * weights.y + values.2.as_vec2() * weights.z)
            .round()
            .as_uvec2()
    }
}

impl Interpolable for UVec3 {
    type Result = UVec3;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (values.0.as_vec3() * weights.x + values.1.as_vec3() * weights.y + values.2.as_vec3() * weights.z)
            .round()
            .as_uvec3()
    }
}

impl Interpolable for UVec4 {
    type Result = UVec4;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (values.0.as_vec4() * weights.x + values.1.as_vec4() * weights.y + values.2.as_vec4() * weights.z)
            .round()
            .as_uvec4()
    }
}

impl Interpolable for Mat2 {
    type Result = Mat2;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        *values.0 * weights.x + *values.1 * weights.y + *values.2 * weights.z
    }
}

impl Interpolable for Mat3 {
    type Result = Mat3;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        *values.0 * weights.x + *values.1 * weights.y + *values.2 * weights.z
    }
}

impl Interpolable for Mat4 {
    type Result = Mat4;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        *values.0 * weights.x + *values.1 * weights.y + *values.2 * weights.z
    }
}

impl Interpolable for Quat {
    type Result = Quat;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        let result = Vec4::new(values.0.x, values.0.y, values.0.z, values.0.w) * weights.x
            + Vec4::new(values.1.x, values.1.y, values.1.z, values.1.w) * weights.y
            + Vec4::new(values.2.x, values.2.y, values.2.z, values.2.w) * weights.z;
        Quat::from_xyzw(result.x, result.y, result.z, result.w).normalize()
    }
}

impl<T: Interpolable> Interpolable for Option<T> {
    type Result = Option<T::Result>;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        values.0.as_ref().and_then(|a| {
            values.1.as_ref()
                .and_then(|b| values.2.as_ref().map(|c| T::interpolate((&a, &b, &c), weights)))
        })
    }
}

impl<T: Interpolable, const N: usize> Interpolable for [T; N] {
    type Result = [T::Result; N];

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        std::array::from_fn(|i| T::interpolate((&values.0[i], &values.1[i], &values.2[i]), weights))
    }
}

impl Interpolable for () {
    type Result = ();

    #[inline]
    fn interpolate(_: Triplet<&Self>, _: Vec3A) -> Self::Result {}
}

impl<A: Interpolable> Interpolable for (A,) {
    type Result = (A::Result,);

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (A::interpolate((&values.0.0, &values.1.0, &values.2.0), weights),)
    }
}

impl<A: Interpolable, B: Interpolable> Interpolable for (A, B) {
    type Result = (A::Result, B::Result);

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (
            A::interpolate((&values.0.0, &values.1.0, &values.2.0), weights),
            B::interpolate((&values.0.1, &values.1.1, &values.2.1), weights),
        )
    }
}

impl<A: Interpolable, B: Interpolable, C: Interpolable> Interpolable for (A, B, C) {
    type Result = (A::Result, B::Result, C::Result);

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (
            A::interpolate((&values.0.0, &values.1.0, &values.2.0), weights),
            B::interpolate((&values.0.1, &values.1.1, &values.2.1), weights),
            C::interpolate((&values.0.2, &values.1.2, &values.2.2), weights),
        )
    }
}

impl<A: Interpolable, B: Interpolable, C: Interpolable, D: Interpolable> Interpolable for (A, B, C, D) {
    type Result = (A::Result, B::Result, C::Result, D::Result);

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        (
            A::interpolate((&values.0.0, &values.1.0, &values.2.0), weights),
            B::interpolate((&values.0.1, &values.1.1, &values.2.1), weights),
            C::interpolate((&values.0.2, &values.1.2, &values.2.2), weights),
            D::interpolate((&values.0.3, &values.1.3, &values.2.3), weights),
        )
    }
}

impl Interpolable for crate::Color {
    type Result = crate::Color;

    #[inline]
    fn interpolate(values: Triplet<&Self>, weights: Vec3A) -> Self::Result {
        crate::Color::new(
            f32::interpolate((&values.0.r, &values.1.r, &values.2.r), weights),
            f32::interpolate((&values.0.g, &values.1.g, &values.2.g), weights),
            f32::interpolate((&values.0.b, &values.1.b, &values.2.b), weights),
            f32::interpolate((&values.0.a, &values.1.a, &values.2.a), weights),
        )
    }
}