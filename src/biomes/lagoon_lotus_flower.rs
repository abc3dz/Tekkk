use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};

use crate::cel_shader::*;
use crate::components::*;

pub fn spawn_lotus_flower(
    commands: &mut Commands,
    asset_server: &AssetServer,
    transform: Transform,
    scene: GameScene,
) -> Entity {
    commands
        .spawn((
            Boat,
            Name::new("LotusFlower"),
            RigidBody::Dynamic,
            transform,
            Visibility::default(),
            DespawnOnExit(scene),
        ))
        .with_children(|boat| {
            boat.spawn((
                SceneRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("maps/LagoonObj/Lotus_Flower.glb")),
                ),
                ApplyToonMaterial,
                Transform::default(),
            ));
            boat.spawn((
                Collider::cuboid(1.6, 0.5, 1.6),
                Transform::from_xyz(0.0, -0.3, 0.0),
            ));
        })
        .id()
}
