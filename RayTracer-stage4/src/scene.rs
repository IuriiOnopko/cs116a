use glam::Vec3;

use crate::light::Light;
use crate::ray::Ray;
use crate::render::BG_COLOR;
use crate::shape::{Hit, Shape};


// new struct for containing all of the shapes and lights
// dyn Shape is used to indicate that all of the struct contained, implement Shape trait
// Box is used to store pointers to the values, rather than objects themselves. This is 
// useful, since Plane and Sphere have different sizes
pub struct Scene {
  shapes: Vec<Box<dyn Shape>>,
  lights: Vec<Light>,
  background: Vec3,  // color of rays that hit nothing
}

impl Scene {
  pub fn new() -> Self {
    Self { shapes: Vec::new(), lights: Vec::new(), background: BG_COLOR }
  }

  // same idea as set_texture, stays BG_COLOR unless changed
  pub fn set_background(&mut self, color: Vec3) {
    self.background = color;
  }

  pub fn background(&self) -> Vec3 {
    self.background
  }

  // Overall, just takes the shape and stores a pointer to it. 
  // The 'static indicates the shape owns its data rather than borrowing it from somewhere else
  pub fn add<S: Shape + 'static>(&mut self, shape: S) {
    self.shapes.push(Box::new(shape));
  }

  pub fn add_light(&mut self, light: Light) {
    self.lights.push(light);
  }

  // Light getter for the shader to loop over
  pub fn lights(&self) -> &[Light] {
    &self.lights
  }

  // the nearest hit with t_min <= t <= t_max, or None, moved from render.rs and adapted to new Hit struct
  pub fn nearest_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
    let mut closest = t_max; // used for depth in hit function
    let mut nearest = None;

    // looks complicated, but overall just goes over each shape, and checks if it is hit with the ray
    for shape in &self.shapes {
      // updates t_max with closest hit, so if the closer hit exists, new is ignored
      if let Some(hit) = shape.hit(ray, t_min, closest) {
        closest = hit.t;
        nearest = Some(hit);
      }
    }

    return nearest;
  }

  // hit check for shadows (refered to Lecture 9, slide 14 for the overall function strcut)
  pub fn any_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
    for shape in &self.shapes {
      if shape.hit(ray, t_min, t_max).is_some() {
        return true;
      }
    }
    
    return false;
  }
}


// ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
#[cfg(test)]
mod tests {
  use glam::Vec3;
  use super::*;
  use crate::material::Material;
  use crate::plane::Plane;
  use crate::sphere::Sphere;

  fn assert_vec3_eq(a: Vec3, b: Vec3) {
    const EPSILON: f32 = 1e-4;
    assert!(
      a.abs_diff_eq(b, EPSILON),
      "expected {} to equal {} (within {})",
      a, b, EPSILON
    );
  }

  fn assert_f32_eq(a: f32, b: f32) {
    const EPSILON: f32 = 1e-4;
    assert!((a - b).abs() < EPSILON, "expected {} to equal {} (within {})", a, b, EPSILON);
  }

  // these tests only care about geometry, so any material will do
  fn material() -> Material {
    Material { k_d: Vec3::new(1.0, 1.0, 1.0), k_s: Vec3::ZERO, p: 1.0 }
  }

  fn sphere(c: Vec3, r: f32) -> Sphere {
    Sphere::new(c, r, material())
  }

  // ray from (0, 0, 10) looking straight down -z
  fn ray_down_z() -> Ray {
    Ray::new(Vec3::new(0.0, 0.0, 10.0), Vec3::new(0.0, 0.0, -1.0))
  }

  #[test]
  fn background_is_bg_color_until_set() {
    let mut scene = Scene::new();
    assert_vec3_eq(scene.background(), BG_COLOR);
    scene.set_background(Vec3::ZERO);
    assert_vec3_eq(scene.background(), Vec3::ZERO);
  }

  #[test]
  fn empty_scene_never_hits() {
    let scene = Scene::new();
    assert!(scene.nearest_hit(&ray_down_z(), 0.0, f32::INFINITY).is_none());
    assert!(!scene.any_hit(&ray_down_z(), 0.0, f32::INFINITY));
  }

  #[test]
  fn ray_that_misses_everything_returns_none() {
    let mut scene = Scene::new();
    scene.add(sphere(Vec3::new(5.0, 0.0, 0.0), 1.0));
    scene.add(sphere(Vec3::new(-5.0, 0.0, 0.0), 1.0));

    assert!(scene.nearest_hit(&ray_down_z(), 0.0, f32::INFINITY).is_none());
    assert!(!scene.any_hit(&ray_down_z(), 0.0, f32::INFINITY));
  }

  #[test]
  fn nearest_hit_picks_the_closest_shape_in_either_insertion_order() {
    // Two spheres on the same ray: the front one's surface is at z = 5
    // (t = 5), the back one's at z = 1 (t = 9). The front one has to win
    // whether it was added first or last - adding order is not depth
    // order.
    let front = || sphere(Vec3::new(0.0, 0.0, 4.0), 1.0);
    let back = || sphere(Vec3::ZERO, 1.0);

    let mut front_first = Scene::new();
    front_first.add(front());
    front_first.add(back());

    let mut back_first = Scene::new();
    back_first.add(back());
    back_first.add(front());

    for scene in [front_first, back_first] {
      let hit = scene.nearest_hit(&ray_down_z(), 0.0, f32::INFINITY).expect("should hit");
      assert_f32_eq(hit.t, 5.0);
      assert_vec3_eq(hit.p, Vec3::new(0.0, 0.0, 5.0));
    }
  }

  #[test]
  fn different_kinds_of_shape_are_depth_sorted_together() {
    // unit sphere resting on the ground plane y = -1
    let mut scene = Scene::new();
    scene.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, material()));
    scene.add(sphere(Vec3::ZERO, 1.0));

    // straight down over the sphere: its top (y = 1) is in front of the ground
    let over_sphere = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = scene.nearest_hit(&over_sphere, 0.0, f32::INFINITY).expect("should hit the sphere");
    assert_f32_eq(hit.t, 4.0);
    assert_vec3_eq(hit.p, Vec3::new(0.0, 1.0, 0.0));

    // straight down beside it: nothing but the ground
    let beside_sphere = Ray::new(Vec3::new(3.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = scene.nearest_hit(&beside_sphere, 0.0, f32::INFINITY).expect("should hit the ground");
    assert_f32_eq(hit.t, 6.0);
    assert_vec3_eq(hit.p, Vec3::new(3.0, -1.0, 0.0));
    assert_vec3_eq(hit.n, Vec3::Y);
  }

  #[test]
  fn nearest_hit_respects_t_max() {
    let mut scene = Scene::new();
    scene.add(sphere(Vec3::ZERO, 1.0)); // surface at t = 9

    assert!(scene.nearest_hit(&ray_down_z(), 0.0, 8.0).is_none());
    assert!(scene.nearest_hit(&ray_down_z(), 0.0, 9.5).is_some());
  }

  #[test]
  fn any_hit_ignores_shapes_beyond_t_max() {
    // The shadow ray case: a ray from the origin straight up toward a
    // light, with a sphere whose near surface is at t = 2. If the light
    // is only 1.5 away the sphere is behind it and can't block it; if
    // the light is 10 away, the sphere is in between.
    let mut scene = Scene::new();
    scene.add(sphere(Vec3::new(0.0, 3.0, 0.0), 1.0));
    let ray = Ray::new(Vec3::ZERO, Vec3::Y);

    assert!(!scene.any_hit(&ray, 0.0, 1.5));
    assert!(scene.any_hit(&ray, 0.0, 10.0));
  }

  #[test]
  fn t_min_keeps_a_ray_from_hitting_the_surface_it_starts_on() {
    // A ray leaving the top of a sphere, straight up. Its origin is on
    // the surface, so the intersection math finds a root at t ~= 0 -
    // sometimes a hair above zero from float error. A small positive
    // t_min rejects it; this is the fix for shadow acne.
    let mut scene = Scene::new();
    scene.add(sphere(Vec3::ZERO, 1.0));
    let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);

    assert!(!scene.any_hit(&ray, 1e-3, f32::INFINITY));
    assert!(scene.nearest_hit(&ray, 1e-3, f32::INFINITY).is_none());
  }

  #[test]
  fn any_hit_agrees_with_nearest_hit_on_a_blocked_ray() {
    let mut scene = Scene::new();
    scene.add(sphere(Vec3::new(5.0, 0.0, 0.0), 1.0)); // off to the side, missed
    scene.add(sphere(Vec3::ZERO, 1.0)); // in the way

    assert!(scene.any_hit(&ray_down_z(), 0.0, f32::INFINITY));
    assert!(scene.nearest_hit(&ray_down_z(), 0.0, f32::INFINITY).is_some());
  }
}
