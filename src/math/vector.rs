use num_traits::{Float, Num, NumAssignOps, Zero};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

macro_rules! define_vector {
    ($vec:ident {$($coord:ident: $id:tt),+ }, $tuple:ty) => {

        #[derive(Copy, Clone, Default, Debug)]
        pub struct $vec<T> {
            $(pub $coord: T),+
        }

        impl<T> $vec<T> {
            pub fn new($($coord: T),+) -> Self {
                Self {
                    $($coord),+
                }
            }

            pub fn mag_sq(self) -> T
            where
                T: Copy + Num + NumAssignOps
            {
                self * self
            }

            pub fn map<S>(self, map_fn: fn(T) -> S) -> $vec<S> {
                $vec {
                    $($coord: map_fn(self.$coord)),+
                }
            }

            pub fn load_to_buffer(&self, buffer: &mut[T])
            where
                T: Copy
            {
                let mut i: usize = 0;
                $(
                    buffer[i] = self.$coord;
                    i += 1;
                )+
            }
        }

        impl<T> $vec<T>
        where
            T: Ord
        {
            pub fn min(self, other: $vec<T>) -> Self {
                Self {
                    $($coord : self.$coord.min(other.$coord),)+
                }
            }

            pub fn max(self, other: $vec<T>) -> Self {
                Self {
                    $($coord : self.$coord.max(other.$coord),)+
                }
            }
        }

        impl<T> $vec<T>
        where
            T: Zero
        {
            pub fn zero() -> Self {
                Self {
                    $($coord: T::zero()),+
                }
            }
        }

        impl<T> $vec<T>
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

        impl<T, S> From<$tuple> for $vec<T>
        where
            T: From<S>,
        {
            fn from(value: $tuple) -> Self {
                Self {
                    $($coord: T::from(value.$id)),+
                }
            }
        }

        impl<T, S> From<$vec<T>> for $tuple
        where
            S: From<T>,
        {
            fn from(value: $vec<T>) -> $tuple {
                ($(S::from(value.$coord)),+)
            }
        }

        impl<T> Add for $vec<T>
        where
            T: Add<T, Output = T>,
        {
            type Output = Self;
            fn add(self, rhs: Self) -> Self::Output {
                Self {
                    $($coord: self.$coord + rhs.$coord),+
                }
            }
        }

        impl<T> AddAssign for $vec<T>
        where
            T: AddAssign<T>,
        {
            fn add_assign(&mut self, rhs: Self) {
                $(self.$coord += rhs.$coord);+;
            }
        }

        impl<T> Sub for $vec<T>
        where
            T: Sub<T, Output = T>,
        {
            type Output = Self;
            fn sub(self, rhs: Self) -> Self::Output {
                Self {
                    $($coord: self.$coord - rhs.$coord),+
                }
            }
        }

        impl<T> SubAssign for $vec<T>
        where
            T: SubAssign<T>,
        {
            fn sub_assign(&mut self, rhs: Self) {
                $(self.$coord -= rhs.$coord);+;
            }
        }

        // Scalar multiplication
        impl<T> Mul<T> for $vec<T>
        where
            T: Copy + Mul<T, Output = T>,
        {
            type Output = Self;
            fn mul(self, rhs: T) -> Self::Output {
                Self {
                    $($coord: self.$coord * rhs),+
                }
            }
        }

        // Dot product
        impl<T> Mul<$vec<T>> for $vec<T>
        where
            T: Num + NumAssignOps
        {
            type Output = T;
            fn mul(self, rhs: Self) -> Self::Output {
                let mut sum = T::zero();
                $(sum += self.$coord * rhs.$coord);+;
                sum
            }
        }

        impl<T> MulAssign<T> for $vec<T>
        where
            T: Copy + MulAssign<T>,
        {
            fn mul_assign(&mut self, rhs: T) {
                $(self.$coord *= rhs);+;
            }
        }

        impl<T> Div<T> for $vec<T>
        where
            T: Copy + Div<T, Output = T>,
        {
            type Output = Self;
            fn div(self, rhs: T) -> Self::Output {
                Self {
                    $($coord: self.$coord / rhs),+
                }
            }
        }

        impl<T> DivAssign<T> for $vec<T>
        where
            T: Copy + DivAssign<T>,
        {
            fn div_assign(&mut self, rhs: T) {
                $(self.$coord /= rhs);+;
            }
        }

        impl<T> Neg for $vec<T>
        where
            T: Neg<Output = T>,
        {
            type Output = Self;
            fn neg(self) -> Self::Output {
                Self {
                    $($coord: -self.$coord),+
                }
            }
        }
    };
}

define_vector!(Vector2 { x: 0, y: 1 }, (S, S));
define_vector!(Vector3 { x: 0, y: 1, z: 2 }, (S, S, S));
define_vector!(
    Vector4 {
        x: 0,
        y: 1,
        z: 2,
        w: 3
    },
    (S, S, S, S)
);

macro_rules! define_matrix {
    ($mat:ident {$($id:tt: $col:ident[$($col_inner:ident),+], $row:ident),+} {$($coord:ident),+} $vec:tt $dimension:expr) => {

        #[derive(Copy, Clone, Default, Debug)]
        pub struct $mat<T>
        where T: Copy + Num
        {
            $(pub $col: $vec<T>),+
        }

        impl<T> $mat<T>
        where
            T: Copy + Num
        {

            // pub fn col(&self, index: usize) -> Option<&$vec<T>> {
            //     match index {
            //         $($id => Some(&self.$col),)+
            //         _ => None
            //     }
            // }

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

            $(pub fn $row(&self) -> $vec<T> {
                $vec::new($(self.$col_inner.$coord),+)
            })+

            pub fn map<S>(self, map_fn: fn(T) -> S) -> $mat<S>
            where
                S: Copy + Num
            {
                $mat {
                    $($col: self.$col.map(map_fn)),+
                }
            }

            pub fn load_to_buffer(&self, buffer: &mut[T]) {
                let mut i: usize = 0;
                $(
                    self.$col.load_to_buffer(&mut buffer[i..i+$dimension]);
                    i += $dimension;
                )+
            }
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

        impl<T> Neg for $mat<T>
        where
            T: Copy + Num + Neg<Output = T>
        {
            type Output = Self;
            fn neg(self) -> Self::Output {
                Self {
                    $($col: -self.$col),+
                }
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

        impl<T> Div<T> for $mat<T>
        where
            T: Copy + Num + NumAssignOps
        {
            type Output = $mat<T>;
            fn div(self, rhs: T) -> Self::Output {
                Self {
                    $($col: self.$col / rhs),+
                }
            }
        }

        // Matrix-scalar multiplication
        impl<T> DivAssign<T> for $mat<T>
        where
            T: Copy + Num + NumAssignOps
        {
            fn div_assign(&mut self, rhs: T) {
                $(self.$col /= rhs;)+
            }
        }
    };
}

define_matrix!(Matrix2 {
        0: col0[col0, col1], row0,
        1: col1[col0, col1], row1
    } {x, y} Vector2 2
);

define_matrix!(Matrix3 {
        0: col0[col0, col1, col2], row0,
        1: col1[col0, col1, col2], row1,
        2: col2[col0, col1, col2], row2
    } {x, y, z} Vector3 3
);

define_matrix!(Matrix4 {
        0: col0[col0, col1, col2, col3], row0,
        1: col1[col0, col1, col2, col3], row1,
        2: col2[col0, col1, col2, col3], row2,
        3: col3[col0, col1, col2, col3], row3
    } {x, y, z, w} Vector4 4
);
