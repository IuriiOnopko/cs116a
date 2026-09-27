use glam::Vec3;


pub struct Hit {
  pub t: f32,
  pub p: Vec3,
  pub n: Vec3,
}

pub struct Sphere {
  c: Vec3, // center
  r: f32,  // radius
}

impl Sphere {
  pub fn new(c: Vec3, r: f32) -> Self {
    Self { c, r }
  }

  pub fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
    let ec = e - self.c;
    let a = d.dot(d); // A
    let b = 2.0 * d.dot(ec); // B
    let c = ec.dot(ec) - self.r * self.r; // C
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 { return None; } // the ray misses
    let sq = disc.sqrt();
    let mut t = (-b - sq) / (2.0 * a); // near root first
    if t < t_min || t > t_max {
      t = (-b + sq) / (2.0 * a); // ...else the far root
      if t < t_min || t > t_max { return None; }
    }
    let p = e + t * d;
    Some(Hit { t, p, n: (p - self.c) / self.r })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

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

  #[test]
  fn ray_through_center_hits_near_point() {
    let sphere = Sphere::new(Vec3::ZERO, 1.0);
    let hit = sphere
      .hit(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0), 0.0, f32::INFINITY)
      .expect("ray aimed at the center should hit");

    assert_f32_eq(hit.t, 4.0);
    assert_vec3_eq(hit.p, Vec3::new(0.0, 0.0, 1.0));
    assert_vec3_eq(hit.n, Vec3::new(0.0, 0.0, 1.0));
  }

  #[test]
  fn ray_missing_sphere_returns_none() {
    let sphere = Sphere::new(Vec3::ZERO, 1.0);
    let hit = sphere.hit(Vec3::new(5.0, 5.0, 5.0), Vec3::new(0.0, 0.0, -1.0), 0.0, f32::INFINITY);
    assert!(hit.is_none());
  }

  #[test]
  fn ray_starting_inside_sphere_returns_exit_point_not_entry() {
    // The near root is behind the origin (negative t) since the ray
    // starts inside the sphere, so it must be rejected in favor of the
    // far root - the point where the ray exits.
    let sphere = Sphere::new(Vec3::ZERO, 2.0);
    let hit = sphere
      .hit(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), 0.0, f32::INFINITY)
      .expect("ray starting inside the sphere should still hit its boundary");

    assert_f32_eq(hit.t, 2.0);
    assert_vec3_eq(hit.p, Vec3::new(0.0, 0.0, 2.0));
    assert_vec3_eq(hit.n, Vec3::new(0.0, 0.0, 1.0));
  }

  #[test]
  fn tangent_ray_grazes_sphere_at_single_point() {
    // discriminant == 0 exactly: near and far roots coincide. This must
    // still count as a hit, not a miss.
    let sphere = Sphere::new(Vec3::ZERO, 1.0);
    let hit = sphere
      .hit(Vec3::new(0.0, 1.0, 5.0), Vec3::new(0.0, 0.0, -1.0), 0.0, f32::INFINITY)
      .expect("a tangent ray (disc == 0) should still count as a hit");

    assert_f32_eq(hit.t, 5.0);
    assert_vec3_eq(hit.p, Vec3::new(0.0, 1.0, 0.0));
  }

  #[test]
  fn sphere_entirely_behind_ray_returns_none() {
    // Both roots are negative here (sphere is behind the ray origin
    // given the ray's direction), so even though the infinite line
    // through e in direction d would intersect the sphere, the ray
    // itself (t_min = 0) should not.
    let sphere = Sphere::new(Vec3::new(0.0, 0.0, 5.0), 1.0);
    let hit = sphere.hit(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), 0.0, f32::INFINITY);
    assert!(hit.is_none());
  }

  #[test]
  fn t_max_clips_out_a_hit_beyond_it() {
    let sphere = Sphere::new(Vec3::ZERO, 1.0);
    let e = Vec3::new(0.0, 0.0, 5.0);
    let d = Vec3::new(0.0, 0.0, -1.0);

    // near root (t=4) and far root (t=6) both exceed t_max = 3.
    assert!(sphere.hit(e, d, 0.0, 3.0).is_none());

    // near root (t=4) is still within t_max = 5, so it should be used.
    let hit = sphere.hit(e, d, 0.0, 5.0).expect("near root is within range");
    assert_f32_eq(hit.t, 4.0);
  }

  #[test]
  fn t_min_skips_near_root_and_falls_back_to_far_root() {
    let sphere = Sphere::new(Vec3::ZERO, 1.0);
    let e = Vec3::new(0.0, 0.0, 5.0);
    let d = Vec3::new(0.0, 0.0, -1.0);

    // near root (t=4) is below t_min = 5, so the far root (t=6) should
    // be returned instead.
    let hit = sphere.hit(e, d, 5.0, f32::INFINITY).expect("far root is within range");
    assert_f32_eq(hit.t, 6.0);
    assert_vec3_eq(hit.p, Vec3::new(0.0, 0.0, -1.0));
    assert_vec3_eq(hit.n, Vec3::new(0.0, 0.0, -1.0));
  }

  #[test]
  fn hit_normal_is_unit_length_for_an_off_origin_sphere() {
    let sphere = Sphere::new(Vec3::new(1.0, 2.0, 3.0), 2.5);
    let e = sphere_center_plus_z(&sphere, 10.0);
    let hit = sphere.hit(e, Vec3::new(0.0, 0.0, -1.0), 0.0, f32::INFINITY).expect("should hit");
    assert_f32_eq(hit.n.length(), 1.0);
  }

  fn sphere_center_plus_z(sphere: &Sphere, dz: f32) -> Vec3 {
    sphere.c + Vec3::new(0.0, 0.0, dz)
  }

  #[test]
  fn hit_point_is_independent_of_direction_vector_scale() {
    // hit() takes a raw direction, not necessarily normalized. Scaling
    // d should change t (since t is measured in units of d's length)
    // but must not change the actual world-space hit point.
    let sphere = Sphere::new(Vec3::ZERO, 1.0);
    let e = Vec3::new(0.0, 0.0, 5.0);

    let unit = sphere.hit(e, Vec3::new(0.0, 0.0, -1.0), 0.0, f32::INFINITY).expect("should hit");
    let doubled = sphere.hit(e, Vec3::new(0.0, 0.0, -2.0), 0.0, f32::INFINITY).expect("should hit");

    assert_vec3_eq(unit.p, doubled.p);
    assert_f32_eq(unit.t, doubled.t * 2.0);
  }

  #[test]
  fn zero_radius_sphere_produces_nan_normal() {
    // Degenerate case: r = 0 makes the sphere a single point. The hit
    // itself (t, p) is well-defined, but n = (p - c) / r divides by
    // zero. This documents current behavior (NaN) rather than
    // asserting it's desirable - callers must avoid r = 0.
    let sphere = Sphere::new(Vec3::ZERO, 0.0);
    let hit = sphere
      .hit(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0), 0.0, f32::INFINITY)
      .expect("a ray aimed exactly at the point should still hit");

    assert_f32_eq(hit.t, 5.0);
    assert_vec3_eq(hit.p, Vec3::ZERO);
    assert!(hit.n.x.is_nan() && hit.n.y.is_nan() && hit.n.z.is_nan());
  }

  #[test]
  fn negative_radius_flips_normal_direction() {
    // r only ever appears squared in the intersection math (r * r), so
    // a negative radius hits at the same t and p as its positive
    // counterpart - but n = (p - c) / r flips sign, pointing inward
    // instead of outward. This documents a gotcha rather than a fix:
    // callers must not pass a negative radius.
    let e = Vec3::new(0.0, 0.0, 5.0);
    let d = Vec3::new(0.0, 0.0, -1.0);

    let positive = Sphere::new(Vec3::ZERO, 1.0).hit(e, d, 0.0, f32::INFINITY).expect("should hit");
    let negative = Sphere::new(Vec3::ZERO, -1.0).hit(e, d, 0.0, f32::INFINITY).expect("should hit");

    assert_f32_eq(positive.t, negative.t);
    assert_vec3_eq(positive.p, negative.p);
    assert_vec3_eq(positive.n, -negative.n);
  }
}
