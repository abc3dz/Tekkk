use bevy::prelude::*;
use bevy::gltf::GltfAssetLabel;
use avian3d::prelude::*;

use crate::components::*;
use crate::cel_shader::*;
use crate::musical::*;
use crate::exit_dialog::ExitGameZone;

pub fn spawn_hub(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands.spawn((
        SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("maps/EvrmHub.glb"))),
        ApplyToonMaterial,
        CurrentScene,
    ));
    //ground
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(36.0, 0.1, 39.0),
        Transform::from_xyz(0.0, 0.0, 0.0),
        DespawnOnExit(GameScene::Hub),
    ));
    //floor
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(15.0, 0.1, 20.0),
        Transform::from_xyz(0.0, 0.05, 1.0),
        DespawnOnExit(GameScene::Hub),
    ));
    //wall back
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(32.0, 2.9, 0.3),
        Transform::from_xyz(0.0, 1.5, -15.7),
        DespawnOnExit(GameScene::Hub),
    ));
    //wall right
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 2.9, 32.0),
        Transform::from_xyz(15.8, 1.5, 0.0),
        DespawnOnExit(GameScene::Hub),
    ));
    //wall left
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 2.9, 32.0),
        Transform::from_xyz(-15.80, 1.5, 0.0),
        DespawnOnExit(GameScene::Hub),
    ));
    //wall front left
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(13.0, 2.9, 0.3),
        Transform::from_xyz(-9.5, 1.5, 16.0),
        DespawnOnExit(GameScene::Hub),
    ));
    //wall front right
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(13.0, 2.9, 0.3),
        Transform::from_xyz(9.5, 1.5, 16.0),
        DespawnOnExit(GameScene::Hub),
    ));
    
    //doorstopper
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(0.3, 6.0),
        Transform::from_xyz(0.0, 1.2, 16.5)
        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        DespawnOnExit(GameScene::Hub),
    ));
    //wall doorstopper right
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.5, 1.4, 0.3),
        Transform::from_xyz(-3.25, 1.0, 16.4),
        DespawnOnExit(GameScene::Hub),
    ));
    //wall front left
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.5, 1.4, 0.3),
        Transform::from_xyz(3.35, 1.0, 16.4),
        DespawnOnExit(GameScene::Hub),
    ));

    //chair wood
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.69, 0.1, 1.84),
        Transform::from_xyz(-14.17, 0.7,-13.2),
        DespawnOnExit(GameScene::Hub),
    ));
    //tree near cw 
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 3.0, 0.3),
        Transform::from_xyz(-12.6, 1.5,-14.0),
        DespawnOnExit(GameScene::Hub),
    ));
    //tree1 back
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 1.5, 0.3),
        Transform::from_xyz(-7.4, 0.75,-14.5),
        DespawnOnExit(GameScene::Hub),
    ));
    //tree2 back
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 1.5, 0.3),
        Transform::from_xyz(-5.8, 0.75,-14.11),
        DespawnOnExit(GameScene::Hub),
    ));
    //tree3 back
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(0.3, 1.5, 0.3),
        Transform::from_xyz(-4.0, 0.75,-13.65),
        DespawnOnExit(GameScene::Hub),
    ));
    //pillar back 1
    for i in 0..4 {
        let x = -7.3 + (14.6 / 3.0) * i as f32;
        commands.spawn((
            RigidBody::Static,
            Collider::cuboid(0.42, 3.0, 0.39),
            Transform::from_xyz(x, 1.5, -9.5),
            DespawnOnExit(GameScene::Hub),
        ));
    }
    //pillar back 2
    for x in [-2.4_f32, 2.29_f32] {
        commands.spawn((
            RigidBody::Static,
            Collider::cuboid(0.42, 3.0, 0.39),
            Transform::from_xyz(x, 1.5, -4.3),
            DespawnOnExit(GameScene::Hub),
        ));
    }
    //pillar back 3
    for i in 0..4 {
        let x = -7.3 + (14.6 / 3.0) * i as f32;
        commands.spawn((
            RigidBody::Static,
            Collider::cuboid(0.42, 3.0, 0.39),
            Transform::from_xyz(x, 1.5, 0.3),
            DespawnOnExit(GameScene::Hub),
        ));
    }
    //pillar back 4
    for x in [-2.4_f32, 2.35_f32] {
        commands.spawn((
            RigidBody::Static,
            Collider::cuboid(0.42, 3.0, 0.39),
            Transform::from_xyz(x, 1.5, 5.2),
            DespawnOnExit(GameScene::Hub),
        ));
    }
    //pillar front
    for x in [-7.39_f32, 7.29_f32] {
        commands.spawn((
            RigidBody::Static,
            Collider::cuboid(0.42, 3.0, 0.39),
            Transform::from_xyz(x, 1.5, 10.28),
            DespawnOnExit(GameScene::Hub),
        ));
    }
    //pipe
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.62, 1.62, 2.86),
        Transform::from_xyz(-9.0, 0.75,8.4),
        DespawnOnExit(GameScene::Hub),
    ));
    //barail
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(0.65, 1.0),
        Transform::from_xyz(14.85, 0.6,-12.98),
        DespawnOnExit(GameScene::Hub),
    ));
    //barai2
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(0.65, 1.0),
        Transform::from_xyz(14.85, 0.6,-10.89),
        DespawnOnExit(GameScene::Hub),
    ));
    //barai3
    commands.spawn((
        RigidBody::Static,
        Collider::cylinder(0.65, 1.0),
        Transform::from_xyz(12.84, 0.6,-11.85),
        DespawnOnExit(GameScene::Hub),
    ));
    //bush
    let start_z = -7.77;
    let end_z = 4.64;
    let count = 8usize;
    let step = (end_z - start_z) / (count - 1) as f32;
    for i in 0..count {
        let z = start_z + i as f32 * step;
        commands.spawn((
            RigidBody::Static,
            Collider::cylinder(0.09, 0.7),
            Transform::from_xyz(14.41, 0.55, z),
            DespawnOnExit(GameScene::Hub),
        ));
    }
    //mountain back
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(55.0, 15.0, 1.0),
        Transform::from_xyz(0.0, 0.0,-18.6),
        DespawnOnExit(GameScene::Hub),
    ));
    //mountain left
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 15.0, 55.0),
        Transform::from_xyz(-18.0, 0.0,0.0),
        DespawnOnExit(GameScene::Hub),
    ));
    //mountain right
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 15.0, 55.0),
        Transform::from_xyz(18.0, 0.0,0.0),
        DespawnOnExit(GameScene::Hub),
    ));
    //end scene
    commands.spawn((
        RigidBody::Static,
        Collider::cuboid(55.0, 15.0, 1.0),
        Transform::from_xyz(0.0, 0.0,19.35),
        DespawnOnExit(GameScene::Hub),
    ));
    //musical instument
    spawn_drum_at(&mut commands,&asset_server,Transform::from_xyz(0.0, 0.05, 7.5),);
    spawn_bass_at(&mut commands,&asset_server,Transform::from_xyz(-2.4, 0.05, 8.5),);
    spawn_guitar_at(&mut commands,&asset_server,Transform::from_xyz(-1.4, 0.05, 9.5),);
    spawn_turntable_at(&mut commands,&asset_server,Transform::from_xyz(2.4, 0.05, 8.5),);
    spawn_amp_bass_at(&mut commands, &asset_server, Transform::from_xyz(-2.4, 0.05, 10.0));
    spawn_amp_guitar_at(&mut commands, &asset_server, Transform::from_xyz(-1.4, 0.05, 10.0));
    spawn_amp_turntable_at(&mut commands, &asset_server, Transform::from_xyz(2.4, 0.05, 10.0));
    //warp
    commands.spawn((
        WarpToDesert,
        CurrentScene,
        Sensor,
        Collider::cuboid(2.0, 2.0, 1.0),
        Transform::from_xyz(0.0, 1.0, -15.0),
        DespawnOnExit(GameScene::Hub),
    ));
    commands.spawn((
        WarpToLagoon,
        CurrentScene,
        Sensor,
        Collider::cuboid(2.0, 2.0, 1.0),
        Transform::from_xyz(14.0, 2.2, -15.0),
        DespawnOnExit(GameScene::Hub),
    ));
    // eater egg
    commands.spawn((
        EaterEgg,
        Sensor,
        Collider::cuboid(2.0, 2.0, 2.0),
        CollidingEntities::default(),
        Transform::from_xyz(-14.35, 2.2, -14.8),
        DespawnOnExit(GameScene::Hub),
    ));
    // Exit game zone
    commands.spawn((
        ExitGameZone,
        Sensor,
        Collider::cuboid(12.0, 2.0, 2.0),
        CollidingEntities::default(),
        Transform::from_xyz(-0.156, 0.830, 18.570),
        DespawnOnExit(GameScene::Hub),
    ));
    //sound
    commands.spawn((
        AudioPlayer::new(asset_server.load("sounds/BGM_StartScene_40.ogg")),
        PlaybackSettings{mode: bevy::audio::PlaybackMode::Loop, volume:  bevy::audio::Volume::Linear(1.0), ..default()},
        MusicAudio,
        DespawnOnExit(GameScene::Hub),
    ));
    //txt
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            right: Val::Px(12.0),
            ..default()
        },
        Text::new("Tekkk V.0.0.4"),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextColor(Color::WHITE),
        CurrentScene,
        DespawnOnExit(GameScene::Hub),
    ));

}
pub fn go_to_hub(
    mut next_state: ResMut<NextState<GameScene>>,
    mut scene_spawn: ResMut<SceneSpawnPoint>,
) {
    scene_spawn.position = Some(Vec3::new(0.0, 2.0, 0.0));
    next_state.set(GameScene::Hub);
}

pub fn setup_hub_light(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 50_000.0,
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

pub fn eater_egg_collision_system(
    // สมมติว่าคุณมี component ชื่อ Player แปะไว้ที่ entity ของผู้เล่น
    // ถ้าใช้ชื่ออื่น หรือใช้ Tag อื่นๆ ก็เปลี่ยน With<Player> ได้นะครับ
    player_query: Query<Entity, With<Player>>, 
    egg_query: Query<(Entity, &CollidingEntities), With<EaterEgg>>,
    mut mastery_query: Query<&mut ElementMastery>,
    mut commands: Commands,
) {
    // ดึง Entity ของผู้เล่นมา
    let Ok(player_entity) = player_query.single() else {
        return;
    };

    // วนเช็คไข่ทุกฟอง (เผื่ออนาคตมีหลายฟอง)
    for (egg_entity, colliding_entities) in egg_query.iter() {
        // ถ้าผู้เล่นอยู่ในลิสต์ Entity ที่กำลังชนกับไข่ฟองนี้
        if colliding_entities.contains(&player_entity) {
            if let Ok(mut mastery) = mastery_query.get_mut(player_entity) {
                // ปั๊ม Wind EXP รวดเดียว 1200!
                mastery.wind.exp += 1200;
                
                // สั่ง despawn ไข่ทิ้งเพื่อไม่ให้บวกค่าซ้ำทุกเฟรม
                // (ไข่จะกลับมาเกิดใหม่ตอนเข้าฉาก Hub ครั้งถัดไป เพราะ DespawnOnExit ทำงานตอนออกฉาก)
                commands.entity(egg_entity).despawn();
            }
            break; // ชนแล้ว จัดการเสร็จแล้ว จบการทำงานรอบนี้ได้เลย
        }
    }
}