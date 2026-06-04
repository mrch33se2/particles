use minifb::{Key, Window, WindowOptions};
use rand::Rng;

const WIDTH: usize = 1600;
const HEIGHT: usize = 1200;

const COLORS: [u32; 2] = [0x00FF0000, 0x0000FF00];
const SIZE: f64 = 9.0;
const PARTICLE_COUNT: u32 = 500;

#[derive(Clone)]
struct Particle {
    pos: [f64; 2],
    velocity: [f64; 2],
    color: u32,
    min_radius: Vec<f64>,
    max_radius: Vec<f64>,
    forces: Vec<f64>,
}

trait ParticleVector {
    fn pmove(&mut self);
    fn colliding(&self, particle: &Particle) -> Option<&Particle>;
}

impl ParticleVector for Vec<Particle> {
    fn pmove(&mut self) {
        let snapshot = self.clone();
        for particle in self.iter_mut() {
            particle.pmove(&snapshot);
        }
    }
    fn colliding(&self, particle: &Particle) -> Option<&Particle> {
        for p in self {
            if p.dist(particle) <= SIZE * 2.0 { return Some(p); }
        }
        None
    }
}

impl Particle {
    fn pmove(&mut self, particles: &Vec<Particle>) {
        if self.pos[0] + self.velocity[0] + SIZE >= (WIDTH - 1) as f64 {
            self.pos[0] = (WIDTH - 1) as f64 - SIZE
        } else if self.pos[0] + self.velocity[0] - SIZE <= 0.0 {
            self.pos[0] = 0.0 + SIZE
        } else {
            self.pos[0] += self.velocity[0]
        }

        if self.pos[1] + self.velocity[1] + SIZE >= (HEIGHT - 1) as f64 {
            self.pos[1] = (HEIGHT - 1) as f64 - SIZE
        } else if self.pos[1] + self.velocity[1] - SIZE <= 0.0 {
            self.pos[1] = 0.0 + SIZE
        } else {
            self.pos[1] += self.velocity[1]
        }

        match particles.colliding(&self) {
            Some(other_particle) => {
                let distance: f64 = self.dist(other_particle);
                let intersection_distance: f64 = distance - (2.0 * SIZE);
                let ratio: f64 = intersection_distance / distance;
                self.pos[0] += (self.pos[0] - other_particle.pos[0]) * ratio;
                self.pos[1] += (self.pos[1] - other_particle.pos[1]) * ratio;
            }
            None => return,
        }
    }
    fn dist(&self, particle: &Particle) -> f64 {
        ((self.pos[0] - particle.pos[0]).powi(2) + (self.pos[1] - particle.pos[1]).powi(2)).sqrt()
    }
}

trait BufferVector {
    fn draw_pixel (&mut self, pos: [f64; 2], color: u32);
    fn draw (&mut self, particles: &Vec<Particle>);
}

impl BufferVector for Vec<u32> { 
    fn draw_pixel (&mut self, pos: [f64; 2], color: u32) { 
        self[(pos[1].round() as i64 * WIDTH as i64 + pos[0].round() as i64) as usize] = color;
    }
    fn draw (&mut self, particles: &Vec<Particle>) {
        for particle in particles {
            let size: i32 = SIZE as i32;

            for x in -size..size+1 {
                for y in -size..size+1 {
                    let x: f64 = x as f64;
                    let y: f64 = y as f64;
                    if x.powf(2.0) + y.powf(2.0) <= (SIZE + 0.5).powf(2.0) {
                        self.draw_pixel([particle.pos[0]+y, particle.pos[1]+x], particle.color);
                    }
                }
            }
        }
    }
}


fn main() {
    let mut default_particles: Vec<Particle> = Vec::new();

    let mut rng:rand::prelude::ThreadRng = rand::thread_rng();
    for color in COLORS {
        // Create Each Color Particle
        let mut p: Particle = Particle { pos: [0.0, 0.0], velocity: [0.0, 0.0], color, min_radius: Vec::new(), max_radius: Vec::new(), forces: Vec::new() };
        for _ in COLORS {
            // Add Radii And Forces Randomly
            p.min_radius.push(rng.r#gen::<f64>() * 20.0);
            p.max_radius.push(rng.r#gen::<f64>() * 60.0);
            while p.max_radius.last() <= p.min_radius.last() { p.max_radius.pop(); p.max_radius.push(rng.r#gen::<f64>() * 60.0); }
            p.forces.push((rng.r#gen::<f64>() - 0.5) * 8.0);
        }
        default_particles.push(p);
    }

    let mut particles: Vec<Particle> = Vec::new();

    let total: u32 = PARTICLE_COUNT;
    let mut extra: u32 = total % (COLORS).len() as u32;
    for base in default_particles {
        #[allow(unused_parens)]
        for _ in ( if extra == 0 { 0..total/(COLORS).len() as u32 } else { 0..total/(COLORS).len() as u32 + 1 } ) { 
            // Create Particle
            let mut p: Particle = Particle { pos: [rng.r#gen::<f64>() * WIDTH as f64, rng.r#gen::<f64>() * HEIGHT as f64], ..base.clone() };
            while particles.colliding(&p).is_some() { p.pos = [rng.r#gen::<f64>() * WIDTH as f64, rng.r#gen::<f64>() * HEIGHT as f64] };
            particles.push(p);
        }
        extra -= if extra == 0 { 0 } else { 1 }
    }

    // Pixel buffer: one u32 per pixel, packed as 0x00RRGGBB.
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    let mut window = Window::new(
        "Particles",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .expect("failed to create window");

    // Limit to ~60 fps so we don't peg a CPU core.
    window.set_target_fps(60);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Clear to black each frame.
        for pixel in buffer.iter_mut() {
            *pixel = 0x00000000;
        }

        particles.pmove();
        buffer.draw(&particles);

        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .expect("failed to update window");
    }
}