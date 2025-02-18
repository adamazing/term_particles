use std::time;

use rand::Rng;
use term_particles::particle_system::*;
use term_particles::particle::*;
use term_particles::term;
use term_particles::utils::Velocity;

fn emission_function(ps: &ParticleSystem) -> Particle {
    let mut rng = rand::rng();
    let x = rng.random_range(-3_i32..3_i32);
    let y = rng.random_range(-3_i32..0_i32);
    let lifetime = rng.random_range(3..10);
    let velocity = Velocity::new(x as isize, y as isize);
    Particle::new(ps.origin().into(), velocity.into(), lifetime, '*')
}

fn main() {
    term::clear_screen();
    let (mut columns, mut rows) = term_size::dimensions().unwrap();
    let mut middle_col = (columns as f32 / 2_f32).floor() as usize;

    let particle_system_lifetime = 20;
    let particle_system_tick_interval = 50;

    let mut now = time::Instant::now();
    let mut ps = ParticleSystem::new(
        (middle_col, rows),
        particle_system_lifetime,
        particle_system_tick_interval,
        (columns,rows),
        50,
        Some(emission_function),
        None,
    );

    loop {
        (columns, rows) = term_size::dimensions().unwrap();
        middle_col = (columns as f32 / 2_f32).floor() as usize;
        // middle_row = (rows as f32 / 2_f32).floor() as usize;
        ps.update_emitter_position((middle_col, rows).into());
        if now.elapsed() >= ps.tick_interval() {
            term::clear_screen();
            ps.emit();
            ps.render();
            ps.update(now.elapsed());
            if ps.age() > ps.lifetime() {
                break;
            }
            now = time::Instant::now();
        }
    }



    term::move_cursor(0, rows);

    println!();
    term::unhide_cursor();
}
