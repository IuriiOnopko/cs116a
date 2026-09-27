mod ray;
mod camera;
mod film;
mod sphere;
mod render;

use glam::Vec3;

use camera::Camera;
use sphere::Sphere;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;

fn main() {
    // three spheres lined up roughly along -z so they overlap from most angles
    let scene = [
        (Sphere::new(Vec3::new(0.0, 0.0, 0.0), 1.0), (220, 50, 50)),    // red, front
        (Sphere::new(Vec3::new(0.8, 0.3, -1.5), 1.0), (50, 200, 70)),   // green, middle
        (Sphere::new(Vec3::new(-0.8, -0.2, -3.0), 1.2), (60, 90, 230)), // blue, back
    ];

    // (output file, eye, target) - each view has a different sphere in front
    let views = [
        ("front.png", Vec3::new(0.0, 0.5, 6.0), Vec3::new(0.0, 0.0, -1.5)),
        ("side.png", Vec3::new(7.0, 0.5, -1.5), Vec3::new(0.0, 0.0, -1.5)),
        ("back.png", Vec3::new(-1.0, 1.0, -9.0), Vec3::new(0.0, 0.0, -1.5)),
    ];

    let aspect = WIDTH as f32 / HEIGHT as f32;
    for (path, eye, target) in views {
        let camera = Camera::new(eye, target, Vec3::Y, 45.0, aspect);
        let film = render::render(&camera, &scene, WIDTH, HEIGHT);
        film.save(path).expect("failed to save image");
        println!("wrote {path}");
    }
}
