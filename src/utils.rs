use std::ops::Add;

#[derive(Clone,Copy)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

impl Default for Point {
    fn default() -> Self {
        Point { x: 0, y: 0 }
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Point {
    #[allow(dead_code)]
    pub fn add_velocity(self, other: Velocity) -> Point {
        Point {
            x: (self.x as isize + other.x) as usize,
            y: (self.y as isize + other.y) as usize,
        }
    }

    #[allow(dead_code)]
    pub fn new(x: usize, y: usize) -> Self {
        Point { x, y }
    }
}

impl From<(usize, usize)> for Point {
    fn from((x, y): (usize, usize)) -> Self {
        Point { x, y }
    }
}

impl From<(isize, isize)> for Velocity {
    fn from((x, y): (isize, isize)) -> Self {
        Velocity { x, y }
    }
}

impl Into<(usize, usize)> for Point {
    fn into(self) -> (usize, usize) {
        (self.x, self.y)
    }
}

impl Into<(isize, isize)> for Velocity {
    fn into(self) -> (isize, isize) {
        (self.x, self.y)
    }
}

#[derive(Clone,Copy)]
pub struct Velocity {
    x: isize,
    y: isize,
}

impl Default for Velocity {
    fn default() -> Self {
        Velocity { x: 0, y: 0 }
    }
}

impl Velocity {
    pub fn new(x: isize, y: isize) -> Self {
        Velocity { x, y }
    }
}
