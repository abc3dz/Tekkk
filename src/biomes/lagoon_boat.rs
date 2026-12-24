use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};

use crate::cel_shader::*;
use crate::components::*;

const BOAT_COLLIDERS: [(Vec3, Vec3); 3] = [
    (Vec3::new(2.0, 1.2, 4.0), Vec3::new(0.0, 0.1, 0.0)), // base
    (Vec3::new(0.4, 1.5, 5.0), Vec3::new(1.0, 0.1, 0.0)), // left
    (Vec3::new(0.4, 1.5, 5.0), Vec3::new(-1.0, 0.1, 0.0)), // right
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
            boat.spawn((
                SceneRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("maps/LagoonObj/Boat.glb")),
                ),
                ApplyToonMaterial,
                Transform::default(),
            ));
            for (half, offset) in BOAT_COLLIDERS {
                boat.spawn((
                    Collider::cuboid(half.x, half.y, half.z),
                    Transform::from_translation(offset),
                ));
            }
        })
        .id()
}
