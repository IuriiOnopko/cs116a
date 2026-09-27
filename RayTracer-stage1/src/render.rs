use crate::camera::Camera;
use crate::film::Film;
use crate::sphere::Sphere;

// aribtrary background color from my VSC theme
pub const BG_COLOR: (u8, u8, u8) = (37, 39, 57);

// uses camera object, array of tuples of (Spehere, Sphere's color), width, height
pub fn render(camera: &Camera, scene: &[(Sphere, (u8, u8, u8))], width: u32, height: u32) -> Film {
  // final film
  let mut film = Film::new(width, height);

  for y in 0..height { // height loop
    for x in 0..width { // width loop

      // conversion to s,t system
      let s = (x as f32 + 0.5) / width as f32;
      let t = (y as f32 + 0.5) / height as f32;
      let ray = camera.ray(s, t);

      // used for depth in hit function
      let mut closest = f32::INFINITY;
      // in the future, when scene.rs is created, can do match scene.nearest_hit
      let mut color = BG_COLOR; 

      for (sphere, sphere_color) in scene {
        if let Some(hit) = sphere.hit(ray.get_origin(), ray.get_direction(), 0.0, closest) {
          closest = hit.t;       // set new closest if hit
          color = *sphere_color; // set pixel color if hit
        }
      }

      film.set_pixel(x, y, color);
    }
  }

  film
}

