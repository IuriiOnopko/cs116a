use glam::{Vec3};

mod ray;
use ray::Ray;


fn main () {
  let dir = Vec3::new(4.0, 3.1, 0.0).normalize();
  let origin = Vec3::new(0.0, 0.0, 0.0);

  let ray = Ray::new(origin, dir);
} 