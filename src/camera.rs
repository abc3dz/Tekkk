use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions};
use std::f32::consts::FRAC_PI_2;

use crate::components::*;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraMode>()
            .add_systems(Startup, (spawn_camera, spawn_helper_camera))
            .add_systems(
                Update,
                (
                    toggle_helper_camera,
                    (
                        follow_player.run_if(resource_equals(CameraMode::Follow)),
                        fly_helper_camera.run_if(resource_equals(CameraMode::Helper)),
                    )
                        .after(toggle_helper_camera),
                    update_camera_shake.after(follow_player),
                ),
            );
    }
}

/// โหมดกล้องปัจจุบัน — เป็นสวิตช์กลางให้ระบบอื่น (เช่น ระบบเดินผู้เล่น) เอาไป run_if ต่อได้
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    #[default]
    Follow,
    Helper,
}

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct HelperCamera;

/// สถานะกล้อง free-fly — เก็บ yaw/pitch แยกจาก Transform กันroll สะสมจนภาพเอียง
#[derive(Component)]
pub struct FreeFlyCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub speed: f32,
    pub sensitivity: f32,
    pub sprint_multiplier: f32,
}

impl Default for FreeFlyCamera {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            speed: 10.0,            // หน่วย/วินาที — สกอลล์เมาส์ปรับสดได้
            sensitivity: 0.0022,    // เรเดียน/พิกเซล
            sprint_multiplier: 3.0, // กด Shift ค้าง = เร่ง x3
        }
    }
}

#[derive(Component)]
pub struct CameraShake {
    timer: Timer,
    duration: f32,
    strength: f32,
    last_offset: Vec3,
}

impl CameraShake {
    pub fn new(duration: f32, strength: f32) -> Self {
        Self {
            timer: Timer::from_seconds(duration, TimerMode::Once),
            duration,
            strength,
            last_offset: Vec3::ZERO,
        }
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        MainCamera,
        Transform::from_xyz(0.0, 2.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn spawn_helper_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Camera {
            is_active: false, //Spawn มาแบบหลับไว้ รอ toggle ปลุก
            ..default()
        },
        HelperCamera,
        FreeFlyCamera::default(),
        Transform::from_xyz(0.0, 12.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn follow_player(
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<
        &mut Transform,
        (
            With<MainCamera>,
            Without<Player>,
            Without<CameraShake>,
            Without<HelperCamera>,
        ),
    >,
) {
    let Ok(player_tf) = player_query.single() else {
        return;
    };
    let Ok(mut camera_tf) = camera_query.single_mut() else {
        return;
    };
    let target = player_tf.translation + Vec3::new(0.0, 4.0, 7.0);
    camera_tf.translation = camera_tf.translation.lerp(target, 0.1);
    camera_tf.look_at(player_tf.translation, Vec3::Y);
}

/// กด Ctrl+Shift+~ สลับโหมด (Esc = ออกจากโหมด helper อีกทางกันเหนียว)
fn toggle_helper_camera(
    keys: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<CameraMode>,
    mut main_query: Query<(&Transform, &mut Camera), (With<MainCamera>, Without<HelperCamera>)>,
    mut helper_query: Query<
        (&mut Transform, &mut Camera, &mut FreeFlyCamera),
        (With<HelperCamera>, Without<MainCamera>),
    >,
    mut cursor_query: Query<&mut CursorOptions, With<Window>>,
) {
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let combo = ctrl && shift && keys.just_pressed(KeyCode::Backquote);
    let esc_exit = *mode == CameraMode::Helper && keys.just_pressed(KeyCode::Escape);

    if !combo && !esc_exit {
        return;
    }

    let new_mode = if esc_exit {
        CameraMode::Follow
    } else {
        match *mode {
            CameraMode::Follow => CameraMode::Helper,
            CameraMode::Helper => CameraMode::Follow,
        }
    };
    if new_mode == *mode {
        return;
    }

    let Ok((main_tf, mut main_cam)) = main_query.single_mut() else {
        return;
    };
    let Ok((mut helper_tf, mut helper_cam, mut fly)) = helper_query.single_mut() else {
        return;
    };

    match new_mode {
        CameraMode::Helper => {
            // ต่อเนื่องจากมุมมองกล้องหลัก ภาพจะได้ไม่กระโดด
            *helper_tf = *main_tf;
            // แปลง quaternion ปัจจุบันกลับเป็น yaw/pitch ให้ khớpกับสายตาเดิม
            let (yaw, pitch, _) = main_tf.rotation.to_euler(EulerRot::YXZ);
            fly.yaw = yaw;
            fly.pitch = pitch;

            main_cam.is_active = false;
            helper_cam.is_active = true;
        }
        CameraMode::Follow => {
            helper_cam.is_active = false;
            main_cam.is_active = true;
            // ไม่ต้องยุ่งกับ transform กล้องหลัก — follow_player จะ lerp กลับเอง
        }
    }
    *mode = new_mode;

    // โหมด helper: ล็อกเมาส์ไว้กลางจอแบบเกม FPS, ออกจากโหมด: คืนเมาส์
    if let Ok(mut cursor) = cursor_query.single_mut() {
        if new_mode == CameraMode::Helper {
            cursor.grab_mode = CursorGrabMode::Locked;
            cursor.visible = false;
        } else {
            cursor.grab_mode = CursorGrabMode::None;
            cursor.visible = true;
        }
    }
}

/// บินแบบ FPS: เมาส์หมุนมอง, ลูกศรเคลื่อนที่, PageUp/Down บินขึ้น/ลง
fn fly_helper_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut query: Query<
        (&mut Transform, &mut FreeFlyCamera),
        (With<HelperCamera>, Without<MainCamera>),
    >,
) {
    let Ok((mut tf, mut fly)) = query.single_mut() else {
        return;
    };

    // --- หมุนมองด้วยเมาส์ ---
    fly.yaw -= mouse.delta.x * fly.sensitivity;
    fly.pitch =
        (fly.pitch - mouse.delta.y * fly.sensitivity).clamp(-(FRAC_PI_2 - 0.02), FRAC_PI_2 - 0.02); // กันก้ม/เงยเกิน 90° ที่กล้องจะตีลังกา
    tf.rotation = Quat::from_euler(EulerRot::YXZ, fly.yaw, fly.pitch, 0.0);

    // --- สกอลล์ปรับความเร็วบิน (คูณทีละ 15% ต่อขยับ) ---
    if scroll.delta.y != 0.0 {
        fly.speed = (fly.speed * 1.15f32.powf(scroll.delta.y)).clamp(0.5, 300.0);
    }

    // --- เคลื่อนที่ ---
    let forward = tf.rotation * Vec3::NEG_Z; // กล้อง Bevy มองไปทาง -Z
    let right = tf.rotation * Vec3::X;
    let mut dir = Vec3::ZERO;

    if keys.pressed(KeyCode::ArrowUp) {
        dir += forward;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        dir -= forward;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        dir += right;
    }
    if keys.pressed(KeyCode::ArrowLeft) {
        dir -= right;
    }
    if keys.pressed(KeyCode::PageUp) {
        dir += Vec3::Y; // ขึ้นตามแกนโลก ไม่ใช่แกนกล้อง
    }
    if keys.pressed(KeyCode::PageDown) {
        dir -= Vec3::Y;
    }

    if dir.length_squared() > 0.0 {
        let sprint = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
            fly.sprint_multiplier
        } else {
            1.0
        };
        // normalize กันกดทแยงแล้วเร็วเกินกดตรง
        tf.translation += dir.normalize() * fly.speed * sprint * time.delta_secs();
    }
}

pub fn update_camera_shake(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<
        (Entity, &mut Transform, &mut CameraShake),
        (With<MainCamera>, Without<HelperCamera>),
    >,
) {
    for (entity, mut transform, mut shake) in &mut query {
        // เอา offset frame เก่าออกก่อน
        transform.translation -= shake.last_offset;
        shake.timer.tick(time.delta());
        if shake.timer.is_finished() {
            commands.entity(entity).remove::<CameraShake>();
            continue;
        }
        let elapsed = shake.timer.elapsed_secs();
        let decay = 1.0 - (elapsed / shake.duration);
        let x = (elapsed * 75.0).sin();
        let y = (elapsed * 93.0).cos();
        let offset = Vec3::new(x, y, 0.0) * shake.strength * decay;
        transform.translation += offset;
        shake.last_offset = offset;
    }
}
