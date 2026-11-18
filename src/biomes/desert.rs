use bevy::prelude::*;
use bevy::gltf::GltfAssetLabel;
use avian3d::prelude::*;

use crate::components::*;
use crate::cel_shader::*;

pub fn spawn_desert(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("maps/EvrmDesert.glb"))),
        ApplyToonMaterial,
        Transform::from_xyz(0.0, -0.1, 0.0),
        CurrentScene,
    ));
    //ground
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(50.0, 0.1, 109.0),
        Transform::from_xyz(0.0, 0.0, 0.0),
        DespawnOnExit(GameScene::Desert),
    ));
    //warp to hub
    commands.spawn((
        CurrentScene,
        WarpToHub,
        Collider::cuboid(53.0, 2.0, 0.5),
        Transform::from_xyz(0.0, 0.5, 35.0),
        DespawnOnExit(GameScene::Desert),
    ));
    //warp to Floating Island
    commands.spawn((
        CurrentScene,
        WarpToFloatingIsland,
        Collider::cuboid(2.0, 2.0, 1.0),
        Transform::from_xyz(17.5, 1.0, -48.0),
        DespawnOnExit(GameScene::Desert),
    ));
    
    //mountain left
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 10.0, 100.0),
        Transform::from_xyz(-25.0, 0.0, 0.0),
        DespawnOnExit(GameScene::Desert),
    ));
    //mountain right
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 10.0, 110.0),
        Transform::from_xyz(25.0, 0.0, 0.0),
        DespawnOnExit(GameScene::Desert),
    ));
    //mountain back
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(100.0, 10.0, 0.3),
        Transform::from_xyz(0.0, 0.0, -55.0),
        DespawnOnExit(GameScene::Desert),
    ));
    //pillar down left
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 8.0, 1.0),
        Transform::from_xyz(13.0, 0.0,-47.0),
        DespawnOnExit(GameScene::Desert),
    ));
    //pillar down right
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 8.0, 1.0),
        Transform::from_xyz(19.7, 0.0,-45.6),
        DespawnOnExit(GameScene::Desert),
    ));
    //pillar top left
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 8.0, 1.0),
        Transform::from_xyz(15.2, 0.0,-51.86),
        DespawnOnExit(GameScene::Desert),
    ));
    //pillar top right
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 8.0, 1.0),
        Transform::from_xyz(20.0, 0.0,-52.86),
        DespawnOnExit(GameScene::Desert),
    ));
    //stand
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(2.92, 0.187, 3.11),
        Transform::from_xyz(17.5, 0.0,-48.11),
        DespawnOnExit(GameScene::Desert),
    ));
    //castle base
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(12.3, 2.4, 15.0),
        Transform::from_xyz(-12.51, 0.0,-49.5),
        DespawnOnExit(GameScene::Desert),
    ));
    //castle right wall
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 8.5, 15.0),
        Transform::from_xyz(-7.2, 0.0,-49.5),
        DespawnOnExit(GameScene::Desert),
    ));
    //castle left wall
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 8.5, 15.0),
        Transform::from_xyz(-18.2, 0.0,-49.5),
        DespawnOnExit(GameScene::Desert),
    ));
    //castle back wall
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(12.5, 8.5, 1.0),
        Transform::from_xyz(-12.6, 0.0,-54.0),
        DespawnOnExit(GameScene::Desert),
    ));
    //castle front left wall
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(4.0, 8.5, 1.0),
        Transform::from_xyz(-14.95, 0.0,-42.57),
        DespawnOnExit(GameScene::Desert),
    ));
    //castle front right wall
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(4.0, 8.5, 1.0),
        Transform::from_xyz(-9.58, 0.0,-42.57),
        DespawnOnExit(GameScene::Desert),
    ));
    //castle front top wall
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(2.0, 1.0, 1.0),
        Transform::from_xyz(-12.67, 4.20,-42.57),
        DespawnOnExit(GameScene::Desert),
    ));
    //castle front stair
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 0.9, 2.5),
        Transform::from_xyz(-12.26, 0.2,-41.07).with_rotation(Quat::from_rotation_x(25f32.to_radians())),
        DespawnOnExit(GameScene::Desert),
    ));
    //cactus wall
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 3.2, 0.9),
        Transform::from_xyz(-18.1, 0.0,3.25),
        DespawnOnExit(GameScene::Desert),
    ));
    //cactus end
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 4.2, 0.9),
        Transform::from_xyz(-7.26, 0.0,8.2),
        DespawnOnExit(GameScene::Desert),
    ));
    //rock end
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.4, 2.9, 1.87),
        Transform::from_xyz(-12.9, 0.0,10.81),
        DespawnOnExit(GameScene::Desert),
    ));
    //end
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(55.0, 10.0, 1.0),
        Transform::from_xyz(0.0, 0.0,36.82),
        DespawnOnExit(GameScene::Desert),
    ));
    
    
    //sound
    commands.spawn((
        AudioPlayer::new(asset_server.load("sounds/BGM_Dimension.ogg")),
        PlaybackSettings{mode: bevy::audio::PlaybackMode::Loop, volume:  bevy::audio::Volume::Linear(0.1), ..default()},
        MusicAudio,
        DespawnOnExit(GameScene::Desert),
    ));

    // ---------- Warp to Floating Island Particles ----------
    let floating_warp_center = Vec3::new(17.5, 0.0, -48.0);

    // ใช้แผ่นสี่เหลี่ยมขนาด 1.0 x 1.0 เมตร
    // แล้วสุ่ม scale 0.5 - 1.5 ทำให้ขนาดจริงอยู่ที่ประมาณ 0.5 - 1.5 เมตร
    // ถ้าต้องการให้ particle เล็กลงกว่านี้ ให้แก้ base_particle_size เป็น 0.5
    let base_particle_size = 0.5;

    let min_scale = 0.3;
    let max_scale = 0.8;

    let particle_mesh = meshes.add(Cuboid::new(
        base_particle_size,
        base_particle_size,
        0.02,
    ));

    let particle_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.30, 0.75, 1.00, 0.90),
        perceptual_roughness: 0.9,
        metallic: 0.0,
        double_sided: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    let particle_count: u32 = 30;

    for i in 0..particle_count {
        let angle = hash01(i.wrapping_mul(11u32) + 101u32) * std::f32::consts::TAU;
        let radius = 0.25 + hash01(i.wrapping_mul(17u32) + 202u32) * 0.70;
        let base_y = floating_warp_center.y + 0.35 + hash01(i.wrapping_mul(23u32) + 303u32) * 2.10;
        let scale = min_scale + hash01(i.wrapping_mul(29u32) + 404u32) * (max_scale - min_scale);
        let phase = hash01(i.wrapping_mul(31u32) + 505u32) * std::f32::consts::TAU;
        let speed = 0.70 + hash01(i.wrapping_mul(37u32) + 606u32) * 1.30;
        let amplitude = 0.10 + hash01(i.wrapping_mul(41u32) + 707u32) * 0.35;
        let position = Vec3::new(
            floating_warp_center.x + angle.cos() * radius,
            base_y,
            floating_warp_center.z + angle.sin() * radius,
        );

        commands.spawn((
            Name::new("FloatingIslandWarpParticle"),
            Mesh3d(particle_mesh.clone()),
            MeshMaterial3d::<StandardMaterial>(particle_material.clone()),
            Transform::from_translation(position)
                .with_scale(Vec3::splat(scale))
                .with_rotation(Quat::from_rotation_y(phase)),
            FloatingWarpParticle {
                base_y,
                phase,
                speed,
                amplitude,
            },
            DespawnOnExit(GameScene::Desert),
        ));
    }
}
pub fn go_to_desert(
    mut next_state: ResMut<NextState<GameScene>>,
    mut scene_spawn: ResMut<SceneSpawnPoint>,
) {
    scene_spawn.position = Some(Vec3::new(0.0, 2.0, 21.7));
    next_state.set(GameScene::Desert);
}
pub fn check_warp_to_desert(
    player_query: Query<&Transform, With<Player>>,
    warp_query: Query<&Transform, With<WarpToDesert>>,
    mut next_state: ResMut<NextState<GameScene>>,
) {
    let Ok(player_tf) = player_query.single()
    else { return };

    for warp_tf in &warp_query {
        let distance = player_tf.translation.distance(warp_tf.translation);

        if distance < 0.5 {
            next_state.set(GameScene::LoadingDesert);
        }
    }
}

pub fn check_warp_to_hub(
    player_query: Query<&Transform, With<Player>>,
    warp_query: Query<&Transform, With<WarpToHub>>,
    mut next_state: ResMut<NextState<GameScene>>,
) {
    let Ok(player_tf) = player_query.single() 
    else { return };

    for warp_tf in &warp_query {
        let distance = player_tf.translation.distance(warp_tf.translation);
        if distance < 0.5 {
            next_state.set(GameScene::LoadingHub);
        }
    }
}

pub fn setup_desert_light(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 15_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -0.8,
            -0.3,
            0.0,
        )),
        CurrentScene,
    ));
}

pub fn hash01(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9u32);
    x ^= x >> 16;
    x = x.wrapping_mul(0x21F0_AAADu32);
    x ^= x >> 15;
    x = x.wrapping_mul(0x735A_2D97u32);
    x ^= x >> 15;

    x as f32 / u32::MAX as f32
}

pub fn animate_floating_warp_particles(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &FloatingWarpParticle)>,
) {
    let t = time.elapsed().as_secs_f32();

    for (mut transform, particle) in &mut query {
        transform.translation.y = particle.base_y
            + (t * particle.speed + particle.phase).sin() * particle.amplitude;

        // ถ้าอยากให้หมุนช้า ๆ ด้วย สามารถเปิดบรรทัดนี้ได้ครับ
        transform.rotation = Quat::from_rotation_y(t * 0.3 + particle.phase);
    }
}