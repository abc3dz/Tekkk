use crate::biomes::boat::spawn_boat;
use crate::cel_shader::*;
use crate::components::*;
use avian3d::prelude::*;
use bevy::prelude::*;

const WARP_DISTANCE: f32 = 1.0;

// ประตูจาก Lagoon -> Volcano
pub fn spawn_portal_to_volcano_in_lagoon(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let portal_position = Vec3::new(0.0, 1.5, -50.0);

    let mesh = meshes.add(Cuboid::new(2.0, 3.0, 0.4));

    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.35, 0.10, 0.80),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.2,
        metallic: 0.1,
        ..default()
    });

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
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

        if distance < WARP_DISTANCE {
            next_state.set(GameScene::LoadingVolcano);
        }
    }
}

pub fn go_to_volcano(
    mut next_state: ResMut<NextState<GameScene>>,
    mut scene_spawn: ResMut<SceneSpawnPoint>,
) {
    scene_spawn.position = Some(Vec3::new(0.0, 2.5, 0.0));
    next_state.set(GameScene::Volcano);

    println!("Entering Volcano");
}

pub fn spawn_volcano(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    // mut meshes: ResMut<Assets<Mesh>>,
    // mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("maps/EvrmVolcano.glb"))),
        ApplyToonMaterial,
        Transform::from_xyz(0.0, 0.0, 0.0),
        CurrentScene,
    ));
    //ground1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(90.0, 0.1, 90.0),
        Transform::from_xyz(0.0, 0.0, 0.0),
        DespawnOnExit(GameScene::Volcano),
    ));
    //volcano
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(9.0, 3.0),
        Transform::from_xyz(0.0, 0.0, -23.0),
        DespawnOnExit(GameScene::Volcano),
    ));
}

pub fn setup_volcano_light(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 20_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, -0.25, 0.0)),
        CurrentScene,
    ));
}

pub fn spawn_back_to_lagoon_portal(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let portal_position = Vec3::new(0.0, 1.5, 10.0);

    let mesh = meshes.add(Cuboid::new(2.0, 3.0, 0.4));

    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.15, 0.85, 1.0, 0.80),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.2,
        metallic: 0.1,
        ..default()
    });

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(portal_position),
        WarpToLagoon,
        CurrentScene,
    ));
}

pub fn check_warp_back_to_lagoon(
    player_query: Query<&Transform, With<Player>>,
    warp_query: Query<&Transform, With<WarpToLagoon>>,
    mut next_state: ResMut<NextState<GameScene>>,
) {
    let Ok(player_tf) = player_query.single() else {
        return;
    };

    for warp_tf in &warp_query {
        let distance = player_tf.translation.distance(warp_tf.translation);

        if distance < WARP_DISTANCE {
            next_state.set(GameScene::LoadingLagoon);
        }
    }
}
