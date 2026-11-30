use crate::orbit::OrbitCamera;
use crate::scene_loader::Object;

// writes the viewer's save file (scene_loader.rs reads it back), one record per line. the camera
// is stored as Camera::new's numbers, so main.rs can render image 5 from it
//   eye x y z              camera position
//   pivot x y z            what the camera looks at (target)
//   vfov a                 vertical field of view, degrees
//   object i kind x y z    position of object i (kind = sphere / plane)
fn state_text(cam: &OrbitCamera, vfov: f32, objects: &[Object]) -> String {
  let eye = cam.eye();
  let mut text = format!("eye {:.4} {:.4} {:.4}\n", eye.x, eye.y, eye.z);
  text += &format!("pivot {:.4} {:.4} {:.4}\n", cam.pivot.x, cam.pivot.y, cam.pivot.z);
  text += &format!("vfov {:.4}\n", vfov);
  for (i, o) in objects.iter().enumerate() {
    text += &format!("object {} {} {:.4} {:.4} {:.4}\n", i, o.name(), o.pos.x, o.pos.y, o.pos.z);
  }
  text
}

// writes the file and returns the message for the HUD
pub fn save(path: &str, cam: &OrbitCamera, vfov: f32, objects: &[Object]) -> String {
  match std::fs::write(path, state_text(cam, vfov, objects)) {
    Ok(()) => format!("saved to {path}"),
    Err(e) => format!("could not save {path}: {e}"),
  }
}


// ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
#[cfg(test)]
mod tests {
  use super::*;
  use glam::Vec3;
  use crate::scene_loader::{apply_state, load, starting_scene};

  fn assert_vec3_eq(a: Vec3, b: Vec3) {
    const EPSILON: f32 = 1e-3; // the save file keeps 4 decimals
    assert!(
      a.abs_diff_eq(b, EPSILON),
      "expected {} to equal {} (within {})",
      a, b, EPSILON
    );
  }

  #[test]
  fn save_file_lists_the_camera_and_every_object() {
    let (objects, _) = starting_scene();
    let text = state_text(&OrbitCamera::home(), 45.0, &objects);

    // home view: eye at (0, 13 sin 0.57, 13 cos 0.57)
    assert!(text.contains("eye 0.0000 7.0152 10.9447"));
    assert!(text.contains("pivot 0.0000 0.0000 0.0000"));
    assert!(text.contains("vfov 45.0000"));
    assert!(text.contains("object 0 plane 0.0000 -1.0000 0.0000"));
    assert!(text.contains("object 4 sphere 1.8000 0.0000 1.8000"));
    // starts with the camera, no comment lines
    assert!(text.starts_with("eye "));
    assert!(!text.contains('#'));
    // yaw, pitch and dist aren't saved
    assert!(!text.contains("yaw") && !text.contains("pitch") && !text.contains("dist"));
  }

  #[test]
  fn saved_state_reads_back_to_the_same_camera_and_positions() {
    let (mut objects, _) = starting_scene();
    objects[2].pos = Vec3::new(0.5, 1.25, -3.0);
    let mut cam = OrbitCamera::home();
    cam.pivot = Vec3::new(1.0, 0.0, -1.0);
    cam.yaw = 0.3;
    cam.pitch = 0.4;
    cam.dist = 9.0;
    let text = state_text(&cam, 30.0, &objects);

    // fresh viewer, before reading the file
    let (mut loaded, _) = starting_scene();
    let mut loaded_cam = OrbitCamera::home();
    let mut loaded_vfov = 45.0;
    apply_state(&text, &mut loaded_cam, &mut loaded_vfov, &mut loaded);

    assert_vec3_eq(loaded_cam.pivot, cam.pivot);
    assert_vec3_eq(loaded_cam.eye(), cam.eye());
    // worked back out from the eye
    assert!((loaded_cam.yaw - 0.3).abs() < 1e-3);
    assert!((loaded_cam.pitch - 0.4).abs() < 1e-3);
    assert!((loaded_cam.dist - 9.0).abs() < 1e-3);
    assert_eq!(loaded_vfov, 30.0);
    for (a, b) in loaded.iter().zip(&objects) {
      assert_vec3_eq(a.pos, b.pos);
    }
  }

  #[test]
  fn save_then_load_through_a_real_file() {
    let path = std::env::temp_dir().join(format!("cs116a-save-test-{}.txt", std::process::id()));
    let path = path.to_str().unwrap();

    let (mut objects, _) = starting_scene();
    objects[4].pos = Vec3::new(-2.0, 3.0, 0.5);
    let mut cam = OrbitCamera::home();
    cam.yaw = -0.8;
    assert_eq!(save(path, &cam, 60.0, &objects), format!("saved to {path}"));

    let (mut loaded, _) = starting_scene();
    let mut loaded_cam = OrbitCamera::home();
    let mut loaded_vfov = 45.0;
    let found = load(path, &mut loaded_cam, &mut loaded_vfov, &mut loaded);
    std::fs::remove_file(path).ok();

    assert!(found);
    assert!((loaded_cam.yaw + 0.8).abs() < 1e-3);
    assert_eq!(loaded_vfov, 60.0);
    assert_vec3_eq(loaded[4].pos, Vec3::new(-2.0, 3.0, 0.5));
  }
}
