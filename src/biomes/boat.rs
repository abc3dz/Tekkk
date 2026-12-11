use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};

use crate::cel_shader::*;
use crate::components::*;

const BOAT_COLLIDERS: [(Vec3, Vec3); 3] = [
    (Vec3::new(2.0, 1.5, 4.0), Vec3::new(0.0, -0.15, 0.0)), // base
    (Vec3::new(0.4, 1.0, 5.0), Vec3::new(1.0, 0.2, 0.0)),   // left
    (Vec3::new(0.4, 1.0, 5.0), Vec3::new(-1.0, 0.2, 0.0)),  // right
];

pub fn spawn_boat(
    commands: &mut Commands,
    asset_server: &AssetServer,
    transform: Transform,
    scene: GameScene,
) -> Entity {
    commands
        .spawn((
            Boat,
            Name::new("Boat"),
            RigidBody::Dynamic,
            transform,
            Visibility::default(),
            DespawnOnExit(scene),
        ))
        .with_children(|boat| {
            // โมเดลเรือ อยู่ที่ origin ของเรือ
            boat.spawn((
                SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("maps/Boat.glb"))),
                ApplyToonMaterial,
                Transform::default(),
            ));

            // collider ทั้งหมดเป็นลูก → ขยับตามแม่เอง
            for (half, offset) in BOAT_COLLIDERS {
                boat.spawn((
                    Collider::cuboid(half.x, half.y, half.z),
                    Transform::from_translation(offset),
                ));
            }
        })
        .id()
}

// pub fn despawn_boats(commands: &mut Commands, boats: &Query<Entity, With<Boat>>) {
//     for e in boats.iter() {
//         commands.entity(e).despawn();
//     }
// }

// ระบบ spawn เรือของ Lagoon — เกิดเฉพาะตอน Mno ยังอยู่ในเรือ/กรง?
// ถ้าความหมายเปลี่ยน เช่น "ช่วยแล้วเรือหายไป" ก็ปรับเงื่อนไขได้เลย
// pub fn spawn_lagoon_boat(
//     mut commands: Commands,
//     asset_server: Res<AssetServer>,
//     //home: Res<MnoHome>,
// ) {
//     //     if *home != MnoHome::Lagoon {
//     //         return;
//     //     }
//
//     spawn_boat(
//         &mut commands,
//         &asset_server,
//         Transform::from_xyz(-20.1, 0.0, -50.0),
//         GameScene::Lagoon,
//     );
// }
