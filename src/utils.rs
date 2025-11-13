use std::ops::Add;

#[derive(Clone,Copy, Default)]
pub struct Point {
    pub x: usize,
    pub y: usize,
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

impl From<Velocity> for (isize, isize) {
    fn from(val: Velocity) -> Self {
        (val.x, val.y)
    }
}

impl From<Point> for (usize, usize) {
    fn from(val: Point) -> Self {
        (val.x, val.y)
    }
}

impl From<(isize, isize)> for Velocity {
    fn from((x, y): (isize, isize)) -> Self {
        Velocity { x, y }
    }
}

#[derive(Clone,Copy,Default)]
pub struct Velocity {
    pub x: isize,
    pub y: isize,
}

impl Velocity {
    pub fn new(x: isize, y: isize) -> Self {
        Velocity { x, y }
    }
}
