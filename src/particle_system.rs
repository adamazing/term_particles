use std::{io::{self, Write}, time};
use rand::Rng;
use crate::{term, utils::*};
use crate::particle::*;

pub struct ParticleSystem {
    origin: Point,
    particles: Vec<Particle>,
    age: time::Duration,
    lifetime: time::Duration,
    tick_interval: time::Duration,
    screen_dimensions: (usize, usize),
    max_particles: usize,
    emission_function: Option<fn(&ParticleSystem) -> Particle>,
    #[allow(dead_code)]
    update_function: Option<fn(Point, Velocity, time::Duration) -> Point>,
}

impl ParticleSystem {
    pub fn new( origin: (usize, usize),
            lifetime: usize,
            tick_interval: usize,
            screen_dimensions: (usize, usize),
            max_particles: usize,
            emission_function: Option<fn(&ParticleSystem) -> Particle>,
            update_function: Option<fn(Point, Velocity, time::Duration) -> Point>,


    ) -> ParticleSystem {
        ParticleSystem {
            origin: origin.into(),
            particles: vec![],
            age: time::Duration::from_secs(0),
            lifetime: time::Duration::from_secs(lifetime as u64),
            tick_interval: time::Duration::from_millis(tick_interval as u64),
            screen_dimensions,
            max_particles,
            emission_function,
            update_function,
        }
    }

    pub fn origin(&self) -> Point {
        self.origin
    }

    pub fn tick_interval(&self) -> time::Duration {
        self.tick_interval
    }

    pub fn lifetime(&self) -> time::Duration {
        self.lifetime
    }

    pub fn age(&self) -> time::Duration {
        self.age
    }

    pub fn emit(&mut self) {
        match self.emission_function {
            Some(f) => {
                while self.particles.len() <= self.max_particles {
                    self.particles.push(f(self));
                }
            },
            None => {
                while self.particles.len() <= self.max_particles {
                    self.particles.push(self.default_emitter());
                }
            }
        }
    }

    pub fn update_emitter_position(&mut self, new_position: Point) {
        self.origin = new_position;
    }


    pub fn update(&mut self, tick: time::Duration) {
        for particle in self.particles.iter_mut() {
            particle.update(tick);
        }
        self.particles.retain(|particle|
            particle.age() < particle.lifetime() &&
            particle.position().x > 0 &&
            particle.position().x < self.screen_dimensions.0 &&
            particle.position().y < self.screen_dimensions.1 &&
            particle.position().y > 0

        );
        self.age += tick;
    }

    fn default_emitter(&self) -> Particle {
        let mut rng = rand::rng();
        let x = rng.random_range(-3_i32..3_i32);
        let y = rng.random_range(-3_i32..0_i32);
        let lifetime = rng.random_range(3..10);
        let velocity = Velocity::new(x as isize, y as isize);
        Particle::new(self.origin.into(), velocity.into(), lifetime, '.')
    }

    pub fn render(&self) {
        for particle in self.particles.iter() {
            particle.render();
        }
        io::stdout().flush().unwrap();
    }

    pub fn run(&mut self) {
        term::clear_screen();
        let mut now = time::Instant::now();
        loop {
            if now.elapsed() >= self.tick_interval {
                term::clear_screen();
                self.emit();
                self.render();
                self.update(now.elapsed());
                if self.age > self.lifetime {
                    break;
                }
                now = time::Instant::now();
            }
        }

        term::move_cursor(0, self.screen_dimensions.1);
        println!();
        term::unhide_cursor();
    }
}
