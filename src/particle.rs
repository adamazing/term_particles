use std::time;
use crate::{term, utils::*};

pub struct Particle {
    position: Point,
    velocity: Velocity,
    age: time::Duration,
    lifetime: time::Duration,
    char: char,
    update_function: Option<fn(&mut Particle, time::Duration) -> Point>,
}

impl Particle {
    pub fn new(position: (usize, usize), velocity: (isize, isize), lifetime: usize, char: char) -> Particle {
        Particle {
            position: position.into(),
            velocity: velocity.into(),
            age: time::Duration::from_secs(0),
            lifetime: time::Duration::from_secs(lifetime as u64),
            char,
            update_function: None,
        }
    }

    pub fn set_update_function(&mut self, f: fn(&mut Particle, time::Duration) -> Point) {
        self.update_function = Some(f);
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
                self.position = f(self, tick);
            },
            None => {
                self.position = self.default_update_function(self.position, self.velocity, self.age);
            }
        }
        self.age += tick;
    }

    pub fn default_update_function(&self, position: Point, velocity: Velocity, _age: time::Duration) -> Point {
        position.add_velocity(velocity)
    }

    pub fn render(&self) {
        term::print_char_at(self.position.x, self.position.y, self.char);
    }
}
