use crate::cel_shader::*;
use crate::components::*;
use avian3d::prelude::*;
use bevy::prelude::*;

use super::lagoon_boat::*;
use super::lagoon_lotus_leaf::*;
use super::lagoon_lotus_flower::*;
use super::lagoon_structure_roof::*;
use super::lagoon_structure_pf::*;

// ตรวจว่าผู้เล่นเดินเข้าใกล้ประตูไป Lagoon หรือยัง
pub fn check_warp_to_lagoon(
    player_query: Query<&Transform, With<Player>>,
    warp_query: Query<&Transform, With<WarpToLagoon>>,
    mut next_state: ResMut<NextState<GameScene>>,
) {
    let Ok(player_tf) = player_query.single() else {
        return;
    };
    for warp_tf in &warp_query {
        let distance = player_tf.translation.distance(warp_tf.translation);
        if distance < 1.0 {
            next_state.set(GameScene::LoadingLagoon);
        }
    }
}

// Loading -> Lagoon
pub fn go_to_lagoon(
    mut next_state: ResMut<NextState<GameScene>>,
    mut scene_spawn: ResMut<SceneSpawnPoint>,
) {
    scene_spawn.position = Some(Vec3::new(0.0, 2.0, 0.0));
    next_state.set(GameScene::Lagoon);
    println!("Entering Lagoon");
}

pub fn spawn_lagoon(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("maps/EvrmLagoon.glb"))),
        ApplyToonMaterial,
        Transform::from_xyz(0.0, 0.0, 0.0),
        CurrentScene,
    ));
    spawn_ground_colliders(&mut commands);
    //wooden bridge
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(2.4, 0.1, 7.03),
        Transform::from_xyz(-0.05, -1.3, -17.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
    //hut base
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(5.5, 0.1, 5.7),
        Transform::from_xyz(-7.42, 0.6, -19.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
    spawn_boat(
        &mut commands,
        &asset_server,
        Transform::from_xyz(65.04, 5.0, -87.5),
        GameScene::Lagoon,
    );
    spawn_lotus_leaf(
        &mut commands,
        &asset_server,
        Transform::from_xyz(3.0, 3.0, -25.0),
        GameScene::Lagoon,
    );
    spawn_lotus_flower(
        &mut commands,
        &asset_server,
        Transform::from_xyz(5.0, 3.0, -30.0),
        GameScene::Lagoon,
    );
    spawn_structure_roof(
        &mut commands,
        &asset_server,
        Transform::from_xyz(-5.0, 3.0, -15.0),
        GameScene::Lagoon,
    );
    spawn_structure_pf(
        &mut commands,
        &asset_server,
        Transform::from_xyz(65.0, 3.0, -95.0),
        GameScene::Lagoon,
    );
    
    //ground island left 1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(9.0, 8.2, 10.0),
        Transform::from_xyz(72.8, 0.0, -91.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
    //ground island left rock1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(2.0, 0.1, 2.0),
        Transform::from_xyz(67.0, 1.5, -92.58),
        DespawnOnExit(GameScene::Lagoon),
    ));
    //ground island left rock2
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(2.0, 0.1, 2.0),
        Transform::from_xyz(74.8, 7.0, -101.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
    //ground island left rock2
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(2.0, 0.1, 2.0),
        Transform::from_xyz(74.8, 9.5, -104.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
    //ground island left 2
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(8.0, 10.0, 8.0),
        Transform::from_xyz(72.8, 0.0, -107.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
    //Wall scene down
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(190.0, 10.0, 0.1),
        Transform::from_xyz(0.0, 0.0, 7.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
}

// แสงในฉาก Lagoon
pub fn setup_lagoon_light(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 30_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, -0.25, 0.0)),
        CurrentScene,
    ));
}

// Spawn portal สำหรับกลับ Floating Island
pub fn spawn_back_to_floating_island_portal(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let portal_position = Vec3::new(-6.1, 0.5,6.0);

    let mesh = meshes.add(Cuboid::new(2.0, 3.0, 0.4));

    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.75, 0.25, 0.75),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.2,
        metallic: 0.1,
        ..default()
    });

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(portal_position),
        WarpToFloatingIsland,
        CurrentScene,
    ));
}

// ตรวจว่าผู้เล่นเดินเข้าใกล้ประตูกลับ Floating Island หรือยัง
pub fn check_warp_back_to_floating_island(
    player_query: Query<&Transform, With<Player>>,
    warp_query: Query<&Transform, With<WarpToFloatingIsland>>,
    mut next_state: ResMut<NextState<GameScene>>,
) {
    let Ok(player_tf) = player_query.single() else {
        return;
    };

    for warp_tf in &warp_query {
        let distance = player_tf.translation.distance(warp_tf.translation);

        if distance < 1.0 {
            next_state.set(GameScene::LoadingFloatingIsland);
        }
    }
}
// 1. สร้าง Helper Function (สังเกตว่ารับเป็น &mut Commands)
fn spawn_ground_colliders(commands: &mut Commands) {
    //ground1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(192.0, 0.01, 21.6),
        Transform::from_xyz(0.0, 0.0, 0.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
    //ground slope
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(193.0, 0.001, 5.0),
        Transform::from_xyz(0.0, -1.3, -13.1)
            .with_rotation(Quat::from_rotation_x(-208.0_f32.to_radians())),
        DespawnOnExit(GameScene::Lagoon),
    ));
    //ground lake
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(200.0, 0.1, 255.0),
        Transform::from_xyz(0.0, -2.5, -30.0),
        DespawnOnExit(GameScene::Lagoon),
    ));
}
pub fn spawn_portal_to_volcano_in_lagoon(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let portal_position = Vec3::new(10.0, 1.0, -10.0);

    // let mesh = meshes.add(Cuboid::new(2.0, 3.0, 0.4));

    // let material = materials.add(StandardMaterial {
    //     base_color: Color::srgba(1.0, 0.35, 0.10, 0.80),
    //     alpha_mode: AlphaMode::Blend,
    //     perceptual_roughness: 0.2,
    //     metallic: 0.1,
    //     ..default()
    // });

    commands.spawn((
        // Mesh3d(mesh),
        // MeshMaterial3d(material),
        Transform::from_translation(portal_position),
        WarpToVolcano,
        CurrentScene,
    ));
}

pub fn check_warp_to_volcano(
    player_query: Query<&Transform, With<Player>>,
    warp_query: Query<&Transform, With<WarpToVolcano>>,
    mut next_state: ResMut<NextState<GameScene>>,
) {
    let Ok(player_tf) = player_query.single() else {
        return;
    };

    for warp_tf in &warp_query {
        let distance = player_tf.translation.distance(warp_tf.translation);

        if distance < 1.0 {
            next_state.set(GameScene::LoadingVolcano);
        }
    }
}
pub fn go_to_volcano(
    mut next_state: ResMut<NextState<GameScene>>,
    mut scene_spawn: ResMut<SceneSpawnPoint>,
) {
    scene_spawn.position = Some(Vec3::new(0.0, 5.0, 0.0));
    next_state.set(GameScene::Volcano);

    println!("Entering Volcano");
}