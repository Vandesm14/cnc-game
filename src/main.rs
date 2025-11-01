use std::{f32::consts::FRAC_PI_2, fs, ops::Range};

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use bevy_obj::ObjPlugin;
use csgrs::traits::CSG;

#[derive(Debug, Resource)]
struct CameraSettings {
  pub orbit_distance: f32,
  pub pitch_speed: f32,
  // Clamp pitch to this range
  pub pitch_range: Range<f32>,
  pub roll_speed: f32,
  pub yaw_speed: f32,
}

impl Default for CameraSettings {
  fn default() -> Self {
    // Limiting pitch stops some unexpected rotation past 90° up or down.
    let pitch_limit = FRAC_PI_2 - 0.01;
    Self {
      // These values are completely arbitrary, chosen because they seem to produce
      // "sensible" results for this example. Adjust as required.
      orbit_distance: 20.0,
      pitch_speed: 0.003,
      pitch_range: -pitch_limit..pitch_limit,
      roll_speed: 1.0,
      yaw_speed: 0.004,
    }
  }
}

fn main() {
  App::new()
    .init_resource::<CameraSettings>()
    .add_plugins((DefaultPlugins, ObjPlugin))
    .add_systems(Startup, setup)
    .add_systems(Update, orbit)
    .run();
}

/// set up a simple 3D scene
fn setup(
  mut commands: Commands,
  asset_server: Res<AssetServer>,
  mut materials: ResMut<Assets<StandardMaterial>>,
  mut ambient_light: ResMut<AmbientLight>,
) {
  // commands.spawn((
  //   Mesh3d(
  //     meshes.add(Plane3d::new(Vec3::new(0.0, 1.0, 0.0), Vec2::splat(4.0))),
  //   ),
  //   MeshMaterial3d(materials.add(Color::WHITE)),
  // ));

  ambient_light.brightness = 100.0;
  commands.spawn((
    PointLight {
      shadows_enabled: true,
      intensity: 2_000_000.0,
      ..default()
    },
    Transform::from_xyz(4.0, 8.0, 4.0),
  ));

  commands.spawn((
    Name::new("Camera"),
    Camera3d::default(),
    Transform::from_xyz(5.0, 5.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
  ));

  // Create two shapes:
  let cube = csgrs::mesh::Mesh::<()>::cube(2.0, None); // 2×2×2 cube at origin, no metadata
  let sphere = csgrs::mesh::Mesh::<()>::sphere(1.0, 16, 8, None); // sphere of radius=1 at origin, no metadata

  // Difference one from the other:
  let difference_result = cube.difference(&sphere);

  let obj = difference_result.to_obj("object");
  fs::write("assets/object.obj", obj).unwrap();

  let mesh = asset_server.load::<Mesh>("object.obj");

  commands.spawn((Mesh3d(mesh), MeshMaterial3d(materials.add(Color::WHITE))));
}

fn orbit(
  mut camera: Single<&mut Transform, With<Camera>>,
  camera_settings: Res<CameraSettings>,
  mouse_buttons: Res<ButtonInput<MouseButton>>,
  mouse_motion: Res<AccumulatedMouseMotion>,
  time: Res<Time>,
) {
  let delta = mouse_motion.delta;
  let mut delta_roll = 0.0;

  if mouse_buttons.pressed(MouseButton::Left) {
    delta_roll -= 1.0;
  }
  if mouse_buttons.pressed(MouseButton::Right) {
    delta_roll += 1.0;
  }

  // Mouse motion is one of the few inputs that should not be multiplied by delta time,
  // as we are already receiving the full movement since the last frame was rendered. Multiplying
  // by delta time here would make the movement slower that it should be.
  let delta_pitch = delta.y * camera_settings.pitch_speed;
  let delta_yaw = delta.x * camera_settings.yaw_speed;

  // Conversely, we DO need to factor in delta time for mouse button inputs.
  delta_roll *= camera_settings.roll_speed * time.delta_secs();

  // Obtain the existing pitch, yaw, and roll values from the transform.
  let (yaw, pitch, roll) = camera.rotation.to_euler(EulerRot::YXZ);

  // Establish the new yaw and pitch, preventing the pitch value from exceeding our limits.
  let pitch = (pitch + delta_pitch).clamp(
    camera_settings.pitch_range.start,
    camera_settings.pitch_range.end,
  );
  let roll = roll + delta_roll;
  let yaw = yaw + delta_yaw;
  camera.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

  // Adjust the translation to maintain the correct orientation toward the orbit target.
  // In our example it's a static target, but this could easily be customized.
  let target = Vec3::ZERO;
  camera.translation =
    target - camera.forward() * camera_settings.orbit_distance;
}
