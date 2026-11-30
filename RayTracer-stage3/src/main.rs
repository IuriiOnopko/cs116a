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
mod polymesh; // NEW: stage 3 mesh
mod obj;      // NEW: stage 3 .obj reader

use std::path::Path;

use glam::Vec3;

use camera::Camera;
use light::Light;
use material::Material;
use obj::load_obj;
use plane::Plane;
use polymesh::Polymesh;
use scene::Scene;
use shape::Shape; // NEW: needed for transform_mut on the meshes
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
    let aspect = WIDTH as f32 / HEIGHT as f32;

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

    // ---------------- image 5: pyramid (hard edges) ----------------
    // NEW: stage 3 images start here

    let path5 = "image5-pyramid.png";
    let mut scene5 = Scene::new();
    scene5.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, Material { k_d: GROUND, k_s: Vec3::ZERO, p: 1.0 }));

    // hardcoded pyramid, every face has its own normal so the edges stay sharp
    let mut pyramid = Polymesh::pyramid(Material { k_d: YELLOW, k_s: Vec3::ZERO, p: 1.0 });
    pyramid.transform_mut().set_translate(Vec3::new(0.0, -1.0, 0.0)); // base on the ground
    pyramid.transform_mut().set_rotation(Vec3::new(0.0, 30f32.to_radians(), 0.0)); // turned so two sides face the camera
    pyramid.transform_mut().set_scale(Vec3::splat(2.0));
    scene5.add(pyramid);

    scene5.add_light(Light { pos: Vec3::new(-5.0, 10.0, 7.0), i: STRONG_I });
    scene5.add_light(Light { pos: Vec3::new(10.0, 7.0, 5.0), i: LOW_I });

    let camera = Camera::new(Vec3::new(0.0, 4.0, 9.0), Vec3::new(0.0, 0.3, 0.0), Vec3::Y, 45.0, aspect);

    let film = render::render(&camera, &scene5, WIDTH, HEIGHT);
    film.save(path5).expect("failed to save image");
    println!("wrote {path5}");

    // ---------------- image 6: connected triangles (smooth edges) ----------------

    let path6 = "image6-smooth-triangles.png";
    let mut scene6 = Scene::new();
    scene6.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, Material { k_d: GROUND, k_s: Vec3::ZERO, p: 1.0 }));

    // same 12 triangles twice, left one with face normals (flat), right one with vertex normals (smooth)
    let mut flat = Polymesh::curved_strip(Material { k_d: BLUE, k_s: SPECULAR, p: 50.0 }, false);
    flat.transform_mut().set_translate(Vec3::new(-1.6, -1.0, 0.0));
    scene6.add(flat);
    let mut smooth = Polymesh::curved_strip(Material { k_d: BLUE, k_s: SPECULAR, p: 50.0 }, true);
    smooth.transform_mut().set_translate(Vec3::new(1.6, -1.0, 0.0));
    scene6.add(smooth);

    // lights about as high as the camera, so the highlights land on the strips (their normals are all horizontal)
    scene6.add_light(Light { pos: Vec3::new(-4.0, 2.5, 8.0), i: STRONG_I });
    scene6.add_light(Light { pos: Vec3::new(6.0, 3.0, 6.0), i: LOW_I });

    let camera = Camera::new(Vec3::new(0.0, 1.5, 8.0), Vec3::new(0.0, 0.0, 0.0), Vec3::Y, 45.0, aspect);

    let film = render::render(&camera, &scene6, WIDTH, HEIGHT);
    film.save(path6).expect("failed to save image");
    println!("wrote {path6}");

    // ---------------- image 7: suzanne ----------------

    let path7 = "image7-suzanne.png";
    let mut scene7 = Scene::new();
    scene7.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, Material { k_d: GROUND, k_s: Vec3::ZERO, p: 1.0 }));

    // Suzanne, blender's mascot, used blender orange color
    let mut suzanne = load_obj("models/suzanne.obj", Material { k_d: Vec3::new(0.9, 0.45, 0.1), k_s: SPECULAR, p: 50.0 }); 
    suzanne.transform_mut().set_translate(Vec3::new(0.0, 0.5, 0.0)); // to avoid chin clipping into the ground
    suzanne.transform_mut().set_rotation(Vec3::new(0.0, 20f32.to_radians(), 0.0));
    suzanne.transform_mut().set_scale(Vec3::splat(1.5));
    scene7.add(suzanne);

    scene7.add_light(Light { pos: Vec3::new(-5.0, 10.0, 7.0), i: STRONG_I });
    scene7.add_light(Light { pos: Vec3::new(10.0, 7.0, 5.0), i: LOW_I });

    let camera = Camera::new(Vec3::new(0.0, 1.8, 6.5), Vec3::new(0.0, 0.4, 0.0), Vec3::Y, 45.0, aspect);

    let film = render::render(&camera, &scene7, WIDTH, HEIGHT);
    film.save(path7).expect("failed to save image");
    println!("wrote {path7}");

    // ---------------- images 8-10: blender scene, 3 camera angles ----------------

    // IMPORTANT INFROMATION ABOUT VASE, THAT I COULDN'T FIT IN VIDEO PRESENTATION
    // after smoothing was done, and extra polygons were generated a lot of time has passed,
    // with me having already saved and closed blender between sessions.
    // Once I started putting together the scene I noticed the polygon count was enormous, and had to save it with
    // decimate modifier and manually merging the bottom of the vase. I considered redoing it, but
    // I felt like the result was actually kind of nice, with texture being rather intersting for the
    // RayTracer
    let vase_path = "models/vase.obj";
    let table_path = "models/table.obj";
    let backdrop_path = "models/backdrop.obj";

    // checking imports
    let vase_found = Path::new(vase_path).exists();
    let table_found = Path::new(table_path).exists();
    let backdrop_found = Path::new(backdrop_path).exists();
    if !vase_found || !table_found || !backdrop_found {
        println!("skipped images 8-10, export vase.obj, table.obj and backdrop.obj from blender into models/ first");
        return;
    }

    let mut scene8 = Scene::new();
    scene8.add(load_obj(vase_path, Material { k_d: Vec3::new(0.06, 0.5, 0.52), k_s: Vec3::splat(0.6), p: 80.0 }));    // glossy teal glaze (for vase)
    scene8.add(load_obj(table_path, Material { k_d: Vec3::new(0.6, 0.36, 0.18), k_s: Vec3::splat(0.2), p: 25.0 }));   // satin wood (for table)
    // warm grey, kept darker than the table, has no light falloff k_s set to zero (for backdrop)
    scene8.add(load_obj(backdrop_path, Material { k_d: Vec3::new(0.55, 0.53, 0.5), k_s: Vec3::ZERO, p: 1.0 }));

    // warm key light where blender's point light is, its watts don't carry over so the intensity is picked by eye
    scene8.add_light(Light { pos: Vec3::new(3.328, 4.404, -1.352), i: Vec3::new(0.9, 0.75, 0.55) });
    // cool fill from above the front of the table, so the key light's shadows aren't black
    scene8.add_light(Light { pos: Vec3::new(0.0, 9.0, 3.0), i: Vec3::new(0.32, 0.36, 0.5) });
    // violet light low on the left of the table, grazing the wall
    scene8.add_light(Light { pos: Vec3::new(-6.5, 1.5, 4.5), i: Vec3::new(0.4, 0.12, 0.5) });

    // asked AI for calculations!
    // blender renders this scene at 1920x1080, so these images are 16:9 too
    // its 42.7 mm lens on a 36 mm wide sensor -> 45.7 degrees across -> 26.7 degrees up and down 
    const SCENE_WIDTH: u32 = 1280;
    const SCENE_HEIGHT: u32 = 720;
    const SCENE_VFOV: f32 = 26.69;
    let scene_aspect = SCENE_WIDTH as f32 / SCENE_HEIGHT as f32;

    // (eye, target) for each image
    let angles = [
        (Vec3::new(1.218, 4.607, 3.386), Vec3::new(-2.867, 3.130, 0.909)), // blender's camera, target = 5 units ahead of it
        (Vec3::new(2.5, 4.6, 0.0), Vec3::new(-3.0, 3.0, 0.0)),             // straight at the wall, level with the vase
        (Vec3::new(2.0, 7.0, -0.2), Vec3::new(-3.0, 2.7, -0.23)),          // high, from the front, looking down
    ];

    for (k, (eye, target)) in angles.into_iter().enumerate() {
        let path = format!("image{}-scene-angle{}.png", k + 8, k + 1);
        let camera = Camera::new(eye, target, Vec3::Y, SCENE_VFOV, scene_aspect);

        let film = render::render(&camera, &scene8, SCENE_WIDTH, SCENE_HEIGHT);
        film.save(&path).expect("failed to save image");
        println!("wrote {path}");
    }
}
