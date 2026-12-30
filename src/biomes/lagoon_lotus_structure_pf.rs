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
            Boat,
            Name::new("StructurePf"),
            RigidBody::Dynamic,
            transform,
            Visibility::default(),
            DespawnOnExit(scene),
        ))
        .with_children(|structure_pf| {
            // โมเดลเรือ อยู่ที่ origin ของเรือ
            structure_pf.spawn((
                SceneRoot(
                    asset_server
                        .load(GltfAssetLabel::Scene(0).from_asset("maps/LagoonObj/Structure-Pf.glb")),
                ),
                ApplyToonMaterial,
                Transform::default(),
            ));
            structure_pf.spawn((
                Collider::cuboid(1.6, 0.5, 1.6),
                Transform::from_xyz(-3.0, -0.3, -15.0),
            ));
        })
        .id()
}
