use term_particles::particle_system::*;

fn main() {
    let (columns, rows) = term_size::dimensions().unwrap();  // Get the terminal size in columns and rows
    let middle_column = (columns as f32 / 2_f32).floor() as usize;

    let particle_system_lifetime = 20;      // How long the particle system will live in seconds
    let particle_system_tick_interval = 50; // How often the particle system will update in milliseconds
    let maximum_particles = 75;             // How many particles should exist at any point

    let mut ps = ParticleSystem::new(
        (middle_column, rows),
        particle_system_lifetime,
        particle_system_tick_interval,
        (columns,rows),
        maximum_particles,
        None,
        None,
    );

    ps.run();
}
