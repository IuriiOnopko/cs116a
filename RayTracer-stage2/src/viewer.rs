use glam::Vec3;
// imported by name, macroquad's prelude has its own Vec3, Camera and Material
use macroquad::prelude::{
  Color, Conf, DrawTextureParams, FilterMode, KeyCode, MouseButton, Texture2D, WHITE, draw_rectangle,
  draw_text, draw_texture_ex, get_frame_time, is_key_down, is_key_pressed, is_mouse_button_down,
  is_mouse_button_pressed, is_mouse_button_released, mouse_position, mouse_wheel, next_frame,
  screen_height, screen_width, vec2, Vec2,
};

use crate::camera::Camera;
use crate::material::shade_pixel;
use crate::orbit::OrbitCamera;
use crate::ray::Ray;
use crate::render::{BG_COLOR, EPS};
use crate::scene::Scene;
use crate::scene_loader::{self, Object, build, lights_only, starting_scene};
use crate::scene_writer;
use crate::shape::{Hit, Shape};
use crate::threads;

// interactive view of the image 3 scene, opened with "cargo run --release -- view"
// P saves the camera and object positions to viewer-state.txt, which is loaded on the next start


const TRACE_SCALE: u32 = 2;
const VFOV: f32 = 45.0; // until the save file gives one

pub const STATE_FILE: &str = "viewer-state.txt"; // next to Cargo.toml

const MOVE_SPEED: f32 = 2.0; // units per second for the arrows and J / K
const CLICK_SLOP: f32 = 4.0; // pixels the mouse can move before a click turns into a drag

// selection outline color and width (in traced pixels)
const HIGHLIGHT: [u8; 3] = [255, 160, 0];
const OUTLINE_PX: usize = 2;

// same loop as Scene::nearest_hit, but also returns which shape was hit
fn nearest<'a>(shapes: &'a [Box<dyn Shape>], ray: &Ray) -> Option<(usize, Hit<'a>)> {
  let mut closest = f32::INFINITY;
  let mut nearest = None;
  for (i, shape) in shapes.iter().enumerate() {
    if let Some(hit) = shape.hit(ray, EPS, closest) {
      closest = hit.t;
      nearest = Some((i, hit));
    }
  }
  nearest
}

// stage 2 camera, from the orbit camera's eye to its pivot
fn make_camera(cam: &OrbitCamera, vfov: f32, w: u32, h: u32) -> Camera {
  Camera::new(cam.eye(), cam.pivot, Vec3::Y, vfov, w as f32 / h as f32)
}

// mouse position (y down) -> s,t for Camera::ray (t = 0 at the bottom)
fn window_to_st(mx: f32, my: f32, win_w: f32, win_h: f32) -> (f32, f32) {
  (mx / win_w, 1.0 - my / win_h)
}

// arrows move along x and z, J / K along y, opposite keys cancel out
fn object_step(left: bool, right: bool, up: bool, down: bool, j: bool, k: bool) -> Vec3 {
  let axis = |minus: bool, plus: bool| plus as i32 as f32 - minus as i32 as f32;
  Vec3::new(axis(left, right), axis(j, k), axis(up, down))
}

// render.rs's loop at the viewer's size, also saving which object each pixel shows (None = background)
fn trace(camera: &Camera, shapes: &[Box<dyn Shape>], scene: &Scene, w: u32, h: u32, rgba: &mut [u8], ids: &mut [Option<usize>]) {
  let rows = rgba.chunks_mut(4 * w as usize).zip(ids.chunks_mut(w as usize));
  threads::for_each_row(rows, |top, (rgba, ids)| {
    let y = h - 1 - top as u32; // buffers start at the top row, same flip as Film::set_pixel
    for x in 0..w {
      let s = (x as f32 + 0.5) / w as f32;
      let t = (y as f32 + 0.5) / h as f32;
      let ray = camera.ray(s, t);

      let (color, id) = match nearest(shapes, &ray) {
        Some((i, hit)) => (shade_pixel(scene, &ray, &hit), Some(i)),
        None => (BG_COLOR, None),
      };

      let k = x as usize;
      ids[k] = id;
      let c = color.clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
      rgba[4 * k..4 * k + 4].copy_from_slice(&[c.x.round() as u8, c.y.round() as u8, c.z.round() as u8, 255]);
    }
  });
}

// pixels just outside the selected object's edge (within radius of it)
fn outline(ids: &[Option<usize>], w: usize, h: usize, selected: usize, radius: usize) -> Vec<bool> {
  let mut edge = vec![false; ids.len()];
  for y in 0..h {
    for x in 0..w {
      if ids[x + y * w] == Some(selected) {
        continue;
      }
      let (x0, x1) = (x.saturating_sub(radius), (x + radius).min(w - 1));
      let (y0, y1) = (y.saturating_sub(radius), (y + radius).min(h - 1));
      edge[x + y * w] = (y0..=y1).any(|ny| (x0..=x1).any(|nx| ids[nx + ny * w] == Some(selected)));
    }
  }
  edge
}

// outline around the selected object, plus a light tint over it
fn mark_selection(rgba: &mut [u8], ids: &[Option<usize>], w: usize, h: usize, selected: usize) {
  let edge = outline(ids, w, h, selected, OUTLINE_PX);
  for k in 0..ids.len() {
    let px = &mut rgba[4 * k..4 * k + 3];
    if edge[k] {
      px.copy_from_slice(&HIGHLIGHT);
    } else if ids[k] == Some(selected) {
      // 1/4 of the way to the highlight color
      for (c, hl) in px.iter_mut().zip(HIGHLIGHT) {
        *c = ((*c as u16 * 3 + hl as u16) / 4) as u8;
      }
    }
  }
}

// controls, selection and save status across the top, camera numbers under them
fn draw_hud(cam: &OrbitCamera, objects: &[Object], selected: Option<usize>, status: &str) {
  let dim = Color::new(0.0, 0.0, 0.0, 0.55);
  let highlight = Color::from_rgba(HIGHLIGHT[0], HIGHLIGHT[1], HIGHLIGHT[2], 255);

  draw_rectangle(0.0, 0.0, screen_width(), 78.0, dim);
  draw_rectangle(0.0, 78.0, 420.0, 94.0, dim); // behind the camera numbers
  draw_text("drag: turn camera   right drag: pan   wheel: zoom   WASD: move camera   R: reset view", 12.0, 22.0, 20.0, WHITE);
  draw_text("click: select   arrows: move in x / z   J / K: move down / up   Esc: deselect", 12.0, 44.0, 20.0, WHITE);
  match selected {
    Some(i) => {
      let p = objects[i].pos;
      let line = format!("selected: {} {} at ({:.2}, {:.2}, {:.2})", objects[i].name(), i, p.x, p.y, p.z);
      draw_text(&line, 12.0, 66.0, 20.0, highlight);
    }
    None => {
      draw_text("nothing selected - click an object", 12.0, 66.0, 20.0, WHITE);
    }
  }
  draw_text(status, screen_width() - 320.0, 66.0, 20.0, Color::new(0.75, 0.75, 0.75, 1.0));

  // --- copied from orbit-camera's draw_hud ---
  let white = Color::from_rgba(235, 238, 245, 255);

  // The live camera parameters -- the exact numbers Camera::new would take.
  let eye = cam.eye();
  draw_text("camera:", 16.0, 92.0, 20.0, white);
  for (i, line) in [
      format!("eye    = ({:6.2}, {:6.2}, {:6.2})", eye.x, eye.y, eye.z),
      format!(
          "target = ({:6.2}, {:6.2}, {:6.2})",
          cam.pivot.x, cam.pivot.y, cam.pivot.z
      ),
      format!(
          "yaw = {:5.2}   pitch = {:5.2}   dist = {:5.2}",
          cam.yaw, cam.pitch, cam.dist
      ),
  ]
  .iter()
  .enumerate()
  {
      draw_text(line, 32.0, 118.0 + i as f32 * 22.0, 20.0, white);
  }
}

pub fn window_conf() -> Conf {
  Conf {
    window_title: "CS116A ray tracer - interactive view".to_owned(),
    window_width: crate::WIDTH as i32,
    window_height: crate::HEIGHT as i32,
    window_resizable: false, // the traced image has a fixed size
    ..Default::default()
  }
}

pub async fn run() {
  let (w, h) = (crate::WIDTH / TRACE_SCALE, crate::HEIGHT / TRACE_SCALE);
  let mut rgba = vec![0u8; (w * h * 4) as usize];
  let mut ids: Vec<Option<usize>> = vec![None; (w * h) as usize];
  let texture = Texture2D::from_rgba8(w as u16, h as u16, &rgba);
  texture.set_filter(FilterMode::Nearest);

  let (mut objects, lights) = starting_scene();
  let mut cam = OrbitCamera::home();
  let mut vfov = VFOV;
  // pick up where the last session left off
  let mut status = if scene_loader::load(STATE_FILE, &mut cam, &mut vfov, &mut objects) {
    format!("loaded {STATE_FILE}")
  } else {
    String::from("starting from the image 3 scene")
  };
  let (mut shapes, mut scene) = build(&objects, &lights);
  let unshadowed = lights_only(&lights); // preview lighting, no shadow rays
  let mut selected: Option<usize> = None;
  let mut dirty = true; // re-trace only when something changed
  let mut preview = false; // window shows the preview, full trace still to do
  let mut unsaved = false; // something moved since the last save

  let mut last_mouse = Vec2::from(mouse_position());
  let mut press_at = last_mouse;
  let mut dragging = false;

  loop {
    let dt = get_frame_time();

    let pointer = Vec2::from(mouse_position());
    if is_mouse_button_pressed(MouseButton::Left) {
      press_at = pointer;
      dragging = false;
    }
    if is_mouse_button_down(MouseButton::Left) && pointer.distance(press_at) > CLICK_SLOP {
      dragging = true;
    }

    // --- camera: input copied from orbit-camera (only "&& dragging" added), then WASD ---
    let before = (cam.pivot, cam.yaw, cam.pitch, cam.dist);

    if is_key_pressed(KeyCode::R) {
      cam = OrbitCamera::home();
    }

    // Mouse deltas: how far the cursor moved since last frame.
    let mouse = Vec2::from(mouse_position());
    let delta = mouse - last_mouse;
    last_mouse = mouse;

    if is_mouse_button_down(MouseButton::Left) && dragging {
      cam.tumble(delta.x, delta.y);
    }
    if is_mouse_button_down(MouseButton::Right) {
      cam.pan(delta.x, delta.y);
    }
    let (_, wheel_y) = mouse_wheel();
    if wheel_y != 0.0 {
      cam.dolly(wheel_y);
    }

    let forward = is_key_down(KeyCode::W) as i32 as f32 - is_key_down(KeyCode::S) as i32 as f32;
    let right = is_key_down(KeyCode::D) as i32 as f32 - is_key_down(KeyCode::A) as i32 as f32;
    if forward != 0.0 || right != 0.0 {
      cam.walk(forward, right, dt);
    }

    if (cam.pivot, cam.yaw, cam.pitch, cam.dist) != before {
      dirty = true;
      unsaved = true;
    }

    // --- selection: one ray through the clicked pixel ---
    if is_mouse_button_released(MouseButton::Left) && !dragging {
      let (s, t) = window_to_st(mouse.x, mouse.y, screen_width(), screen_height());
      let camera = make_camera(&cam, vfov, w, h);
      selected = nearest(&shapes, &camera.ray(s, t)).map(|(i, _)| i);
      dirty = true;
    }
    if is_key_pressed(KeyCode::Escape) && selected.is_some() {
      selected = None;
      dirty = true;
    }

    // --- moving the selected object ---
    let step = object_step(
      is_key_down(KeyCode::Left), is_key_down(KeyCode::Right),
      is_key_down(KeyCode::Up), is_key_down(KeyCode::Down),
      is_key_down(KeyCode::J), is_key_down(KeyCode::K),
    );
    if let Some(i) = selected {
      if step != Vec3::ZERO {
        objects[i].pos += step * MOVE_SPEED * dt;
        (shapes, scene) = build(&objects, &lights);
        dirty = true;
        unsaved = true;
      }
    }

    // still changing: a button or move key held, or the wheel turned this frame
    let busy = is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right)
      || wheel_y != 0.0 || forward != 0.0 || right != 0.0 || step != Vec3::ZERO;
    
    if is_key_pressed(KeyCode::P) && unsaved == true{
      status = scene_writer::save(STATE_FILE, &cam, vfov, &objects);
      unsaved = false;
    }

    // --- trace and draw ---
    // preview without shadow rays while busy, then the same view again with them once it stops
    if dirty || (preview && !busy) {
      let camera = make_camera(&cam, vfov, w, h);
      let lighting = if busy { &unshadowed } else { &scene };
      trace(&camera, &shapes, lighting, w, h, &mut rgba, &mut ids);
      if let Some(i) = selected {
        mark_selection(&mut rgba, &ids, w as usize, h as usize, i);
      }
      texture.update_from_bytes(w, h, &rgba);
      dirty = false;
      preview = busy;
    }

    draw_texture_ex(&texture, 0.0, 0.0, WHITE, DrawTextureParams {
      dest_size: Some(vec2(screen_width(), screen_height())),
      ..Default::default()
    });
    draw_hud(&cam, &objects, selected, &status);

    next_frame().await;
  }
}


// ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
#[cfg(test)]
mod tests {
  use super::*;
  use crate::scene_loader::Kind;

  fn sphere_at(pos: Vec3) -> Object {
    Object { kind: Kind::Sphere(1.0), pos, k_d: Vec3::ONE, k_s: Vec3::ZERO, p: 1.0 }
  }

  #[test]
  fn window_corners_map_to_the_camera_corners() {
    assert_eq!(window_to_st(0.0, 0.0, 1024.0, 768.0), (0.0, 1.0));
    assert_eq!(window_to_st(1024.0, 768.0, 1024.0, 768.0), (1.0, 0.0));
    assert_eq!(window_to_st(512.0, 384.0, 1024.0, 768.0), (0.5, 0.5));
  }

  #[test]
  fn keys_map_to_the_requested_axes() {
    assert_eq!(object_step(false, true, false, false, false, false), Vec3::X);  // right arrow
    assert_eq!(object_step(true, false, false, false, false, false), -Vec3::X); // left arrow
    assert_eq!(object_step(false, false, true, false, false, false), -Vec3::Z); // up arrow: away from the camera
    assert_eq!(object_step(false, false, false, true, false, false), Vec3::Z);  // down arrow: toward it
    assert_eq!(object_step(false, false, false, false, false, true), Vec3::Y);  // K: up
    assert_eq!(object_step(false, false, false, false, true, false), -Vec3::Y); // J: down
    // opposite keys cancel
    assert_eq!(object_step(true, true, false, false, false, false), Vec3::ZERO);
  }


  #[test]
  fn nearest_reports_the_closer_shape_whatever_its_place_in_the_list() {
    // sphere at z = 0 is closer, even though it's second in the list
    let objects = vec![sphere_at(Vec3::new(0.0, 0.0, -5.0)), sphere_at(Vec3::ZERO)];
    let (shapes, _) = build(&objects, &[]);
    let ray = Ray::new(Vec3::new(0.0, 0.0, 10.0), Vec3::new(0.0, 0.0, -1.0));

    let (i, hit) = nearest(&shapes, &ray).expect("the ray should hit a sphere");
    assert_eq!(i, 1);
    assert!((hit.t - 9.0).abs() < 1e-3);
  }

  #[test]
  fn clicking_the_window_centre_selects_what_the_camera_looks_at() {
    let objects = vec![sphere_at(Vec3::ZERO)];
    let (shapes, _) = build(&objects, &[]);
    let camera = make_camera(&OrbitCamera::home(), VFOV, 512, 384); // looks at the origin


    let (s, t) = window_to_st(512.0, 384.0, 1024.0, 768.0);
    assert_eq!(nearest(&shapes, &camera.ray(s, t)).map(|(i, _)| i), Some(0));

    // corner is background
    let (s, t) = window_to_st(0.0, 0.0, 1024.0, 768.0);
    assert!(nearest(&shapes, &camera.ray(s, t)).is_none());
  }

  #[test]
  fn a_moved_object_is_hit_at_its_new_place() {
    let mut objects = vec![sphere_at(Vec3::ZERO)];
    let ray = Ray::new(Vec3::new(0.0, 0.0, 10.0), Vec3::new(0.0, 0.0, -1.0));

    // 3 units along +x, out of the ray's way
    objects[0].pos += object_step(false, true, false, false, false, false) * 3.0;
    let (shapes, _) = build(&objects, &[]);
    assert!(nearest(&shapes, &ray).is_none());

    // a ray through its new place hits it
    let moved = Ray::new(Vec3::new(3.0, 0.0, 10.0), Vec3::new(0.0, 0.0, -1.0));
    assert!(nearest(&shapes, &moved).is_some());
  }

  #[test]
  fn threaded_trace_matches_one_ray_at_a_time() {
    // image 3 scene, camera low enough that the background shows too
    let (objects, lights) = starting_scene();
    let (shapes, scene) = build(&objects, &lights);
    let (w, h) = (64, 48);
    let mut cam = OrbitCamera::home();
    cam.pitch = 0.2;
    let camera = make_camera(&cam, VFOV, w, h);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let mut ids = vec![None; (w * h) as usize];
    trace(&camera, &shapes, &scene, w, h, &mut rgba, &mut ids);
    assert!(ids.contains(&None) && ids.contains(&Some(0)) && ids.iter().any(|&id| id.is_some_and(|i| i > 0)));

    for y in 0..h {
      for x in 0..w {
        let ray = camera.ray((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
        let (color, id) = match nearest(&shapes, &ray) {
          Some((i, hit)) => (shade_pixel(&scene, &ray, &hit), Some(i)),
          None => (BG_COLOR, None),
        };
        // both buffers start at the top row
        let k = (x + (h - 1 - y) * w) as usize;
        let c = color.clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
        assert_eq!(ids[k], id, "pixel ({x}, {y})");
        assert_eq!(&rgba[4 * k..4 * k + 4], &[c.x.round() as u8, c.y.round() as u8, c.z.round() as u8, 255], "pixel ({x}, {y})");
      }
    }
  }

  #[test]
  fn outline_rings_the_selected_pixels_from_outside() {
    // a 5 x 5 image with object 7 in the middle pixel only
    let mut ids = vec![None; 25];
    ids[2 + 2 * 5] = Some(7);
    let edge = outline(&ids, 5, 5, 7, 1);

    for y in 0..5 {
      for x in 0..5 {
        let ring = (1..=3).contains(&x) && (1..=3).contains(&y) && !(x == 2 && y == 2);
        assert_eq!(edge[x + y * 5], ring, "pixel ({x}, {y})");
      }
    }
  }

  #[test]
  fn selection_tints_the_object_and_paints_the_ring() {
    let mut ids = vec![None; 9];
    ids[4] = Some(0); // center of a 3 x 3 image
    let mut rgba = vec![0u8; 9 * 4];
    mark_selection(&mut rgba, &ids, 3, 3, 0);

    // neighbor is on the outline
    assert_eq!(&rgba[0..3], &HIGHLIGHT);
    // object is tinted 1/4 of the way from black
    assert_eq!(&rgba[16..19], &[HIGHLIGHT[0] / 4, HIGHLIGHT[1] / 4, HIGHLIGHT[2] / 4]);
    // alpha untouched
    assert_eq!(rgba[3], 0);
  }
}
