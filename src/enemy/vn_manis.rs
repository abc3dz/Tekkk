use avian3d::prelude::*;
use bevy::{
    gltf::GltfAssetLabel,
    prelude::*,
};

use crate::cel_shader::*;
use crate::components::*;
use crate::npc::practice_common::*;
use crate::player::*;
use crate::camera::*;
use crate::pause_menu::GameMode;

use super::vn_manis_cpn::*;

#[derive(Component, Debug)]
pub struct EnemyManis;

pub struct VnManisPlugin;

impl Plugin for VnManisPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ManisRespawnTimer(Timer::from_seconds(1.0, TimerMode::Once)))
            .init_resource::<ManisSpawnedCount>()
            .init_resource::<ManisDefeatedCount>()
            .init_resource::<ManisGroupAggro>()
            .add_systems(
                OnEnter(GameScene::Volcano),
                (
                    reset_enemy_manis_wave,
                    setup_manis_animation_graph,
                ),
            )
            .add_systems(
                Update,
                (
                    spawn_enemy_manis,
                    setup_manis_animation_player,
                    alert_manis_group_when_attacked,
                    enemy_manis_chase_player,
                    update_manis_animation,
                    update_manis_hurt_and_dead,
                    spawn_manis_punch_hitbox,
                    manis_punch_hit_player,
                    despawn_manis_punch_hitbox,
                )
                    .chain()
                    .run_if(in_state(GameScene::Volcano).and(in_state(GameMode::Playing))),
            );
    }
}

const MANIS_SPAWN_POSITION: Vec3 = Vec3::new(0.0, 1.0, -1.0);
const MANIS_MAX_ALIVE: usize = 3;
//const MANIS_CHASE_RANGE: f32 = 10.0;
const MANIS_STOP_DISTANCE: f32 = 1.0;
const MANIS_MOVE_SPEED: f32 = 3.0;
const MANIS_PATROL_RADIUS: f32 = 8.0;
const MANIS_AGGRO_DURATION: f32 = 8.0;

fn spawn_enemy_manis(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    defeated_count: Res<ManisDefeatedCount>,
    mut spawned_count: ResMut<ManisSpawnedCount>,
    manis_query: Query<(), With<EnemyManis>>,
) {
    // ถ้าแพ้ครบแล้ว ไม่ต้อง spawn เพิ่ม
    if defeated_count.0 >= MANIS_DEFEAT_GOAL {
        return;
    }

    // ถ้าเคยเกิดครบตามเป้าไปแล้ว ไม่ต้อง spawn เพิ่ม
    if spawned_count.0 >= MANIS_DEFEAT_GOAL {
        return;
    }

    let alive_count = manis_query.iter().count();
    let remaining_to_spawn = MANIS_DEFEAT_GOAL.saturating_sub(spawned_count.0) as usize;
    let max_alive = MANIS_MAX_ALIVE.min(remaining_to_spawn);

    // ถ้าตัวที่ยังมีชีวิตอยู่เต็มจำนวนแล้ว ยังไม่ต้อง spawn
    if alive_count >= max_alive {
        return;
    }

    let manis_scene = asset_server.load(
        GltfAssetLabel::Scene(0)
            .from_asset("enemy/Vn_Manis.glb"),
    );

    let random_angle = rand::random::<f32>() * std::f32::consts::TAU;
    let initial_dir = Vec3::new(random_angle.cos(), 0.0, random_angle.sin()).normalize();

    const MANIS_BODY_Y: f32 = 1.0;

    let base_stats = BaseStats::MANIS;

    let enemy_manis = commands
        .spawn((
            Name::new("Enemy Manis"),
            Enemy,
            EnemyManis,
            EnemyState::Patrol,
            Health {
                current: base_stats.max_hp as i32,
                max: base_stats.max_hp as i32,
            },
            base_stats,
            CombatStats::from(base_stats),
            AtkAndDefElement(Element::Fire),
            ElementExpReward::MANIS,
            RigidBody::Dynamic,
            Collider::capsule(0.45, 1.0),
            LockedAxes::ROTATION_LOCKED,
            LinearVelocity::ZERO,
            Transform::from_translation(MANIS_SPAWN_POSITION + Vec3::Y * MANIS_BODY_Y),
            DespawnOnExit(GameScene::Volcano),
        ))
        .insert(ManisPatrol {
            direction: initial_dir,
            timer: Timer::from_seconds(3.0, TimerMode::Repeating),
            center: MANIS_SPAWN_POSITION,
            radius: MANIS_PATROL_RADIUS,
        })
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(manis_scene),
                Transform::from_xyz(0.0, -MANIS_BODY_Y, 0.0),
                ApplyToonMaterial,
            ));
        })
        .id();

    commands.entity(enemy_manis).insert((
        CombatTarget,
        ManisAttackTimer(Timer::from_seconds(
            0.3,
            TimerMode::Repeating,
        )),
    ));

    spawn_enemy_health_bar(
        &mut commands,
        enemy_manis,
    );

    spawned_count.0 += 1;
}

fn setup_manis_animation_graph(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut graph = AnimationGraph::new();

    let idle = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(3)
                .from_asset("enemy/Vn_Manis.glb"),
        ),
        1.0,
        graph.root,
    );

    let chase = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(4)
                .from_asset("enemy/Vn_Manis.glb"),
        ),
        1.0,
        graph.root,
    );

    let attack = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(0)
                .from_asset("enemy/Vn_Manis.glb"),
        ),
        1.0,
        graph.root,
    );

    let hurt = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(2)
                .from_asset("enemy/Vn_Manis.glb"),
        ),
        1.0,
        graph.root,
    );

    let dead = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(1)
                .from_asset("enemy/Vn_Manis.glb"),
        ),
        1.0,
        graph.root,
    );

    commands.insert_resource(EnemyManisAnimationGraph {
        graph: graphs.add(graph),
        idle,
        chase,
        attack,
        hurt,
        dead,
    });
}

fn setup_manis_animation_player(
    mut commands: Commands,
    animation_graph: Res<EnemyManisAnimationGraph>,
    mut animation_players: Query<
        (Entity, &mut AnimationPlayer),
        Added<AnimationPlayer>,
    >,
    child_of_query: Query<&ChildOf>,
    manis_query: Query<(), With<EnemyManis>>,
) {
    for (animation_entity, mut player) in &mut animation_players {
        let Some(manis_root) = find_enemy_manis_root(
            animation_entity,
            &child_of_query,
            &manis_query,
        ) else {
            continue;
        };

        commands.entity(animation_entity).insert((
            AnimationGraphHandle(animation_graph.graph.clone()),
            EnemyManisAnimationTarget {
                root: manis_root,
            },
            EnemyManisAnimState::Idle,
        ));

        player.stop_all();
        player.play(animation_graph.idle).repeat();
    }
}

fn find_enemy_manis_root(
    entity: Entity,
    child_of_query: &Query<&ChildOf>,
    manis_query: &Query<(), With<EnemyManis>>,
) -> Option<Entity> {
    let mut current = entity;
    loop {
        if manis_query.get(current).is_ok() {
            return Some(current);
        }

        let Ok(child_of) = child_of_query.get(current) else {
            return None;
        };

        current = child_of.parent();
    }
}

fn enemy_manis_chase_player(
    time: Res<Time>,
    player_query: Query<
        &Transform,
        (
            With<Player>,
            Without<EnemyManis>,
        ),
    >,
    mut manis_query: Query<
        (
            &mut Transform,
            &mut LinearVelocity,
            &mut EnemyState,
            Option<&mut ManisPatrol>,
            Option<&CriticalKnockback>, // ← เพิ่ม
        ),
        (
            With<EnemyManis>,
            Without<Player>,
        ),
    >,
    mut aggro: ResMut<ManisGroupAggro>,
) {
    // อัปเดตเวลา aggro ของกลุ่ม
    aggro.tick(time.delta());

    let Ok(player_transform) = player_query.single() else {
        return;
    };

    for (
        mut manis_transform,
        mut velocity,
        mut enemy_state,
        patrol_data,
        critical_knockback, // ← เพิ่ม
    ) in &mut manis_query
    {
        // ถ้าเจ็บหรือตายอยู่ ยังไม่ให้เคลื่อนที่ (ยกเว้นกำลังถูกกระเด็นจากคริติคอล)
        if matches!(*enemy_state, EnemyState::Hurt | EnemyState::Dead) {
            if critical_knockback.is_none() { // ← เพิ่มเงื่อนไข
                velocity.x = 0.0;
                velocity.z = 0.0;
            }
            continue;
        }

        let to_player = player_transform.translation - manis_transform.translation;
        let flat_direction = Vec3::new(to_player.x, 0.0, to_player.z);
        let distance = flat_direction.length();

        // ==========================================================
        // ถ้า Aggro Active -> ไล่ล่าผู้เล่น
        // ==========================================================
        if aggro.active {
            // ถ้าถึงระยะโจมตี -> หยุดและโจมตี
            if distance <= MANIS_STOP_DISTANCE {
                velocity.x = 0.0;
                velocity.z = 0.0;

                if flat_direction.length_squared() > 0.0001 {
                    let direction = flat_direction.normalize();
                    manis_transform.rotation =
                        Quat::from_rotation_y(direction.x.atan2(direction.z));
                }

                *enemy_state = EnemyState::Attack;
                continue;
            }

            // ถ้ายังไม่ถึงตัวผู้เล่น -> เดินไล่ตาม
            let direction = if flat_direction.length_squared() > 0.0001 {
                flat_direction.normalize()
            } else {
                Vec3::new(0.0, 0.0, 1.0)
            };

            velocity.x = direction.x * MANIS_MOVE_SPEED;
            velocity.z = direction.z * MANIS_MOVE_SPEED;
            manis_transform.rotation =
                Quat::from_rotation_y(direction.x.atan2(direction.z));

            *enemy_state = EnemyState::Chase;
            continue;
        }

        // ==========================================================
        // ถ้าไม่ Aggro -> Passive เดินลาดตระเวนเท่านั้น
        // ==========================================================
        if let Some(mut patrol) = patrol_data {
            patrol.timer.tick(time.delta());

            let current_pos = Vec3::new(
                manis_transform.translation.x,
                0.0,
                manis_transform.translation.z,
            );

            let patrol_center = Vec3::new(
                patrol.center.x,
                0.0,
                patrol.center.z,
            );

            let from_center = current_pos - patrol_center;
            let distance_from_center = from_center.length();

            // ถ้าออกนอกพื้นที่ลาดตระเวน -> บังคับให้หันกลับเข้ากลาง
            if distance_from_center > patrol.radius {
                let inward_direction = if from_center.length_squared() > 0.0001 {
                    (-from_center).normalize()
                } else {
                    Vec3::new(0.0, 0.0, 1.0)
                };

                patrol.direction = inward_direction;
                patrol.timer.reset();
            }
            // ถ้าครบเวลา -> สุ่มทิศใหม่
            else if patrol.timer.just_finished() {
                let random_angle = rand::random::<f32>() * std::f32::consts::TAU;
                let mut new_direction = Vec3::new(
                    random_angle.cos(),
                    0.0,
                    random_angle.sin(),
                )
                .normalize();

                // ถ้าอยู่ใกล้ขอบพื้นที่แล้ว อย่าให้สุ่มทิศที่หันออกนอกเขต
                if patrol.radius > 0.0 && distance_from_center > patrol.radius * 0.75 {
                    let outward_direction = from_center.normalize();
                    if new_direction.dot(outward_direction) > 0.0 {
                        new_direction = -outward_direction;
                    }
                }

                patrol.direction = new_direction;
            }

            let direction = if patrol.direction.length_squared() > 0.0001 {
                patrol.direction.normalize()
            } else {
                Vec3::new(0.0, 0.0, 1.0)
            };

            velocity.x = direction.x * MANIS_MOVE_SPEED;
            velocity.z = direction.z * MANIS_MOVE_SPEED;

            if direction.length_squared() > 0.0001 {
                manis_transform.rotation =
                    Quat::from_rotation_y(direction.x.atan2(direction.z));
            }

            *enemy_state = EnemyState::Patrol;
        } else {
            velocity.x = 0.0;
            velocity.z = 0.0;
            *enemy_state = EnemyState::Idle;
        }
    }
}

fn update_manis_animation(
    animation_graph: Res<EnemyManisAnimationGraph>,
    manis_query: Query<&EnemyState, With<EnemyManis>>,
    mut animation_query: Query<
        (
            &EnemyManisAnimationTarget,
            &mut AnimationPlayer,
            &mut EnemyManisAnimState,
        ),
    >,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    for (
        animation_target,
        mut animation_player,
        mut current_animation,
    ) in &mut animation_query
    {
        let Ok(enemy_state) = manis_query.get(animation_target.root) else {
            continue;
        };

        let wanted_animation = match enemy_state {
            EnemyState::Hurt => EnemyManisAnimState::Hurt,
            EnemyState::Dead => EnemyManisAnimState::Dead,
            EnemyState::Chase | EnemyState::Patrol => EnemyManisAnimState::Chase,
            EnemyState::Attack => EnemyManisAnimState::Attack,
            _ => EnemyManisAnimState::Idle,
        };

        // Animation เดิมกำลังเล่นอยู่ ไม่ต้องเริ่มใหม่ทุก Frame
        if *current_animation == wanted_animation {
            continue;
        }

        animation_player.stop_all();

        match wanted_animation {
            EnemyManisAnimState::Idle => {
                animation_player
                    .play(animation_graph.idle)
                    .repeat();
            }
            EnemyManisAnimState::Chase => {
                animation_player
                    .play(animation_graph.chase)
                    .repeat();
            }
            EnemyManisAnimState::Attack => {
                animation_player
                    .play(animation_graph.attack)
                    .repeat();
            }
            EnemyManisAnimState::Hurt => {
                animation_player.play(animation_graph.hurt);
                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/enemy/vn/manis_hurt.ogg")),
                    PlaybackSettings::DESPAWN,
                ));
            }
            EnemyManisAnimState::Dead => {
                animation_player.play(animation_graph.dead);
                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/enemy/vn/manis_dead.ogg")),
                    PlaybackSettings::DESPAWN,
                ));
            }
        }

        *current_animation = wanted_animation;
    }
}

fn spawn_manis_punch_hitbox(
    mut commands: Commands,
    time: Res<Time>,
    mut manis_query: Query<
        (
            Entity,
            &EnemyState,
            &mut ManisAttackTimer,
        ),
        With<EnemyManis>,
    >,
) {
    for (
        manis_entity,
        enemy_state,
        mut attack_timer,
    ) in &mut manis_query
    {
        if !matches!(
            *enemy_state,
            EnemyState::Attack
        ) {
            attack_timer.0.reset();
            continue;
        }

        attack_timer.0.tick(time.delta());

        if !attack_timer.0.just_finished() {
            continue;
        }

        commands
            .entity(manis_entity)
            .with_children(|parent| {
                parent.spawn((
                    ManisPunchHitbox {
                        owner: manis_entity,
                        has_hit: false,
                        lifetime: Timer::from_seconds(
                            0.20,
                            TimerMode::Once,
                        ),
                    },
                    Collider::sphere(0.35),
                    Sensor,
                    CollisionEventsEnabled,
                    Transform::from_xyz(
                        0.0,
                        0.0,
                        0.85,
                    ),
                ));
            });
    }
}

fn manis_punch_hit_player(
    mut commands: Commands,
    mut collision_reader: MessageReader<CollisionStart>,
    mut hitbox_query: Query<&mut ManisPunchHitbox>,
    manis_query: Query<
        (&CombatStats, &AtkAndDefElement),
        (With<EnemyManis>, Without<Player>),
    >,
    mut player_query: Query<
        (
            Entity,
            &mut Health,
            &CombatStats,
            &AtkAndDefElement,
            &GlobalTransform,
        ),
        (
            With<Player>,
            Without<EnemyManis>,
        ),
    >,
    anim_graph: Res<PlayerAnimationGraph>,
    mut anim_query: Query<
        (&mut AnimationPlayer, &mut PlayerAnimState),
        With<PlayerAnimationTarget>,
    >,
    asset_server: Res<AssetServer>,
    camera_query: Query<Entity, With<MainCamera>>,
) {
    let mut rng = rand::rng();

    for event in collision_reader.read() {
        let (
            hitbox_entity,
            other_body,
        ) = if hitbox_query.contains(
            event.collider1,
        ) {
            (
                event.collider1,
                event.body2
                    .unwrap_or(event.collider2),
            )
        } else if hitbox_query.contains(
            event.collider2,
        ) {
            (
                event.collider2,
                event.body1
                    .unwrap_or(event.collider1),
            )
        } else {
            continue;
        };

        let Ok(mut hitbox) = hitbox_query.get_mut(hitbox_entity) else {
            continue;
        };

        if hitbox.has_hit {
            continue;
        }

        let Ok((
            player_entity,
            mut player_health,
            player_stats,
            player_element,
            player_global_transform,
        )) = player_query.get_mut(other_body)
        else {
            continue;
        };

        let Ok((
            manis_stats,
            manis_element,
        )) = manis_query.get(hitbox.owner)
        else {
            continue;
        };

        let (
            base_damage,
            is_critical,
        ) = calculate_combat_damage(
            manis_stats,
            player_stats,
            &mut rng,
        );

        let element_multiplier = elemental_multiplier(
            manis_element.0,
            player_element.0,
        );

        let damage = (
            base_damage as f32
                * element_multiplier
        )
            .round()
            .max(1.0) as i32;

        player_health.current -= damage;
        player_health.current = player_health.current.clamp(0, player_health.max);

        if player_health.current > 0 {
            play_player_hurt_animation(
                &mut commands,
                player_entity,
                &anim_graph,
                &mut anim_query,
                &camera_query,
                &asset_server,
            );
        }

        spawn_floating_damage_text(
            &mut commands,
            damage,
            player_global_transform.translation()
                + Vec3::new(0.0, 2.0, 0.0),
            FloatingDamageKind::PlayerHit,
        );

        hitbox.has_hit = true;

        commands.spawn((
            AudioPlayer::new(asset_server.load("sounds/enemy/vn/manis_atk.ogg")),
            PlaybackSettings::DESPAWN,
        ));

        info!(
            "Manis hit Player: damage={}, critical={}, HP={}/{}",
            damage,
            is_critical,
            player_health.current,
            player_health.max,
        );
    }
}

fn despawn_manis_punch_hitbox(
    mut commands: Commands,
    time: Res<Time>,
    mut hitbox_query: Query<
        (
            Entity,
            &mut ManisPunchHitbox,
        ),
    >,
) {
    for (
        entity,
        mut hitbox,
    ) in &mut hitbox_query
    {
        hitbox.lifetime.tick(time.delta());

        if hitbox.lifetime.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn update_manis_hurt_and_dead(
    mut commands: Commands,
    time: Res<Time>,
    mut manis_query: Query<
        (
            Entity,
            &mut EnemyState,
            Option<&mut EnemyStateTimer>,   // ← เปลี่ยนเป็น Option
            &mut LinearVelocity,
            Option<&mut CriticalKnockback>, // ← เพิ่ม
        ),
        With<EnemyManis>,
    >,
    mut defeated_count: ResMut<ManisDefeatedCount>,
) {
    for (
        manis_entity,
        mut enemy_state,
        state_timer,
        mut velocity,
        critical_knockback,
    ) in &mut manis_query
    {
        // ถ้ากำลัง Hurt/Dead แต่ไม่มี timer ให้สร้าง timer ใหม่
        let Some(mut state_timer) = state_timer else {
            if matches!(*enemy_state, EnemyState::Hurt | EnemyState::Dead) {
                let duration = if matches!(*enemy_state, EnemyState::Dead) {
                    1.0
                } else {
                    0.25
                };

                commands.entity(manis_entity).insert(
                    EnemyStateTimer(Timer::from_seconds(duration, TimerMode::Once)),
                );
            }
            continue;
        };

        state_timer.0.tick(time.delta());

        let mut allow_knockback = false;
        if let Some(mut knockback) = critical_knockback {
            knockback.timer.tick(time.delta());
            if knockback.timer.just_finished() {
                commands
                    .entity(manis_entity)
                    .remove::<CriticalKnockback>();
            } else {
                allow_knockback = true;
            }
        }

        match *enemy_state {
            EnemyState::Hurt => {
                if !allow_knockback {
                    velocity.x = 0.0;
                    velocity.z = 0.0;
                }
            }
            EnemyState::Dead => {
                if state_timer.0.elapsed_secs() >= 0.25 && !allow_knockback {
                    velocity.x = 0.0;
                    velocity.z = 0.0;
                }
            }
            _ => {}
        }

        if !state_timer.0.is_finished() {
            continue;
        }

        match *enemy_state {
            EnemyState::Hurt => {
                *enemy_state = EnemyState::Idle;
                commands
                    .entity(manis_entity)
                    .remove::<EnemyStateTimer>();
            }
            EnemyState::Dead => {
                // นับว่า Manis ถูก defeat 1 ตัว
                defeated_count.0 += 1;
                info!(
                    "Manis defeated: {}/{}",
                    defeated_count.0,
                    MANIS_DEFEAT_GOAL
                );
                commands
                    .entity(manis_entity)
                    .despawn();
            }
            _ => {
                commands
                    .entity(manis_entity)
                    .remove::<EnemyStateTimer>();
            }
        }
    }
}

fn reset_enemy_manis_wave(
    mut spawned_count: ResMut<ManisSpawnedCount>,
    mut respawn_timer: ResMut<ManisRespawnTimer>,
    mut defeated_count: ResMut<ManisDefeatedCount>,
    mut aggro: ResMut<ManisGroupAggro>,
) {
    spawned_count.0 = 0;
    respawn_timer.0.reset();
    defeated_count.0 = 0;
    *aggro = ManisGroupAggro::default();
}

fn alert_manis_group_when_attacked(
    mut commands: Commands,
    mut aggro: ResMut<ManisGroupAggro>,
    manis_query: Query<&EnemyState, With<EnemyManis>>,
    investigate_query: Query<
        Entity,
        (
            With<EnemyManis>,
            With<EnemyInvestigateDirection>,
        ),
    >,
) {
    let mut provoked = false;

    // กรณีระบบต่อสู้ของคุณอาจใส่ EnemyInvestigateDirection มาตอนโดนโจมตี
    for entity in &investigate_query {
        provoked = true;
        commands
            .entity(entity)
            .remove::<EnemyInvestigateDirection>();
    }

    // กรณี Manis กำลังเจ็บหรือตาย แปลว่าถูกโจมตี
    for state in &manis_query {
        if matches!(state, EnemyState::Hurt | EnemyState::Dead) {
            provoked = true;
            break;
        }
    }

    if provoked {
        aggro.trigger(MANIS_AGGRO_DURATION);
    }
}