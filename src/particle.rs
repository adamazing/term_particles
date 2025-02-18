use std::time;
use crate::{term, utils::*};

pub struct Particle {
    position: Point,
    velocity: Velocity,
    age: time::Duration,
    lifetime: time::Duration,
    char: char,
    update_function: Option<fn(Point, Velocity, time::Duration) -> Point>,
}

impl Particle {
    pub fn new(position: (usize, usize), velocity: (isize, isize), lifetime: usize, char: char) -> Particle {
        Particle {
            position: position.into(),
            velocity: velocity.into(),
            age: time::Duration::from_secs(0),
            lifetime: time::Duration::from_secs(lifetime as u64),
            char,
            update_function: None
        }
    }

    pub fn position(&self) -> Point {
        self.position
    }

    pub fn lifetime(&self) -> time::Duration {
        self.lifetime
    }

    pub fn age(&self) -> time::Duration {
        self.age
    }

    pub fn update(&mut self, tick: time::Duration) {
        match self.update_function {
            Some(f) => {
                self.position = f(self.position, self.velocity, self.age);
            },
            None => {
                self.position = self.position.add_velocity(self.velocity);
            }
        }
        self.age += tick;
    }

    pub fn render(&self) {
        term::print_char_at(self.position.x, self.position.y, self.char);
    }
}
