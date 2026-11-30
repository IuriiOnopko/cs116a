use glam::Vec3;

use crate::material::Material;
use crate::shape::{LocalHit, Shape, Transform};

// Plane is still originally defined by a point and normal, however, translation (point on plane) is now contained within Transform
pub struct Plane {
  transform: Transform,
  n: Vec3, // unit normal
  material: Material,
}

impl Plane {
  // uses a for Tranform struct and stores the rest
  pub fn new(a: Vec3, n: Vec3, material: Material) -> Self {
    let mut transform = Transform::identity();
    transform.set_translate(a);
    Self { transform, n: n.normalize(), material }
  }
}

// uses trait Shape on Plane struct
impl Shape for Plane {
  fn transform(&self) -> &Transform {
    &self.transform
  }

  fn transform_mut(&mut self) -> &mut Transform {
    &mut self.transform
  }

  fn material(&self) -> &Material {
    &self.material
  }

  // Plane's hit_local equation from lecture 7 slide 11
  // fn values -> (ray's origin shifted by plane's translation (a), ray's direction, behind check value, too far check value)
  fn hit_local(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<LocalHit> {
    let a = Vec3::ZERO; // guranteed point on the plane after subtracting its translation (done in shape.rs)


    let denom = d.dot(self.n);
    if denom.abs() < 1e-6 { return None; }      // parallel to the plane
    let t = (a - e).dot(self.n) / denom;   // the whole solution
    if t < t_min || t > t_max { return None; }  // behind us, or too far
    Some(LocalHit { t, n: self.n })
  }
}


// ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
#[cfg(test)]
mod tests {
  use super::*;
  use crate::ray::Ray;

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

  // ground plane at height y, facing up
  fn ground(y: f32) -> Plane {
    Plane::new(Vec3::new(0.0, y, 0.0), Vec3::Y, material())
  }

  #[test]
  fn ray_straight_down_hits_the_ground() {
    let plane = ground(-1.0);
    let ray = Ray::new(Vec3::new(2.0, 3.0, -4.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("ray aimed at the ground should hit");

    assert_f32_eq(hit.t, 4.0);
    assert_vec3_eq(hit.p, Vec3::new(2.0, -1.0, -4.0));
    assert_vec3_eq(hit.n, Vec3::Y);
  }

  #[test]
  fn slanted_ray_hits_where_it_crosses_the_plane() {
    // 45 degrees down from (0, 1, 0): drops 1 while moving 1 in x, so it
    // lands at (1, 0, 0) after travelling sqrt(2).
    let plane = ground(0.0);
    let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, -1.0, 0.0));
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit");

    assert_f32_eq(hit.t, 2.0f32.sqrt());
    assert_vec3_eq(hit.p, Vec3::new(1.0, 0.0, 0.0));
    assert_vec3_eq(hit.n, Vec3::Y);
  }

  #[test]
  fn ray_parallel_to_the_plane_returns_none() {
    // d . n == 0: the ray never gets any closer to the plane, and
    // dividing by it would give an infinite t.
    let plane = ground(0.0);
    let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::X);
    assert!(plane.hit(&ray, 0.0, f32::INFINITY).is_none());
  }

  #[test]
  fn ray_pointing_away_from_the_plane_returns_none() {
    // the line does cross the plane, but behind the ray origin (t < 0)
    let plane = ground(0.0);
    let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
    assert!(plane.hit(&ray, 0.0, f32::INFINITY).is_none());
  }

  #[test]
  fn t_range_clips_the_hit() {
    let plane = ground(0.0);
    let ray = Ray::new(Vec3::new(0.0, 4.0, 0.0), Vec3::new(0.0, -1.0, 0.0)); // hits at t = 4

    assert!(plane.hit(&ray, 0.0, 3.0).is_none()); // beyond t_max
    assert!(plane.hit(&ray, 5.0, f32::INFINITY).is_none()); // before t_min
    assert!(plane.hit(&ray, 0.0, 4.5).is_some());
  }

  #[test]
  fn normal_argument_turns_the_plane_into_a_wall() {
    // facing +x through (-3, 0, 0): a wall on the left
    let plane = Plane::new(Vec3::new(-3.0, 0.0, 0.0), Vec3::X, material());
    let ray = Ray::new(Vec3::new(0.0, 1.0, 2.0), Vec3::new(-1.0, 0.0, 0.0));
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit the wall");

    assert_f32_eq(hit.t, 3.0);
    assert_vec3_eq(hit.p, Vec3::new(-3.0, 1.0, 2.0));
    assert_vec3_eq(hit.n, Vec3::X);
  }

  #[test]
  fn tilted_plane_passes_through_its_point_with_its_normal() {
    let p0 = Vec3::new(1.0, 2.0, 3.0);
    let n = Vec3::new(1.0, 2.0, -1.0).normalize();
    let plane = Plane::new(p0, n, material());

    // start 5 units off the plane along its normal and aim back at a
    // point on the plane that isn't p0
    let on_plane = p0 + 2.0 * n.cross(Vec3::Y).normalize();
    let ray = Ray::new(on_plane + 5.0 * n, -n);
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit");

    assert_f32_eq(hit.t, 5.0);
    assert_vec3_eq(hit.p, on_plane);
    assert_vec3_eq(hit.n, n);
  }

  #[test]
  fn normal_argument_does_not_have_to_be_unit_length() {
    let plane = Plane::new(Vec3::ZERO, Vec3::new(0.0, 5.0, 0.0), material());
    let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit");

    assert_f32_eq(hit.t, 2.0);
    assert_vec3_eq(hit.n, Vec3::Y);
  }

  #[test]
  fn plane_facing_straight_down_works_as_a_ceiling() {
    // normal -y through (0, 3, 0): a ceiling, seen from underneath
    let plane = Plane::new(Vec3::new(0.0, 3.0, 0.0), Vec3::NEG_Y, material());
    let ray = Ray::new(Vec3::new(1.0, 0.0, 1.0), Vec3::Y);
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit the ceiling");

    assert_f32_eq(hit.t, 3.0);
    assert_vec3_eq(hit.p, Vec3::new(1.0, 3.0, 1.0));
    assert_vec3_eq(hit.n, Vec3::NEG_Y);
  }

  #[test]
  fn hitting_the_back_side_flips_the_normal_toward_the_ray() {
    // the plane faces up but the ray comes from underneath, so the
    // normal comes back pointing down at the ray
    let plane = ground(0.0);
    let ray = Ray::new(Vec3::new(0.0, -2.0, 0.0), Vec3::Y);
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit from below");

    assert_f32_eq(hit.t, 2.0);
    assert_vec3_eq(hit.n, Vec3::NEG_Y);
  }

  #[test]
  fn rotating_the_transform_turns_the_plane() {
    // The ground faces +y. A quarter turn about z carries +y onto -x, so
    // the same plane becomes a wall through the origin facing -x: a ray
    // coming in along +x from x = -5 now hits it, and a ray dropping
    // straight down no longer does (it runs along the wall).
    let mut plane = ground(0.0);
    plane.transform_mut().set_rotation(Vec3::new(0.0, 0.0, std::f32::consts::FRAC_PI_2));

    let along_x = Ray::new(Vec3::new(-5.0, 1.0, 2.0), Vec3::X);
    let hit = plane.hit(&along_x, 0.0, f32::INFINITY).expect("should hit the turned plane");
    assert_f32_eq(hit.t, 5.0);
    assert_vec3_eq(hit.p, Vec3::new(0.0, 1.0, 2.0));
    assert_vec3_eq(hit.n, Vec3::NEG_X);

    let straight_down = Ray::new(Vec3::new(3.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    assert!(plane.hit(&straight_down, 0.0, f32::INFINITY).is_none());
  }

  #[test]
  fn translate_moves_the_point_on_the_plane() {
    // the point a given to new() is only the transform's translate, so
    // changing the translate afterwards moves the plane
    let mut plane = ground(0.0);
    plane.transform_mut().set_translate(Vec3::new(0.0, 2.0, 0.0));

    let ray = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit the raised ground");
    assert_f32_eq(hit.t, 3.0);
    assert_vec3_eq(hit.p, Vec3::new(0.0, 2.0, 0.0));
  }

  #[test]
  fn hit_carries_the_planes_own_material() {
    let plane = ground(0.0);
    let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = plane.hit(&ray, 0.0, f32::INFINITY).expect("should hit");
    assert!(std::ptr::eq(hit.material, plane.material()));
  }
}
