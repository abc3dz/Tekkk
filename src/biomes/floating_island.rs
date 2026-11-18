use bevy::prelude::*;
use bevy::gltf::GltfAssetLabel;
use avian3d::prelude::*;

use crate::components::*;
use crate::cel_shader::*;

use super::desert::*;

#[derive(Component)]
pub struct LocalWarpGate {
    pub destination: Vec3,
    pub radius: f32,
}
#[derive(Component)]
pub struct WarpGateArrow {
    pub base_y: f32,     // ตำแหน่งเริ่มต้น (local เทียบพ่อ)
    pub rise: f32,       // ระยะที่ลอยขึ้น (เมตร)
    pub cycle_time: f32, // วินาทีต่อ 1 รอบ
    pub phase: f32,      // 0.0..1.0 เหลื่อมรอบระหว่างประตู
}

pub fn spawn_floating_island(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("maps/EvrmFloatingIsland.glb"))),
        ApplyToonMaterial,
        Transform::from_xyz(0.0, -0.1, 0.0),
        CurrentScene,
    ));
    //ground1
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(9.0, 0.1),
        Transform::from_xyz(0.0, 0.0, 0.0),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //ground1 WarptoDesert
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(7.0, 0.1),
        Transform::from_xyz(-19.05, -0.4, 2.5),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //warp to desert
    commands.spawn((
        WarpToDesert,
        CurrentScene,
        Sensor,
        Collider::cuboid(2.0, 2.0, 1.0),
        Transform::from_xyz(-19.3, 0.0, 1.12),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //pillar1/1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 8.0, 0.8),
        Transform::from_xyz(-16.68, 0.0,-2.1),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //pillar1/2
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 8.0, 0.8),
        Transform::from_xyz(-16.68, 0.0,4.8),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //pillar1/3
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 8.0, 0.8),
        Transform::from_xyz(-22.0, 0.0,-2.1),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //pillar1/4
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 8.0, 0.8),
        Transform::from_xyz(-22.0, 0.0,4.61),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    // ---------- Warp to Desert Particles ----------
    let desert_warp_center = Vec3::new(-19.3, 0.0, 1.12);
    let base_particle_size = 0.5;
    let min_scale = 0.3;
    let max_scale = 0.8;
    let particle_mesh = meshes.add(Cuboid::new(
        base_particle_size,
        base_particle_size,
        0.02,
    ));
    let particle_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.68, 0.5, 0.29, 0.90),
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
        let base_y = desert_warp_center.y + 0.35 + hash01(i.wrapping_mul(23u32) + 303u32) * 2.10;
        let scale = min_scale + hash01(i.wrapping_mul(29u32) + 404u32) * (max_scale - min_scale);
        let phase = hash01(i.wrapping_mul(31u32) + 505u32) * std::f32::consts::TAU;
        let speed = 0.70 + hash01(i.wrapping_mul(37u32) + 606u32) * 1.30;
        let amplitude = 0.10 + hash01(i.wrapping_mul(41u32) + 707u32) * 0.35;
        let position = Vec3::new(
            desert_warp_center.x + angle.cos() * radius,
            base_y,
            desert_warp_center.z + angle.sin() * radius,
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
            DespawnOnExit(GameScene::FloatingIsland),
        ));
    }
    //ground Warp 1 toGround2
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(4.0, 0.1),
        Transform::from_xyz(6.3, 1.0,-17.0),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //Local Warp Gates
    commands.spawn((
        LocalWarpGate {
            destination: Vec3::new(15.7, 22.7, -31.7),
            radius: 1.5,
        },
        Sensor,
        Collider::cuboid(2.0, 3.0, 1.0),
        Transform::from_xyz(6.3, 1.0,-16.6),
        CurrentScene,
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    let warp_gate_mesh = meshes.add(Cone::default());
    let gate1_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.0, 0.0, 0.9),
        perceptual_roughness: 0.03,
        metallic: 0.03,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Name::new("WarpGateArrow1"),
        Mesh3d(warp_gate_mesh.clone()),
        MeshMaterial3d(gate1_material),
        Transform::from_xyz(6.3, 2.0, -16.6),
        WarpGateArrow { base_y: 2.0, rise: 1.2, cycle_time: 1.6, phase: 0.0 },
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //three 1/1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 2.62, 0.3),
        Transform::from_xyz(-3.06, 0.0,-1.38),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //three 1/3
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 2.1, 0.3),
        Transform::from_xyz(0.35, 0.0,5.2),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //rock 1/1 left
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.35, 0.8, 0.5),
        Transform::from_xyz(-4.72, 0.0,3.0),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //rock 1/2 right
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.5, 0.8, 0.3),
        Transform::from_xyz(6.5, 0.0,0.29),
        DespawnOnExit(GameScene::FloatingIsland),
    ));

    //ground2
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(14.0, 0.1),
        Transform::from_xyz(8.7, 20.95, -13.1),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //groundWarp2to3
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(4.0, 0.1),
        Transform::from_xyz(15.7, 22.7, -33.7),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //door2 up to 3
    commands.spawn((
        LocalWarpGate {
            destination: Vec3::new(41.0, 36.0, -38.0),
            radius: 1.5,
        },
        Sensor,
        Collider::cuboid(2.0, 3.0, 1.0),
        Transform::from_xyz(17.0, 22.7, -33.7),
        CurrentScene,
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    let gate2_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.0, 0.0, 0.9),
        perceptual_roughness: 0.03,
        metallic: 0.03,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Name::new("WarpGateArrow2up"),
        Mesh3d(warp_gate_mesh.clone()),
        MeshMaterial3d(gate2_material),
        Transform::from_xyz(17.0, 23.0, -33.7),
        WarpGateArrow { base_y: 23.0, rise: 1.2, cycle_time: 1.6, phase: 0.5 },
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //door2 down to 1
    commands.spawn((
        LocalWarpGate {
            destination: Vec3::new(6.3, 1.0,-14.0),
            radius: 1.5,
        },
        Sensor,
        Collider::cuboid(2.0, 3.0, 1.0),
        Transform::from_xyz(14.0, 22.7, -33.7),
        CurrentScene,
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    // Arrow ลง: door2 -> 1
    let gate2_down_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.25, 0.65, 1.0, 0.9), // ฟ้า = ลง / แดง = ขึ้น
        perceptual_roughness: 0.03,
        metallic: 0.03,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let arrow2_down = Vec3::new(14.0, 22.7 + 1.8, -33.7);
    commands.spawn((
        Name::new("WarpGateArrow2down"),
        Mesh3d(warp_gate_mesh.clone()),
        MeshMaterial3d(gate2_down_material),
        Transform::from_translation(arrow2_down),
        WarpGateArrow {
            base_y: arrow2_down.y,   // 24.5
            rise: -1.2,              // <- ลบ = ชี้ลง + เลื่อนลง
            cycle_time: 1.6,
            phase: 0.25,             // เหลื่อมกับลูกศรขึ้นบนแท่นเดียวกัน
        },
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //three 2/1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 2.3, 0.3),
        Transform::from_xyz(6.1, 21.78,-23.55),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //three 2/2
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 2.3, 0.3),
        Transform::from_xyz(18.4, 21.78,-17.62),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //three 2/3
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 2.3, 0.3),
        Transform::from_xyz(1.0, 21.78,-15.14),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //three 2/4
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 2.3, 0.3),
        Transform::from_xyz(10.96, 21.78,-7.16),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //rock 2/1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.2, 1.85, 1.87),
        Transform::from_xyz(3.9, 20.95,-5.2),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //rock 2/2
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 0.3, 0.3),
        Transform::from_xyz(14.58, 20.95,-3.29),
        DespawnOnExit(GameScene::FloatingIsland),
    ));

    //ground3
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(12.0, 0.1),
        Transform::from_xyz(41.0, 34.4, -23.12),
        DespawnOnExit(GameScene::FloatingIsland),
    ));    
    //rock 3/1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.4, 2.9, 1.87),
        Transform::from_xyz(33.2, 34.4,-22.59),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //three 3/1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 5.1, 0.3),
        Transform::from_xyz(43.21, 34.4,-28.75),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //three 3/2
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 4.1, 0.3),
        Transform::from_xyz(40.4, 35.23,-14.59),
        DespawnOnExit(GameScene::FloatingIsland),
    ));

    //ground 3 warp down to 2
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(4.0, 0.1),
        Transform::from_xyz(40.5, 35.9, -40.7),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //door3 warp down to 2
    commands.spawn((
        LocalWarpGate {
            destination: Vec3::new(15.7, 22.7, -31.7),
            radius: 1.5,
        },
        Sensor,
        Collider::cuboid(2.0, 3.0, 1.0),
        Transform::from_xyz(40.0, 36.0, -40.7),
        CurrentScene,
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    // Arrow ลง: door3 -> 2
    let gate3_down_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.25, 0.65, 1.0, 0.9),
        perceptual_roughness: 0.03,
        metallic: 0.03,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let arrow3_down = Vec3::new(40.0, 35.5 + 1.8, -40.7); // ถ้าประตูคุณอยู่ y=36.0 ก็ใช้ 36.0 + 1.8
    commands.spawn((
        Name::new("WarpGateArrow3down"),
        Mesh3d(warp_gate_mesh.clone()),
        MeshMaterial3d(gate3_down_material),
        Transform::from_translation(arrow3_down),
        WarpGateArrow {
            base_y: arrow3_down.y,   // 37.3
            rise: -1.2,
            cycle_time: 1.6,
            phase: 0.75,
        },
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //ground4
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(7.5, 0.1),
        Transform::from_xyz(68.0, 34.4, -20.62),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //pillar4/1
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 8.0, 0.8),
        Transform::from_xyz(64.7, 34.4,-23.96),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //pillar4/2
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 8.0, 0.8),
        Transform::from_xyz(64.7, 34.4,-17.12),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //pillar4/3
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 8.0, 0.8),
        Transform::from_xyz(70.1, 34.4,-23.96),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //pillar4/4
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.8, 8.0, 0.8),
        Transform::from_xyz(70.1, 34.4,-17.12),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //warp to lagoon
    commands.spawn((
        WarpToLagoon,
        CurrentScene,
        Sensor,
        Collider::cuboid(2.0, 2.0, 1.0),
        //Transform::from_xyz(5.0, 1.0, 0.6),
        Transform::from_xyz(67.5, 35.4, -20.62),
        DespawnOnExit(GameScene::FloatingIsland),
    ));
    //warp to lagoon particles
    let lagoon_warp_center = Vec3::new(67.5, 34.4, -20.62);
    let particle_material2 = materials.add(StandardMaterial {
        base_color: Color::srgba(0.24, 0.40, 0.26, 0.90),
        
        perceptual_roughness: 0.9,
        metallic: 0.0,
        double_sided: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    for i in 0..particle_count {
        let angle = hash01(i.wrapping_mul(11u32) + 101u32) * std::f32::consts::TAU;
        let radius = 0.25 + hash01(i.wrapping_mul(17u32) + 202u32) * 0.70;
        let base_y = lagoon_warp_center.y + 0.35 + hash01(i.wrapping_mul(23u32) + 303u32) * 2.10;
        let scale = min_scale + hash01(i.wrapping_mul(29u32) + 404u32) * (max_scale - min_scale);
        let phase = hash01(i.wrapping_mul(31u32) + 505u32) * std::f32::consts::TAU;
        let speed = 0.70 + hash01(i.wrapping_mul(37u32) + 606u32) * 1.30;
        let amplitude = 0.10 + hash01(i.wrapping_mul(41u32) + 707u32) * 0.35;
        let position = Vec3::new(
            lagoon_warp_center.x + angle.cos() * radius,
            base_y,
            lagoon_warp_center.z + angle.sin() * radius,
        );

        commands.spawn((
            Name::new("FloatingIslandWarpParticle"),
            Mesh3d(particle_mesh.clone()),
            MeshMaterial3d::<StandardMaterial>(particle_material2.clone()),
            Transform::from_translation(position)
                .with_scale(Vec3::splat(scale))
                .with_rotation(Quat::from_rotation_y(phase)),
            FloatingWarpParticle {
                base_y,
                phase,
                speed,
                amplitude,
            },
            DespawnOnExit(GameScene::FloatingIsland),
        ));
    }
    
    //sound
    commands.spawn((
        AudioPlayer::new(asset_server.load("sounds/BGM_Dimension.ogg")),
        PlaybackSettings{mode: bevy::audio::PlaybackMode::Loop, volume:  bevy::audio::Volume::Linear(0.1), ..default()},
        MusicAudio,
        DespawnOnExit(GameScene::FloatingIsland),
    ));
}

pub fn go_to_floating_island(
    mut next_state: ResMut<NextState<GameScene>>,
    mut scene_spawn: ResMut<SceneSpawnPoint>,
) {
    scene_spawn.position = Some(Vec3::new(0.0, 2.0, 0.0));
    next_state.set(GameScene::FloatingIsland);
    println!("Entering FloatingIsland");
}

pub fn check_warp_to_floating_island(
    player_query: Query<&Transform, With<Player>>,
    warp_query: Query<&Transform, With<WarpToFloatingIsland>>,
    mut next_state: ResMut<NextState<GameScene>>,
) {
    let Ok(player_tf) = player_query.single() else { return };
    for warp_tf in &warp_query {
        let distance = player_tf.translation.distance(warp_tf.translation);
        if distance < 0.5 {
            next_state.set(GameScene::LoadingFloatingIsland);
        }
    }
}

pub fn check_warp_to_desert_from_floating(
    player_query: Query<&Transform, With<Player>>,
    warp_query: Query<&Transform, With<WarpToDesert>>, // ใช้ Component เดิมเพื่อเดินทางกลับ
    mut next_state: ResMut<NextState<GameScene>>,
) {
    let Ok(player_tf) = player_query.single() else { return };
    for warp_tf in &warp_query {
        let distance = player_tf.translation.distance(warp_tf.translation);
        if distance < 0.5 {
            next_state.set(GameScene::LoadingDesert);
        }
    }
}

pub fn setup_floating_island_light(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 40_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ,-0.8,-0.3,0.0)),
        CurrentScene,
    ));
}

pub fn update_local_warp_gates(
    time: Res<Time>,
    mut player_query: Query<
        (&mut Transform, Option<&mut LinearVelocity>),
        (With<Player>, Without<LocalWarpGate>),
    >,
    gate_query: Query<(&Transform, &LocalWarpGate), Without<Player>>,
    mut cooldown: Local<f32>,
) {
    const WARP_COOLDOWN: f32 = 1.0;

    if *cooldown > 0.0 {
        *cooldown -= time.delta().as_secs_f32();

        if *cooldown < 0.0 {
            *cooldown = 0.0;
        }

        return;
    }

    let Ok((mut player_tf, player_vel)) = player_query.single_mut() else {
        return;
    };

    let mut target_destination: Option<Vec3> = None;

    for (gate_tf, gate) in &gate_query {
        let distance = player_tf.translation.distance(gate_tf.translation);

        if distance < gate.radius {
            target_destination = Some(gate.destination);
            break;
        }
    }

    if let Some(destination) = target_destination {
        player_tf.translation = destination;

        if let Some(mut vel) = player_vel {
            vel.0 = Vec3::ZERO;
        }

        *cooldown = WARP_COOLDOWN;
    }
}

pub fn animate_warp_gate_arrows(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut query: Query<(&mut Transform, &WarpGateArrow, &MeshMaterial3d<StandardMaterial>)>,
) {
    
    let t = time.elapsed_secs();

    for (mut tf, arrow, mat) in &mut query {
        // p วน 0..1 ตาม cycle_time
        let p = (t / arrow.cycle_time + arrow.phase).fract();

        // ease-out: ลอยขึ้นแล้วชะลอค้างอยู่ด้านบน
        let eased = 1.0 - (1.0 - p) * (1.0 - p);
        tf.translation.y = arrow.base_y + eased * arrow.rise;

        // หมุนเบาๆ ให้ดูเป็นของมีชีวิต ไม่ใช่ก้อนนิ่ง
        tf.rotation = Quat::from_rotation_y(t * 0.8);

        // จางหายช่วงท้ายรอบ แล้วกลับมาทึบใหม่ที่จุดล่าง = อ่านว่า "ขึ้น"
        let alpha = if p < 0.6 { 0.9 } else { 0.9 * (1.0 - (p - 0.6) / 0.4) };
        if let Some(m) = materials.get_mut(&mat.0) {
            m.base_color.set_alpha(alpha);
        }
        // ทิศอ่านจากเครื่องหมาย rise: ลบ = คว่ำหัวลง
        let flip = if arrow.rise < 0.0 {
            Quat::from_rotation_x(std::f32::consts::PI)
        } else {
            Quat::IDENTITY
        };
        tf.rotation = Quat::from_rotation_y(t * 0.8) * flip;
    }
}