use glam::Vec3;
use crate::camera::Camera;
use crate::film::Film;
use crate::material::shade_pixel;
use crate::scene::Scene;
use crate::threads;


// aribtrary background color from my VSC theme, now adapted to 0..1 format (/255)
pub const BG_COLOR: Vec3 = Vec3::new(0.145, 0.152, 0.224);

// t_min for rays (epsilon)
pub const EPS: f32 = 1e-3;

// uses camera object, the scene of shapes, width, height
pub fn render(camera: &Camera, scene: &Scene, width: u32, height: u32) -> Film {
  // final film
  let mut film = Film::new(width, height);

  // NEW: rows are shaded on several threads (threads.rs), each into its own slice of colors
  let mut colors = vec![(0, 0, 0); (width * height) as usize];
  threads::for_each_row(colors.chunks_mut(width as usize), |y, row| { // height loop
    let y = y as u32;
    for x in 0..width { // width loop

      // conversion to s,t system
      let s = (x as f32 + 0.5) / width as f32;
      let t = (y as f32 + 0.5) / height as f32;
      let ray = camera.ray(s, t);

      let color = match scene.nearest_hit(&ray, EPS, f32::INFINITY) {
        Some(hit) => shade_pixel(scene, &ray, &hit), // shade the nearest hit
        None => BG_COLOR, // no hit, background
      };

      row[x as usize] = to_rgb(color);
    }
  });

  for y in 0..height {
    for x in 0..width {
      film.set_pixel(x, y, colors[(x + y * width) as usize]);
    }
  }

  film
}

// color with channels in [0, 1] -> the 0..255 bytes the film stores
fn to_rgb(color: Vec3) -> (u8, u8, u8) {
  let c = color.clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
  (c.x.round() as u8, c.y.round() as u8, c.z.round() as u8)
}



// ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
#[cfg(test)]
mod tests {
  use super::*;
  use crate::light::Light;
  use crate::material::Material;
  use crate::plane::Plane;
  use crate::sphere::Sphere;

  #[test]
  fn to_rgb_maps_zero_and_one_to_the_ends_of_the_byte_range() {
    assert_eq!(to_rgb(Vec3::ZERO), (0, 0, 0));
    assert_eq!(to_rgb(Vec3::ONE), (255, 255, 255));
  }

  #[test]
  fn to_rgb_keeps_channels_in_r_g_b_order() {
    assert_eq!(to_rgb(Vec3::new(1.0, 0.0, 0.0)), (255, 0, 0));
    assert_eq!(to_rgb(Vec3::new(0.0, 0.0, 1.0)), (0, 0, 255));
  }

  #[test]
  fn to_rgb_clamps_out_of_range_channels() {
    // an unclamped color must not wrap around or go negative
    assert_eq!(to_rgb(Vec3::new(1.5, -0.5, 300.0)), (255, 0, 255));
  }

  #[test]
  fn background_is_still_the_stage_1_color() {
    assert_eq!(to_rgb(BG_COLOR), (37, 39, 57));
  }

  #[test]
  fn threaded_render_matches_one_ray_at_a_time() {
    let mut scene = Scene::new();
    scene.add(Plane::new(Vec3::new(0.0, -1.0, 0.0), Vec3::Y, Material { k_d: Vec3::splat(0.5), k_s: Vec3::ZERO, p: 1.0 }));
    scene.add(Sphere::new(Vec3::ZERO, 1.0, Material { k_d: Vec3::new(0.8, 0.1, 0.1), k_s: Vec3::splat(0.7), p: 50.0 }));
    scene.add_light(Light { pos: Vec3::new(5.0, 8.0, 5.0), i: Vec3::splat(0.8) });
    let (w, h) = (40, 30);
    let camera = Camera::new(Vec3::new(0.0, 3.0, 6.0), Vec3::ZERO, Vec3::Y, 45.0, w as f32 / h as f32);

    // Film's pixels are private, so the saved png is read back
    let path = std::env::temp_dir().join(format!("cs116a-render-test-{}.png", std::process::id()));
    render(&camera, &scene, w, h).save(path.to_str().unwrap()).expect("save");
    let image = image::open(&path).expect("read back").to_rgb8();
    std::fs::remove_file(&path).ok();

    for y in 0..h {
      for x in 0..w {
        let ray = camera.ray((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
        let color = match scene.nearest_hit(&ray, EPS, f32::INFINITY) {
          Some(hit) => shade_pixel(&scene, &ray, &hit),
          None => BG_COLOR,
        };
        let (r, g, b) = to_rgb(color);
        // saved image starts at the top row
        assert_eq!(image.get_pixel(x, h - 1 - y).0, [r, g, b], "pixel ({x}, {y})");
      }
    }
  }
}
