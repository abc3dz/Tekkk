use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};

use crate::cel_shader::*;
use crate::components::*;

const LOTUS_FLOWER_COLLIDERS: [(Vec3, Vec3); 2] = [
    (Vec3::new(0.7, 0.7, 0.7), Vec3::new(0.0, 1.5, 0.0)), // petal
    (Vec3::new(0.4, 1.5, 0.5), Vec3::new(0.0, 0.1, 0.0)), // brush
];

pub fn spawn_lotus_flower(
    commands: &mut Commands,
    asset_server: &AssetServer,
    transform: Transform,
    scene: GameScene,
) -> Entity {
    commands
        .spawn((
            LotusFlower,
            Name::new("LotusFlower"),
            RigidBody::Dynamic,
            transform,
            Visibility::default(),
            DespawnOnExit(scene),
        ))
        .with_children(|lotus_flower| {
            lotus_flower.spawn((
                SceneRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("maps/LagoonObj/Lotus_Flower.glb")),
                ),
                ApplyToonMaterial,
                Transform::default(),
            ));
            
            for (half, offset) in LOTUS_FLOWER_COLLIDERS {
                lotus_flower.spawn((
                    Collider::cuboid(half.x, half.y, half.z),
                    Transform::from_translation(offset),
                ));
            }
        })
        .id()
}
