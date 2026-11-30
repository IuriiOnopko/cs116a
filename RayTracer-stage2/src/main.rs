mod ray;
mod camera;
mod film;
mod light;
mod material;
mod shape;
mod sphere;
mod plane;
mod scene;
mod render;
mod orbit;
mod viewer;
mod scene_loader;
mod scene_writer;
mod threads;

use glam::Vec3;

use camera::Camera;
use light::Light;
use material::Material;
use orbit::OrbitCamera;
use plane::Plane;
use scene::Scene;
use sphere::Sphere;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;

// diffuse colors (k_d), where each value in vec is the amount of red, green and blue, all from 0 to 1
const RED: Vec3 = Vec3::new(0.8, 0.1, 0.1);
const GREEN: Vec3 = Vec3::new(0.15, 0.6, 0.2);
const BLUE: Vec3 = Vec3::new(0.15, 0.35, 0.9);
const YELLOW: Vec3 = Vec3::new(0.85, 0.65, 0.1);
const WHITE: Vec3 = Vec3::new(0.8, 0.8, 0.8);
const GROUND: Vec3 = Vec3::new(0.5, 0.5, 0.5);

// specular color (k_s) of the shiny spheres
const SPECULAR: Vec3 = Vec3::new(0.7, 0.7, 0.7);


// light intensity
const STRONG_I: Vec3 = Vec3::new(0.8, 0.8, 0.8);
const LOW_I: Vec3 = Vec3::new(0.4, 0.4, 0.4);

/*
Pircutre Requirements: 
* First 3 images:
    * 4 spheres per image on a ground plane with different shading and light conditions
    * 2 lights
    * Demonstrate Blinn-Phong and lambert shading
* Last (4th) image:
    * 4 spheres of the same color, different shininess
*/ 

fn main() {
    // NEW: "cargo run --release -- view" opens the viewer instead of writing the images
    if std::env::args().any(|arg| arg == "view") {
        macroquad::Window::from_config(viewer::window_conf(), viewer::run());
        return;
    }

    let aspect = WIDTH as f32 / HEIGHT as f32;

    // NEW: rows are shaded on several threads (threads.rs)
    println!("rendering on {} threads ({} cores)", threads::thread_count(), threads::core_count());

    // ---------------- image 1: lambert ----------------

    // file this image is saved to
    let path = "image1-lambert.png";

    // start from an empty scene
    let mut scene = Scene::new();

    // creating a ground plane at -1.0 y (radius of spheres is 1, so it's easier to account for it once in plane)
    scene.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, Material { k_d: GROUND, k_s: Vec3::ZERO, p: 1.0 }));

    // four spheres, at 0.0 yz with different colors 
    // k_s is zero on all four, which is what makes them lambert
    scene.add(Sphere::new(Vec3::new(-4.5, 0.0, 0.0), 1.0, Material { k_d: RED, k_s: Vec3::ZERO, p: 1.0 }));
    scene.add(Sphere::new(Vec3::new(-1.5, 0.0, 0.0), 1.0, Material { k_d: GREEN, k_s: Vec3::ZERO, p: 1.0 }));
    scene.add(Sphere::new(Vec3::new(1.5, 0.0, 0.0), 1.0, Material { k_d: BLUE, k_s: Vec3::ZERO, p: 1.0 }));
    scene.add(Sphere::new(Vec3::new(4.5, 0.0, 0.0), 1.0, Material { k_d: YELLOW, k_s: Vec3::ZERO, p: 1.0 }));

    // two white lights, first - stronger intensity, second - lower
    scene.add_light(Light { pos: Vec3::new(-5.0, 10.0, 7.0), i: STRONG_I });
    scene.add_light(Light { pos: Vec3::new(10.0, 7.0, 5.0), i: LOW_I });

    // Default vfov_deg of 45.0
    // camera position chosen arbitrarily, adjusted by AI
    let camera = Camera::new(Vec3::new(0.0, 6.5, 10.5), Vec3::new(0.0, -0.5, -2.0), Vec3::Y, 45.0, aspect);


    let film = render::render(&camera, &scene, WIDTH, HEIGHT);
    film.save(path).expect("failed to save image");
    println!("wrote {path}");

    // ---------------- image 2: blinn-phong ----------------

    let path2 = "image2-blinn-phong.png";
    let mut scene2 = Scene::new();
    scene2.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, Material { k_d: GROUND, k_s: Vec3::ZERO, p: 1.0 }));

    // k_s is now SPECULAR, so it is now considered AKA no longer only diffuse term. Additionally, Phong exponenet is set to 100 or mildly shiny
    scene2.add(Sphere::new(Vec3::new(-4.5, 0.0, 0.0), 1.0, Material { k_d: RED, k_s: SPECULAR, p: 100.0 }));
    scene2.add(Sphere::new(Vec3::new(-1.5, 0.0, 0.0), 1.0, Material { k_d: GREEN, k_s: SPECULAR, p: 100.0 }));
    scene2.add(Sphere::new(Vec3::new(1.5, 0.0, 0.0), 1.0, Material { k_d: BLUE, k_s: SPECULAR, p: 100.0 }));
    scene2.add(Sphere::new(Vec3::new(4.5, 0.0, 0.0), 1.0, Material { k_d: YELLOW, k_s: SPECULAR, p: 100.0 }));

    scene2.add_light(Light { pos: Vec3::new(-5.0, 10.0, 7.0), i: STRONG_I });
    scene2.add_light(Light { pos: Vec3::new(10.0, 7.0, 5.0), i: LOW_I });

    // same camera position
    let camera = Camera::new(Vec3::new(0.0, 6.5, 10.5), Vec3::new(0.0, -0.5, -2.0), Vec3::Y, 45.0, aspect);

    let film = render::render(&camera, &scene2, WIDTH, HEIGHT);
    film.save(path2).expect("failed to save image");
    println!("wrote {path2}");

    // ---------------- image 3: colored lights ----------------

    let path3 = "image3-colored-lights.png";
    let mut scene3 = Scene::new();
    scene3.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, Material { k_d: GROUND, k_s: Vec3::ZERO, p: 1.0 }));

    // Spheres are positioned in a square, their highlight values are different 
    // Spheres with non-zero k_s are diagonal from each other  
    scene3.add(Sphere::new(Vec3::new(-1.8, 0.0, -1.8), 1.0, Material { k_d: WHITE, k_s: Vec3::ZERO, p: 1.0 }));
    scene3.add(Sphere::new(Vec3::new(1.8, 0.0, -1.8), 1.0, Material { k_d: RED, k_s: SPECULAR, p: 50.0 }));
    scene3.add(Sphere::new(Vec3::new(-1.8, 0.0, 1.8), 1.0, Material { k_d: BLUE, k_s: SPECULAR, p: 200.0 }));
    scene3.add(Sphere::new(Vec3::new(1.8, 0.0, 1.8), 1.0, Material { k_d: GREEN, k_s: Vec3::ZERO, p: 1.0 }));

    // Different intesity values are used
    // A warm (orange) light on the right and a cool (blue) light on the left, both at the same height
    scene3.add_light(Light { pos: Vec3::new(9.0, 7.0, 4.0), i: Vec3::new(1.0, 0.65, 0.3) });
    scene3.add_light(Light { pos: Vec3::new(-9.0, 7.0, 4.0), i: Vec3::new(0.3, 0.55, 1.0) });

    // camera position and target are updated
    let camera = Camera::new(Vec3::new(3.0, 7.0, 10.0), Vec3::new(0.0, -0.6, 0.0), Vec3::Y, 45.0, aspect);

    let film = render::render(&camera, &scene3, WIDTH, HEIGHT);
    film.save(path3).expect("failed to save image");
    println!("wrote {path3}");

    // ---------------- image 4: shininess ----------------

    let path4 = "image4-shininess.png";
    let mut scene4 = Scene::new();
    scene4.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, Material { k_d: GROUND, k_s: Vec3::ZERO, p: 1.0 }));

    // A row of spheres. Same color on every sphere, with different p value
    scene4.add(Sphere::new(Vec3::new(-4.5, 0.0, 0.0), 1.0, Material { k_d: BLUE, k_s: SPECULAR, p: 10.0 }));
    scene4.add(Sphere::new(Vec3::new(-1.5, 0.0, 0.0), 1.0, Material { k_d: BLUE, k_s: SPECULAR, p: 100.0 }));
    scene4.add(Sphere::new(Vec3::new(1.5, 0.0, 0.0), 1.0, Material { k_d: BLUE, k_s: SPECULAR, p: 1000.0 }));
    scene4.add(Sphere::new(Vec3::new(4.5, 0.0, 0.0), 1.0, Material { k_d: BLUE, k_s: SPECULAR, p: 10000.0 }));
    
    scene4.add_light(Light { pos: Vec3::new(-5.0, 10.0, 7.0), i: STRONG_I });
    scene4.add_light(Light { pos: Vec3::new(10.0, 7.0, 5.0), i: LOW_I });


    let camera = Camera::new(Vec3::new(0.0, 6.5, 10.5), Vec3::new(0.0, -0.5, -2.0), Vec3::Y, 45.0, aspect);

    let film = render::render(&camera, &scene4, WIDTH, HEIGHT);
    film.save(path4).expect("failed to save image");
    println!("wrote {path4}");

    // ---------------- image 5: viewer state ----------------

    let path5 = "image5-viewer.png";
    let (mut objects, lights) = scene_loader::starting_scene();
    let mut cam = OrbitCamera::home();
    let mut vfov = 45.0;
    if scene_loader::load(viewer::STATE_FILE, &mut cam, &mut vfov, &mut objects) {
        let (_, scene5) = scene_loader::build(&objects, &lights);
        let camera = Camera::new(cam.eye(), cam.pivot, Vec3::Y, vfov, aspect);

        let film = render::render(&camera, &scene5, WIDTH, HEIGHT);
        film.save(path5).expect("failed to save image");
        println!("wrote {path5}");
    } else {
        println!("skipped {path5}: no {} yet (cargo run --release -- view writes it)", viewer::STATE_FILE);
    }
}
