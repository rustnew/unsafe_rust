use std::f32::consts::PI;
use std::io::{self, Write};

// Point 3D
#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn rotate_x(&self, angle: f32) -> Self {
        let sin = angle.sin();
        let cos = angle.cos();
        Self {
            x: self.x,
            y: self.y * cos - self.z * sin,
            z: self.y * sin + self.z * cos,
        }
    }

    fn rotate_y(&self, angle: f32) -> Self {
        let sin = angle.sin();
        let cos = angle.cos();
        Self {
            x: self.x * cos + self.z * sin,
            y: self.y,
            z: -self.x * sin + self.z * cos,
        }
    }

    fn rotate_z(&self, angle: f32) -> Self {
        let sin = angle.sin();
        let cos = angle.cos();
        Self {
            x: self.x * cos - self.y * sin,
            y: self.x * sin + self.y * cos,
            z: self.z,
        }
    }
}

// Face du cube
struct Face {
    vertices: [Vec3; 4],
}

impl Face {
    fn new(v0: Vec3, v1: Vec3, v2: Vec3, v3: Vec3) -> Self {
        Self {
            vertices: [v0, v1, v2, v3],
        }
    }
}

// Cube 3D
struct Cube {
    vertices: [Vec3; 8],
    faces: [Face; 6],
}

impl Cube {
    fn new(size: f32) -> Self {
        let s = size / 2.0;
        let vertices = [
            Vec3::new(-s, -s, -s), // 0
            Vec3::new(s, -s, -s),  // 1
            Vec3::new(s, s, -s),   // 2
            Vec3::new(-s, s, -s),  // 3
            Vec3::new(-s, -s, s),  // 4
            Vec3::new(s, -s, s),   // 5
            Vec3::new(s, s, s),    // 6
            Vec3::new(-s, s, s),   // 7
        ];

        let faces = [
            // Avant
            Face::new(vertices[4], vertices[5], vertices[6], vertices[7]),
            // Arrière
            Face::new(vertices[0], vertices[3], vertices[2], vertices[1]),
            // Gauche
            Face::new(vertices[0], vertices[4], vertices[7], vertices[3]),
            // Droite
            Face::new(vertices[1], vertices[2], vertices[6], vertices[5]),
            // Haut
            Face::new(vertices[3], vertices[7], vertices[6], vertices[2]),
            // Bas
            Face::new(vertices[0], vertices[1], vertices[5], vertices[4]),
        ];

        Self { vertices, faces }
    }

    fn rotate(&mut self, angle_x: f32, angle_y: f32, angle_z: f32) {
        for vertex in &mut self.vertices {
            let rotated = vertex.rotate_x(angle_x).rotate_y(angle_y).rotate_z(angle_z);
            *vertex = rotated;
        }

        for face in &mut self.faces {
            for vertex in &mut face.vertices {
                let rotated = vertex.rotate_x(angle_x).rotate_y(angle_y).rotate_z(angle_z);
                *vertex = rotated;
            }
        }
    }
}

// Moteur de rendu
struct Renderer {
    width: usize,
    height: usize,
    buffer: Vec<char>,
    z_buffer: Vec<f32>,
}

impl Renderer {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            buffer: vec![' '; width * height],
            z_buffer: vec![-f32::INFINITY; width * height],
        }
    }

    fn clear(&mut self) {
        self.buffer.fill(' ');
        self.z_buffer.fill(-f32::INFINITY);
    }

    fn project(&self, point: Vec3, distance: f32) -> Option<(usize, usize, f32)> {
        let z = point.z + distance;
        if z <= 0.0 {
            return None;
        }

        let factor = distance / z;
        let x = (point.x * factor) + (self.width as f32 / 2.0);
        let y = (point.y * factor) + (self.height as f32 / 2.0);

        if x >= 0.0 && x < self.width as f32 && y >= 0.0 && y < self.height as f32 {
            Some((x as usize, y as usize, z))
        } else {
            None
        }
    }

    fn draw_point(&mut self, x: usize, y: usize, z: f32, c: char) {
        let index = y * self.width + x;
        if z > self.z_buffer[index] {
            self.z_buffer[index] = z;
            self.buffer[index] = c;
        }
    }

    fn draw_line(&mut self, p1: Vec3, p2: Vec3, distance: f32, c: char) {
        if let Some((x1, y1, z1)) = self.project(p1, distance) {
            if let Some((x2, y2, z2)) = self.project(p2, distance) {
                self.draw_bresenham_line(x1, y1, z1, x2, y2, z2, c);
            }
        }
    }

    fn draw_bresenham_line(&mut self, x1: usize, y1: usize, z1: f32, x2: usize, y2: usize, z2: f32, c: char) {
        let mut x1 = x1 as isize;
        let mut y1 = y1 as isize;
        let x2 = x2 as isize;
        let y2 = y2 as isize;

        let dx = (x2 - x1).abs();
        let dy = -(y2 - y1).abs();
        let sx = if x1 < x2 { 1 } else { -1 };
        let sy = if y1 < y2 { 1 } else { -1 };
        let mut err = dx + dy;

        let total_steps = (dx + dy.abs()) as f32;
        let mut current_step = 0.0;

        loop {
            if x1 >= 0 && x1 < self.width as isize && y1 >= 0 && y1 < self.height as isize {
                let z = z1 + (z2 - z1) * (current_step / total_steps);
                self.draw_point(x1 as usize, y1 as usize, z, c);
            }

            if x1 == x2 && y1 == y2 {
                break;
            }

            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x1 += sx;
            }
            if e2 <= dx {
                err += dx;
                y1 += sy;
            }
            current_step += 1.0;
        }
    }

    fn draw_cube(&mut self, cube: &Cube, distance: f32) {
        for face in &cube.faces {
            for i in 0..4 {
                let p1 = face.vertices[i];
                let p2 = face.vertices[(i + 1) % 4];
                self.draw_line(p1, p2, distance, '#');
            }
        }

        // Dessiner les sommets
        for &vertex in &cube.vertices {
            if let Some((x, y, z)) = self.project(vertex, distance) {
                self.draw_point(x, y, z, '●');
            }
        }
    }

    fn render(&self) {
        print!("\x1B[2J\x1B[1;1H"); // Clear screen
        for y in 0..self.height {
            for x in 0..self.width {
                let c = self.buffer[y * self.width + x];
                print!("{}", c);
            }
            println!();
        }
    }
}

fn main() -> io::Result<()> {
    let mut renderer = Renderer::new(80, 40);
    let mut cube = Cube::new(10.0);
    let distance = 30.0;

    let mut angle = 0.0;

    loop {
        renderer.clear();
        
        // Rotation du cube
        cube.rotate(angle * 0.5, angle * 0.8, angle * 0.3);
        
        // Rendu
        renderer.draw_cube(&cube, distance);
        renderer.render();

        // Contrôles
        println!("Press:");
        println!("  ↑/↓: Rotate X");
        println!("  ←/→: Rotate Y");
        println!("  A/Z: Rotate Z");
        println!("  Q: Quit");

        angle += 0.1;

        // Petite pause
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}