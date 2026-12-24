use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};

use crate::cel_shader::*;
use crate::components::*; // ที่ที่ GameScene อยู่ (ปรับ path ตามโปรเจกต์)
use crate::friends::*;

/// (half_extents, ตำแหน่ง local) — origin ของกรง = กลางพื้นกรง
const CAGE_COLLIDERS: [(Vec3, Vec3); 6] = [
    (Vec3::new(2.0, 0.2, 2.0), Vec3::new(0.0, 0.2, 0.0)), // base
    (Vec3::new(2.0, 0.2, 2.0), Vec3::new(0.0, 2.5, 0.0)), // top
    (Vec3::new(2.0, 2.0, 0.2), Vec3::new(0.0, 1.6, 1.1)), // bars front
    (Vec3::new(2.0, 2.0, 0.2), Vec3::new(0.0, 1.6, -1.1)), // bars back
    (Vec3::new(0.2, 2.0, 2.0), Vec3::new(-0.94, 1.6, -0.2)), // bars right
    (Vec3::new(0.2, 2.0, 2.0), Vec3::new(0.94, 1.6, -0.2)), // bars left
];

/// วางกรงได้ทุกฉาก แค่ส่ง Transform + state ของฉากนั้นเข้ามา
pub fn spawn_cage(
    commands: &mut Commands,
    asset_server: &AssetServer,
    transform: Transform,
    scene: GameScene,
) -> Entity {
    commands
        .spawn((
            Cage,
            Name::new("Cage"),
            RigidBody::Static,
            transform,
            Visibility::default(),
            DespawnOnExit(scene), // ตัวเดียวพอ ลูกหายตามหมด (recursive despawn)
        ))
        .with_children(|cage| {
            // โมเดล อยู่ origin ของกรง
            cage.spawn((
                SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("maps/cage0.glb"))),
                ApplyToonMaterial,
                Transform::default(),
            ));

            // collider ทั้งหมดเป็นลูก → ขยับตามแม่เอง
            for (half, offset) in CAGE_COLLIDERS {
                cage.spawn((
                    Collider::cuboid(half.x, half.y, half.z),
                    Transform::from_translation(offset),
                ));
            }
        })
        .id()
}

// pub fn despawn_cages(commands: &mut Commands, cages: &Query<Entity, With<Cage>>) {
//     for e in cages.iter() {
//         commands.entity(e).despawn();
//     }
// }
/// ระบบ spawn กรงของ Desert — เกิดเฉพาะตอน Mno ยังอยู่ในกรง
pub fn spawn_desert_cage(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<crate::friends::mno_bass::MnoHome>, // ⚠️ ปรับ path
) {
    if *home != MnoHome::Desert {
        return; // ถูกช่วยแล้ว → ไม่มีกรงใน Desert อีก
    }
    spawn_cage(
        &mut commands,
        &asset_server,
        Transform::from_xyz(-20.1, 0.0, -50.0), // ⚠️ ตำแหน่งกรงเดิมของคุณ
        GameScene::Desert,
    );
}
