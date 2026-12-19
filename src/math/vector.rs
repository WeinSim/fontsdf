use num_traits::{Float, Num, NumAssignOps, Zero};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

macro_rules! define_vector {
    ($name:ident {$($field:ident: $id:tt),+ } $tuple:ty) => {
        #[derive(Clone, Copy, Default)]
        pub struct $name<T> {
            $(pub $field: T),+
        }

        impl<T> $name<T> {
            pub fn new($($field: T),+) -> Self {
                Self {
                    $($field),+
                }
            }

            pub fn mag_sq(self) -> T
            where
                T: Copy + Num + NumAssignOps
            {
                self * self
            }

            pub fn map<S>(self, map_fn: fn(T) -> S) -> $name<S> {
                $name {
                    $($field: map_fn(self.$field)),+
                }
            }
        }

        impl<T> $name<T>
        where
            T: Zero
        {
            pub fn zero() -> Self {
                Self {
                    $($field: T::zero()),+
                }
            }
        }

        impl<T> $name<T>
        where
            T: Float + NumAssignOps
        {
            fn mag(self) -> T {
                self.mag_sq().sqrt()
            }

            fn normalize(self) -> Self {
                self / self.mag()
            }
        }

        impl<T, S> From<$tuple> for $name<T>
        where
            T: From<S>,
        {
            fn from(value: $tuple) -> Self {
                Self {
                    $($field: T::from(value.$id)),+
                }
            }
        }

        impl<T, S> Into<$tuple> for $name<T>
        where
            T: Into<S>,
        {
            fn into(self) -> $tuple {
                ($(self.$field.into()),+)
            }
        }

        impl<T> Add for $name<T>
        where
            T: Add<T, Output = T>,
        {
            type Output = Self;
            fn add(self, rhs: Self) -> Self::Output {
                Self {
                    $($field: self.$field + rhs.$field),+
                }
            }
        }

        impl<T> AddAssign for $name<T>
        where
            T: AddAssign<T>,
        {
            fn add_assign(&mut self, rhs: Self) {
                $(self.$field += rhs.$field);+;
            }
        }

        impl<T> Sub for $name<T>
        where
            T: Sub<T, Output = T>,
        {
            type Output = Self;
            fn sub(self, rhs: Self) -> Self::Output {
                Self {
                    $($field: self.$field - rhs.$field),+
                }
            }
        }

        impl<T> SubAssign for $name<T>
        where
            T: SubAssign<T>,
        {
            fn sub_assign(&mut self, rhs: Self) {
                $(self.$field -= rhs.$field);+;
            }
        }

        // Scalar multiplication
        impl<T> Mul<T> for $name<T>
        where
            T: Copy + Mul<T, Output = T>,
        {
            type Output = Self;
            fn mul(self, rhs: T) -> Self::Output {
                Self {
                    $($field: self.$field * rhs),+
                }
            }
        }

        // Dot product
        impl<T> Mul<$name<T>> for $name<T>
        where
            T: Num + NumAssignOps
        {
            type Output = T;
            fn mul(self, rhs: Self) -> Self::Output {
                let mut sum = T::zero();
                $(sum += self.$field * rhs.$field);+;
                sum
            }
        }

        impl<T> MulAssign<T> for $name<T>
        where
            T: Copy + MulAssign<T>,
        {
            fn mul_assign(&mut self, rhs: T) {
                $(self.$field *= rhs);+;
            }
        }

        impl<T> Div<T> for $name<T>
        where
            T: Copy + Div<T, Output = T>,
        {
            type Output = Self;
            fn div(self, rhs: T) -> Self::Output {
                Self {
                    $($field: self.$field / rhs),+
                }
            }
        }

        impl<T> DivAssign<T> for $name<T>
        where
            T: Copy + DivAssign<T>,
        {
            fn div_assign(&mut self, rhs: T) {
                $(self.$field /= rhs);+;
            }
        }

        impl<T> Neg for $name<T>
        where
            T: Neg<Output = T>,
        {
            type Output = Self;
            fn neg(self) -> Self::Output {
                Self {
                    $($field: -self.$field),+
                }
            }
        }
    };
}

define_vector!(Vector2 { x: 0, y: 1 }(S, S));
define_vector!(Vector3 { x: 0, y: 1, z: 2 }(S, S, S));
define_vector!(Vector4 {
    x: 0,
    y: 1,
    z: 2,
    w: 3
}(S, S, S, S));

macro_rules! define_matrix {
    ($mat:ident {$($id:tt: $col:ident[$($col_inner:ident),+], $row:ident),+} {$($coord:ident),+} $vec:tt) => {

        #[derive(Copy, Clone, Default)]
        pub struct $mat<T>
        where T: Copy + Num
        {
            $(pub $col: $vec<T>),+
        }

        impl<T> $mat<T>
        where
            T: Copy + Num
        {

            // TODO continue
            // pub fn cols(&self) -> [T; ]

            pub fn zero() -> Self {
                Self {
                    $($col: $vec::zero()),+
                }
            }

            pub fn identity() -> Self {
                let mut m = Self::zero();
                $(m.$col.$coord = T::one();)+
                m
            }

            pub fn transpose(&self) -> Self {
                Self {
                    $($col: self.$row()),+
                }
            }

            $(pub fn $row(&self) -> $vec<T>
            where T: Copy
            {
                $vec::new($(self.$col_inner.$coord),+)
            })+
        }

        impl<T> Add<$mat<T>> for $mat<T>
        where
            T : Copy + Num + Add<T, Output = T>
        {
            type Output = Self;
            fn add(self, rhs: $mat<T>) -> Self::Output {
                Self {
                    $($col: self.$col + rhs.$col),+
                }
            }
        }

        impl<T> AddAssign<$mat<T>> for $mat<T>
        where
            T : Copy + Num + AddAssign<T>
        {
            fn add_assign(&mut self, rhs: Self) {
                $(self.$col += rhs.$col;)+
            }
        }

        impl<T> Sub<$mat<T>> for $mat<T>
        where
            T: Copy + Num + Sub<T>
        {
            type Output = Self;
            fn sub(self, rhs: $mat<T>) -> Self::Output {
                Self {
                    $($col: self.$col - rhs.$col),+
                }
            }
        }

        impl<T> SubAssign<$mat<T>> for $mat<T>
        where
            T: Copy + Num + SubAssign<T>
        {
            fn sub_assign(&mut self, rhs: Self) {
                $(self.$col -= rhs.$col;)+
            }
        }

        // Matrix-scalar multiplication
        impl<T> Mul<T> for $mat<T>
        where
            T: Copy + Num + NumAssignOps
        {
            type Output = $mat<T>;
            fn mul(self, rhs: T) -> Self::Output {
                Self {
                    $($col: self.$col * rhs),+
                }
            }
        }

        // Matrix-scalar multiplication
        impl<T> MulAssign<T> for $mat<T>
        where
            T: Copy + Num + NumAssignOps
        {
            fn mul_assign(&mut self, rhs: T) {
                $(self.$col *= rhs;)+
            }
        }

        // Matrix-vector multiplication
        impl<T> Mul<$vec<T>> for $mat<T>
        where
            T: Copy + Num + NumAssignOps
        {
            type Output = $vec<T>;
            fn mul(self, rhs: $vec<T>) -> Self::Output {
                $vec {
                    $($coord: self.$row() * rhs),+
                }
            }
        }

        // Matrix-matrix multiplication
        impl<T> Mul<$mat<T>> for $mat<T>
        where
            T: Copy + Num + NumAssignOps
        {
            type Output = $mat<T>;
            fn mul(self, rhs: $mat<T>) -> Self::Output {
                $mat {
                    $($col: self * rhs.$col),+
                }
            }
        }
    };
}

define_matrix!(Matrix3 {
        0: col0[col0, col1, col2], row0,
        1: col1[col0, col1, col2], row1,
        2: col2[col0, col1, col2], row2
    } {x, y, z} Vector3
);
