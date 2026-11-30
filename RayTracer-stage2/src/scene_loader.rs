use glam::Vec3;

use crate::light::Light;
use crate::material::Material;
use crate::orbit::OrbitCamera;
use crate::plane::Plane;
use crate::scene::Scene;
use crate::shape::Shape;
use crate::sphere::Sphere;

// reads the viewer's save file (scene_writer.rs writes it) and builds the Scene from it

// objects the viewer can move. Scene keeps its shapes private, so the viewer keeps this list
// and rebuilds the shapes from it whenever something moves
pub enum Kind {
  Sphere(f32), // radius
  Plane(Vec3), // unit normal
}

pub struct Object {
  pub kind: Kind,
  pub pos: Vec3, // sphere center / point on the plane
  pub k_d: Vec3,
  pub k_s: Vec3,
  pub p: f32,
}

impl Object {
  fn material(&self) -> Material {
    Material { k_d: self.k_d, k_s: self.k_s, p: self.p }
  }

  pub fn name(&self) -> &'static str {
    match self.kind {
      Kind::Sphere(_) => "sphere",
      Kind::Plane(_) => "plane",
    }
  }
}

// image 3 scene from main.rs
pub fn starting_scene() -> (Vec<Object>, Vec<Light>) {
  let objects = vec![
    Object { kind: Kind::Plane(Vec3::Y), pos: Vec3::new(0.0, -1.0, 0.0), k_d: crate::GROUND, k_s: Vec3::ZERO, p: 1.0 },
    Object { kind: Kind::Sphere(1.0), pos: Vec3::new(-1.8, 0.0, -1.8), k_d: crate::WHITE, k_s: Vec3::ZERO, p: 1.0 },
    Object { kind: Kind::Sphere(1.0), pos: Vec3::new(1.8, 0.0, -1.8), k_d: crate::RED, k_s: crate::SPECULAR, p: 50.0 },
    Object { kind: Kind::Sphere(1.0), pos: Vec3::new(-1.8, 0.0, 1.8), k_d: crate::BLUE, k_s: crate::SPECULAR, p: 200.0 },
    Object { kind: Kind::Sphere(1.0), pos: Vec3::new(1.8, 0.0, 1.8), k_d: crate::GREEN, k_s: Vec3::ZERO, p: 1.0 },
  ];
  let lights = vec![
    Light { pos: Vec3::new(9.0, 7.0, 4.0), i: Vec3::new(1.0, 0.65, 0.3) },
    Light { pos: Vec3::new(-9.0, 7.0, 4.0), i: Vec3::new(0.3, 0.55, 1.0) },
  ];
  (objects, lights)
}

// loads the saved camera and object positions, false if there's no file yet
pub fn load(path: &str, cam: &mut OrbitCamera, vfov: &mut f32, objects: &mut [Object]) -> bool {
  match std::fs::read_to_string(path) {
    Ok(text) => {
      apply_state(&text, cam, vfov, objects);
      true
    }
    Err(_) => false,
  }
}

// "x y z" -> Vec3, None unless exactly three numbers parse
fn read_vec3<'a>(words: impl Iterator<Item = &'a str>) -> Option<Vec3> {
  let v: Vec<f32> = words.map(|s| s.parse().ok()).collect::<Option<_>>()?;
  if v.len() == 3 { Some(Vec3::new(v[0], v[1], v[2])) } else { None }
}

// same, for one number
fn read_f32<'a>(mut words: impl Iterator<Item = &'a str>) -> Option<f32> {
  let value = words.next()?.parse().ok()?;
  if words.next().is_none() { Some(value) } else { None }
}

// applies the save file (format in scene_writer.rs). lines that don't fit are skipped, so a
// broken file can't stop the viewer from starting
pub fn apply_state(text: &str, cam: &mut OrbitCamera, vfov: &mut f32, objects: &mut [Object]) {
  let mut eye = None;
  for line in text.lines() {
    let mut words = line.split_whitespace();
    match words.next() {
      Some("eye") => eye = read_vec3(words).or(eye),
      Some("pivot") => cam.pivot = read_vec3(words).unwrap_or(cam.pivot),
      // kept between 1 and 179 in case the file was edited by hand
      Some("vfov") => *vfov = read_f32(words).unwrap_or(*vfov).clamp(1.0, 179.0),
      Some("object") => {
        let index = words.next().and_then(|s| s.parse::<usize>().ok());
        let kind = words.next();
        if let (Some(i), Some(kind), Some(pos)) = (index, kind, read_vec3(words)) {
          if let Some(o) = objects.get_mut(i) {
            if o.name() == kind {
              o.pos = pos;
            }
          }
        }
      }
      _ => {} // blank or unknown lines
    }
  }
  // eye goes last, once the pivot is known (lines can come in any order)
  if let Some(eye) = eye {
    cam.set_eye(eye);
  }
}

// adds the objects and lights to a new Scene. shapes is a second copy of the objects for clicks
// and pixel ids, since Scene::nearest_hit doesn't say which shape was hit
pub fn build(objects: &[Object], lights: &[Light]) -> (Vec<Box<dyn Shape>>, Scene) {
  let mut shapes: Vec<Box<dyn Shape>> = Vec::new();
  let mut scene = Scene::new();
  for o in objects {
    match o.kind {
      Kind::Sphere(r) => {
        shapes.push(Box::new(Sphere::new(o.pos, r, o.material())));
        scene.add(Sphere::new(o.pos, r, o.material()));
      }
      Kind::Plane(n) => {
        shapes.push(Box::new(Plane::new(o.pos, n, o.material())));
        scene.add(Plane::new(o.pos, n, o.material()));
      }
    }
  }
  for l in lights {
    scene.add_light(Light { pos: l.pos, i: l.i });
  }
  (shapes, scene)
}

// only the lights, no objects, so shade_pixel's shadow rays never hit anything (preview without shadows)
pub fn lights_only(lights: &[Light]) -> Scene {
  let mut scene = Scene::new();
  for l in lights {
    scene.add_light(Light { pos: l.pos, i: l.i });
  }
  scene
}


// ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
#[cfg(test)]
mod tests {
  use super::*;
  use crate::material::shade_pixel;
  use crate::ray::Ray;
  use crate::render::EPS;

  fn assert_vec3_eq(a: Vec3, b: Vec3) {
    const EPSILON: f32 = 1e-3; // the save file keeps 4 decimals
    assert!(
      a.abs_diff_eq(b, EPSILON),
      "expected {} to equal {} (within {})",
      a, b, EPSILON
    );
  }

  // temp file, unique to this test run
  fn temp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cs116a-{}-{}.txt", name, std::process::id()))
  }

  #[test]
  fn build_adds_every_object_to_the_scene_where_it_now_is() {
    let (mut objects, lights) = starting_scene();
    objects[1].pos = Vec3::new(0.0, 5.0, 0.0); // lift the white sphere off the ground
    let (shapes, scene) = build(&objects, &lights);

    assert_eq!(shapes.len(), objects.len());
    assert_eq!(scene.lights().len(), lights.len());

    // straight down hits its top at y = 6
    let down = Ray::new(Vec3::new(0.0, 10.0, 0.0), -Vec3::Y);
    let hit = scene.nearest_hit(&down, EPS, f32::INFINITY).expect("the lifted sphere");
    assert!((hit.p.y - 6.0).abs() < 1e-3);

    // its old place is empty, down to the ground at y = -1
    let old = Ray::new(Vec3::new(-1.8, 10.0, -1.8), -Vec3::Y);
    let hit = scene.nearest_hit(&old, EPS, f32::INFINITY).expect("the ground");
    assert!((hit.p.y + 1.0).abs() < 1e-3);
  }

  #[test]
  fn lights_only_shades_like_the_scene_without_the_shadows() {
    let (objects, lights) = starting_scene();
    let (_, scene) = build(&objects, &lights);
    let unshadowed = lights_only(&lights);
    assert_eq!(unshadowed.lights().len(), lights.len());

    // ground point in the white sphere's shadow from the warm light, seen from the front
    let warm = &lights[0];
    let center = objects[1].pos;
    let p = center + (center - warm.pos) / (warm.pos.y - center.y);
    let eye = Vec3::new(p.x, 10.0, 10.0);
    let ray = Ray::new(eye, p - eye);
    let hit = scene.nearest_hit(&ray, EPS, f32::INFINITY).expect("the ground");
    assert_vec3_eq(hit.p, p);

    // preview adds back exactly the warm light's diffuse term (ground has no k_s)
    let full = shade_pixel(&scene, &ray, &hit);
    let preview = shade_pixel(&unshadowed, &ray, &hit);
    let warm_diffuse = objects[0].k_d * warm.i * Vec3::Y.dot((warm.pos - p).normalize());
    assert!((preview - full).abs_diff_eq(warm_diffuse, 1e-4), "preview {preview}, full {full}");
  }

  #[test]
  fn load_pulls_the_camera_and_positions_from_a_file() {
    let path = temp_path("load-test");
    // the eye 3 above and 4 in front of the pivot: dist 5, yaw 0
    std::fs::write(&path, "eye 1 5 7\npivot 1 2 3\nvfov 30\nobject 3 sphere 4 0 -4\n").unwrap();

    let (mut objects, _) = starting_scene();
    let mut cam = OrbitCamera::home();
    let mut vfov = 45.0;
    let loaded = load(path.to_str().unwrap(), &mut cam, &mut vfov, &mut objects);
    std::fs::remove_file(&path).ok();

    assert!(loaded);
    assert_vec3_eq(cam.pivot, Vec3::new(1.0, 2.0, 3.0));
    assert_vec3_eq(cam.eye(), Vec3::new(1.0, 5.0, 7.0));
    assert!(cam.yaw.abs() < 1e-4);
    assert!((cam.pitch - (3.0f32 / 5.0).asin()).abs() < 1e-4);
    assert!((cam.dist - 5.0).abs() < 1e-4);
    assert_eq!(vfov, 30.0);
    assert_vec3_eq(objects[3].pos, Vec3::new(4.0, 0.0, -4.0));
  }

  #[test]
  fn the_eye_is_placed_after_the_pivot_whatever_the_line_order() {
    let (mut objects, _) = starting_scene();
    let mut cam = OrbitCamera::home();
    let mut vfov = 45.0;
    apply_state("eye 1 5 7\npivot 1 2 3\n", &mut cam, &mut vfov, &mut objects);
    let eye_first = cam.eye();

    let mut cam = OrbitCamera::home();
    apply_state("pivot 1 2 3\neye 1 5 7\n", &mut cam, &mut vfov, &mut objects);
    assert_vec3_eq(cam.eye(), eye_first);
    assert_vec3_eq(cam.eye(), Vec3::new(1.0, 5.0, 7.0));
  }

  #[test]
  fn no_file_means_nothing_changes() {
    let (mut objects, _) = starting_scene();
    let mut cam = OrbitCamera::home();
    let mut vfov = 45.0;
    let path = temp_path("this-file-does-not-exist");

    assert!(!load(path.to_str().unwrap(), &mut cam, &mut vfov, &mut objects));
    assert_vec3_eq(cam.eye(), OrbitCamera::home().eye());
    assert_eq!(vfov, 45.0);
    let (start, _) = starting_scene();
    for (a, b) in objects.iter().zip(&start) {
      assert_vec3_eq(a.pos, b.pos);
    }
  }

  #[test]
  fn lines_that_do_not_fit_are_skipped() {
    let (mut objects, _) = starting_scene();
    let mut cam = OrbitCamera::home();
    let mut vfov = 45.0;
    let text = "\
      object 1 plane 5 5 5\n\
      object 9 sphere 1 1 1\n\
      object 2 sphere 1 2\n\
      pivot 1 2\n\
      eye 1 2 3 4\n\
      vfov a\n";
    apply_state(text, &mut cam, &mut vfov, &mut objects);

    // wrong kind, no object 9, missing numbers, bad camera lines: nothing moves
    let (start, _) = starting_scene();
    for (a, b) in objects.iter().zip(&start) {
      assert_vec3_eq(a.pos, b.pos);
    }
    assert_vec3_eq(cam.eye(), OrbitCamera::home().eye());
    assert_eq!(vfov, 45.0);
  }

  #[test]
  fn camera_numbers_out_of_range_are_clamped_like_the_mouse_does() {
    let (mut objects, _) = starting_scene();
    let mut cam = OrbitCamera::home();
    let mut vfov = 45.0;
    // straight above and far away, vfov past 180
    apply_state("eye 0 500 0\nvfov 400\n", &mut cam, &mut vfov, &mut objects);

    assert_eq!(cam.pitch, 1.5);
    assert_eq!(cam.dist, 60.0);
    assert_eq!(vfov, 179.0);
  }
}
