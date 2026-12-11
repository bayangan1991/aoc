use std::ops::{Add, Div, Sub};

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Copy, Clone)]
pub struct Vec2<T = usize> {
    pub x: T,
    pub y: T,
}

impl<T: Copy + Clone> Vec2<T> {
    pub fn as_tuple(&self) -> (T, T) {
        (self.x, self.y)
    }
}

impl Vec2 {
    pub fn manhattan(&self, other: &Vec2) -> usize {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

impl<T: Add<Output = T>> Add for Vec2<T> {
    type Output = Vec2<T>;
    fn add(self, rhs: Vec2<T>) -> Vec2<T> {
        Vec2 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: Sub<Output = T>> Sub for Vec2<T> {
    type Output = Vec2<T>;
    fn sub(self, rhs: Vec2<T>) -> Vec2<T> {
        Vec2 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T: Div<Output = T>> Div for Vec2<T> {
    type Output = Vec2<T>;
    fn div(self, rhs: Self) -> Self::Output {
        Vec2 {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
        }
    }
}

impl<T: Div<Output = T> + Copy> Div<T> for Vec2<T> {
    type Output = Vec2<T>;
    fn div(self, rhs: T) -> Vec2<T> {
        Vec2 {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

pub trait GridCoord: Copy {
    fn inc(self) -> Option<Self>;
    fn dec(self) -> Option<Self>;
}

macro_rules! impl_grid_coord {
      ($($t:ty),*) => {$(
          impl GridCoord for $t {
              fn inc(self) -> Option<Self> { self.checked_add(1) }
              fn dec(self) -> Option<Self> { self.checked_sub(1) }
          }
      )*};
  }
impl_grid_coord!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

impl<T: GridCoord> Vec2<T> {
    // Step in a direction and optionally return the new pos
    // 0 = N, 1 = E, 2 = S, 3 = W
    pub fn step(&self, dir: usize) -> Option<Vec2<T>> {
        let Vec2 { x, y } = *self;
        match dir {
            0 => y.dec().map(|y| Vec2 { x, y }),
            1 => x.inc().map(|x| Vec2 { x, y }),
            2 => y.inc().map(|y| Vec2 { x, y }),
            _ => x.dec().map(|x| Vec2 { x, y }),
        }
    }
}

#[derive(Debug, Eq, PartialEq, Hash, Copy, Clone)]
pub struct Vec3<T = usize> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl Vec3 {
    pub fn distance(&self, other: &Vec3) -> f64 {
        ((self.x.abs_diff(other.x).pow(2)
            + self.y.abs_diff(other.y).pow(2)
            + self.z.abs_diff(other.z).pow(2)) as f64)
            .sqrt()
    }
}

impl<T: Add<Output = T>> Add for Vec3<T> {
    type Output = Vec3<T>;
    fn add(self, rhs: Vec3<T>) -> Vec3<T> {
        Vec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl<T: Sub<Output = T>> Sub for Vec3<T> {
    type Output = Vec3<T>;
    fn sub(self, rhs: Vec3<T>) -> Vec3<T> {
        Vec3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl<T: Div<Output = T>> Div for Vec3<T> {
    type Output = Vec3<T>;
    fn div(self, rhs: Self) -> Self::Output {
        Vec3 {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
            z: self.z / rhs.z,
        }
    }
}

impl<T: Div<Output = T> + Copy> Div<T> for Vec3<T> {
    type Output = Vec3<T>;
    fn div(self, rhs: T) -> Vec3<T> {
        Vec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }
}
