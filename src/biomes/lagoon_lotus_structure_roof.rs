use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};

use crate::cel_shader::*;
use crate::components::*;

pub fn spawn_structure_roof(
    commands: &mut Commands,
    asset_server: &AssetServer,
    transform: Transform,
    scene: GameScene,
) -> Entity {
    commands
        .spawn((
            StructureRoof,
            Name::new("StructureRoof"),
            RigidBody::Dynamic,
            transform,
            Visibility::default(),
            DespawnOnExit(scene),
        ))
        .with_children(|structure_roof| {
            // โมเดลเรือ อยู่ที่ origin ของเรือ
            structure_roof.spawn((
                SceneRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("maps/LagoonObj/Structure-Roof.glb")),
                ),
                ApplyToonMaterial,
                Transform::default(),
            ));
            structure_roof.spawn((
                Collider::cuboid(1.6, 0.5, 1.6),
                Transform::from_xyz(0.0,0.0,0.0),
            ));
        })
        .id()
}
