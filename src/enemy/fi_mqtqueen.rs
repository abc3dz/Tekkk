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

const MQTQUEEN_SPAWN_POSITION: Vec3 = Vec3::new(41.35, 35.23, -23.41);
const MQTQUEEN_CHASE_RANGE: f32 = 10.0;
const MQTQUEEN_STOP_DISTANCE: f32 = 1.0;
const MQTQUEEN_RETURN_STOP_DISTANCE: f32 = 0.25;
const MQTQUEEN_MOVE_SPEED: f32 = 3.0;
//const MQTQUEEN_WARP_POSITION: Vec3 = Vec3::new(17.5, 1.0, -48.0);
const MQTQUEEN_CRITICAL_KNOCKBACK_UP: f32 = 4.5;

pub struct FiMqtQueenPlugin;

impl Plugin for FiMqtQueenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MqtQueenHasSpawned>()
            .add_systems(OnEnter(GameScene::FloatingIsland),(setup_enemy_mqtqueen_animation_graph, reset_mqtqueen_spawn_once,))
            .add_systems(
                Update,
                (
                    spawn_enemy_mqtqueen,
                    setup_enemy_mqtqueen_animation_player,
                    enemy_mqtqueen_chase_player,
                    update_enemy_mqtqueen_animation,
                    debug_enemy_mqtqueen_spawn,
                    update_mqtqueen_hurt_and_dead,
                    spawn_mqtqueen_punch_hitbox,
                    mqtqueen_punch_hit_player,
                    despawn_mqtqueen_punch_hitbox,
                    despawn_mqtqueen_temporary,
                    despawn_cage_on_mqtqueen_defeated,
                    update_cage_dissolve,
                )
                    .chain()
                    .run_if(in_state(GameScene::FloatingIsland).and(in_state(GameMode::Playing))),
            );
    }
}

fn spawn_enemy_mqtqueen(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mqtqueen_query: Query<(), With<EnemyMqtQueen>>,
    mut has_spawned: ResMut<MqtQueenHasSpawned>,
) {
    if has_spawned.0 {
        return;
    }

    // ถ้ามี MqtQueen อยู่ในฉากอยู่แล้ว ไม่ต้องสร้างเพิ่ม
    if !mqtqueen_query.is_empty() {
        has_spawned.0 = true;
        return;
    }

    let mqtqueen_scene = asset_server.load(
        GltfAssetLabel::Scene(0)
            .from_asset("enemy/Fi_MqtQueen.glb"),
    );

    let spawn_position = MQTQUEEN_SPAWN_POSITION;

    const MQTQUEEN_BODY_Y: f32 = 1.0;

    let base_stats = BaseStats::MQTQUEEN;

    let enemy_mqtqueen = commands
        .spawn((
            Name::new("Enemy MqtQueen"),
            Enemy,
            EnemyMqtQueen,
            EnemyState::Idle,
            Health {
                current: base_stats.max_hp as i32,
                max: base_stats.max_hp as i32,
            },
            base_stats,
            CombatStats::from(base_stats),
            AtkAndDefElement(Element::Earth),
            ElementExpReward::MQTQUEEN,
            RigidBody::Dynamic,
            Collider::capsule(0.45, 1.0),
            LockedAxes::ROTATION_LOCKED,
            LinearVelocity::ZERO,
            Transform::from_translation(spawn_position + Vec3::Y * MQTQUEEN_BODY_Y,),
            DespawnOnExit(GameScene::FloatingIsland),
        ))
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(mqtqueen_scene),
                Transform::from_xyz(0.0,-MQTQUEEN_BODY_Y,0.0,),
                ApplyToonMaterial
            ));
        })
        .id();

    commands.entity(enemy_mqtqueen).insert((
        CombatTarget,
        MqtQueenAttackTimer(Timer::from_seconds(0.3,TimerMode::Repeating,),),
    ));

    spawn_enemy_health_bar(
        &mut commands,
        enemy_mqtqueen,
    );

    has_spawned.0 = true;
}

fn reset_mqtqueen_spawn_once(mut has_spawned: ResMut<MqtQueenHasSpawned>) {
    has_spawned.0 = false;
}

fn debug_enemy_mqtqueen_spawn(
    query: Query<
        (
            &Health,
            &CombatStats,
            &AtkAndDefElement,
            &ElementExpReward,
            &EnemyState,
        ),
        Added<EnemyMqtQueen>,
    >,
) {
    for (health, stats, element, reward, state) in &query {
        info!(
            "MqtQueen spawned:
            HP = {}/{},
            Element = {:?},
            ATK = {},
            DEF = {},
            Reward = Water {}-{}, Fire {}-{}, Wind {}-{}, Earth {}-{}, Inw {}-{},
            State = {:?}",
            health.current,
            health.max,
            element.0,
            stats.attack,
            stats.defense,
            reward.water.min,
            reward.water.max,
            reward.fire.min,
            reward.fire.max,
            reward.wind.min,
            reward.wind.max,
            reward.earth.min,
            reward.earth.max,
            reward.inw.min,
            reward.inw.max,
            state,
        );
    }
}

fn setup_enemy_mqtqueen_animation_graph(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut graph = AnimationGraph::new();

    let idle = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(3)
                .from_asset("enemy/Fi_MqtQueen.glb"),
        ),
        1.0,
        graph.root,
    );
    let chase = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(4)
                .from_asset("enemy/Fi_MqtQueen.glb"),
        ),
        1.0,
        graph.root,
    );
    let attack = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(0)
                .from_asset("enemy/Fi_MqtQueen.glb"),
        ),
        1.0,
        graph.root,
    );
    let hurt = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(2)
                .from_asset("enemy/Fi_MqtQueen.glb"),
        ),
        1.0,
        graph.root,
    );
    let dead = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(1)
                .from_asset("enemy/Fi_MqtQueen.glb"),
        ),
        1.0,
        graph.root,
    );

    commands.insert_resource(EnemyMqtQueenAnimationGraph {
        graph: graphs.add(graph),
        idle,
        chase,
        attack,
        hurt,
        dead
    });
}

fn setup_enemy_mqtqueen_animation_player(
    mut commands: Commands,
    animation_graph: Res<EnemyMqtQueenAnimationGraph>,

    mut animation_players: Query<
        (Entity, &mut AnimationPlayer),
        Added<AnimationPlayer>,
    >,

    child_of_query: Query<&ChildOf>,
    mqtqueen_query: Query<(), With<EnemyMqtQueen>>,
) {
    for (animation_entity, mut player) in &mut animation_players {
        let Some(mqtqueen_root) = find_enemy_mqtqueen_root(
            animation_entity,
            &child_of_query,
            &mqtqueen_query,
        ) else {
            continue;
        };

        commands.entity(animation_entity).insert((
            AnimationGraphHandle(animation_graph.graph.clone()),

            EnemyMqtQueenAnimationTarget {
                root: mqtqueen_root,
            },

            EnemyMqtQueenAnimState::Idle,
        ));

        player.stop_all();
        player.play(animation_graph.idle).repeat();
    }
}

fn find_enemy_mqtqueen_root(
    entity: Entity,
    child_of_query: &Query<&ChildOf>,
    mqtqueen_query: &Query<(), With<EnemyMqtQueen>>,
) -> Option<Entity> {
    let mut current = entity;

    loop {
        if mqtqueen_query.get(current).is_ok() {
            return Some(current);
        }

        let Ok(child_of) = child_of_query.get(current) else {
            return None;
        };

        current = child_of.parent();
    }
}

fn enemy_mqtqueen_chase_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    player_query: Query<
        &Transform,
        (With<Player>, Without<EnemyMqtQueen>),
    >,
    mut mqtqueen_query: Query<
        (
            Entity,
            &mut Transform,
            &mut LinearVelocity,
            &mut EnemyState,
            Option<&EnemyInvestigateDirection>,
            Option<&MqtQueenHuntSoundPlayed>,
            Option<&CriticalKnockback>,
        ),
        (With<EnemyMqtQueen>, Without<Player>),
    >,
    muamua_defeated: Res<MuamuaDefeatedCount>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let muamua_completed =
        muamua_defeated.0 >= MUAMUA_DEFEAT_GOAL;

    for (
        mqtqueen_entity,
        mut mqtqueen_transform,
        mut velocity,
        mut enemy_state,
        investigate,
        hunt_sound_played,
        critical_knockback,
    ) in &mut mqtqueen_query
    {
        if investigate.is_some() {
            commands
                .entity(mqtqueen_entity)
                .remove::<EnemyInvestigateDirection>();
        }

        // ถ้าเจ็บหรือตายอยู่ ยังไม่ให้ไล่หรือเดินกลับ
        // แต่ถ้ามี CriticalKnockback อยู่ ให้ปล่อยกระเด็นก่อน
        if matches!(
            *enemy_state,
            EnemyState::Hurt | EnemyState::Dead
        ) {
            if critical_knockback.is_none() {
                velocity.x = 0.0;
                velocity.z = 0.0;
                velocity.y = 0.0;
            }

            continue;
        }

        // ระยะจาก MqtQueen ไป Player
        let to_player =
            player_transform.translation - mqtqueen_transform.translation;

        let flat_to_player = Vec3::new(
            to_player.x,
            0.0,
            to_player.z,
        );

        let player_distance = flat_to_player.length();

        // ระยะจาก MqtQueen ไปจุดเกิด
        let to_spawn =
            MQTQUEEN_SPAWN_POSITION - mqtqueen_transform.translation;

        let flat_to_spawn = Vec3::new(
            to_spawn.x,
            0.0,
            to_spawn.z,
        );

        let spawn_distance = flat_to_spawn.length();

        let player_in_chase_radius =
            player_distance <= MQTQUEEN_CHASE_RANGE;

        // ถ้า Muamua ถูกกำจัดครบแล้ว ให้ไล่ทันทีไม่จำกัดรัศมี
        // ถ้ายังไม่ครบ จะไล่เฉพาะเมื่อผู้เล่นอยู่ในระยะ 10 เมตร
        let should_chase_player =
            muamua_completed || player_in_chase_radius;

        if should_chase_player {
            // เล่นเสียงครั้งเดียวตอนเริ่มล่า
            // if hunt_sound_played.is_none() {
            //     commands.spawn((
            //         AudioPlayer::new(
            //             asset_server
            //                 .load("sounds/enemy/mqtqueen_start.ogg"),
            //         ),
            //         PlaybackSettings::DESPAWN,
            //     ));

            //     commands
            //         .entity(mqtqueen_entity)
            //         .insert(MqtQueenHuntSoundPlayed);
            // }

            // ถ้าใกล้พอในระยะโจมตี ให้หยุดแล้ว Attack
            if player_distance <= MQTQUEEN_STOP_DISTANCE {
                velocity.x = 0.0;
                velocity.z = 0.0;

                if flat_to_player.length_squared() > 0.0001 {
                    let direction = flat_to_player.normalize();

                    mqtqueen_transform.rotation =
                        Quat::from_rotation_y(
                            direction.x.atan2(direction.z),
                        );
                }

                *enemy_state = EnemyState::Attack;
                continue;
            }

            // ไล่ตามผู้เล่น
            let direction = flat_to_player.normalize();

            velocity.x = direction.x * MQTQUEEN_MOVE_SPEED;
            velocity.z = direction.z * MQTQUEEN_MOVE_SPEED;

            mqtqueen_transform.rotation =
                Quat::from_rotation_y(
                    direction.x.atan2(direction.z),
                );

            *enemy_state = EnemyState::Chase;
        } else {
            // ผู้เล่นอยู่นอกระยะไล่ล่า และ Muamua ยังไม่ครบ
            // ให้เดินกลับจุดเกิด

            // ถ้าต้องการให้เสียงเริ่มล่าเล่นใหม่ทุกครั้งที่ผู้เล่นเข้าระยะอีกครั้ง
            // ให้ลบ MqtQueenHuntSoundPlayed ตอนกลับจุดเกิด
            if hunt_sound_played.is_some() {
                commands
                    .entity(mqtqueen_entity)
                    .remove::<MqtQueenHuntSoundPlayed>();
            }

            // ถ้าถึงจุดเกิดแล้ว ให้ยืนเฉย ๆ
            if spawn_distance <= MQTQUEEN_RETURN_STOP_DISTANCE {
                velocity.x = 0.0;
                velocity.z = 0.0;

                *enemy_state = EnemyState::Idle;
                continue;
            }

            // เดินกลับจุดเกิด
            let direction = flat_to_spawn.normalize();

            velocity.x = direction.x * MQTQUEEN_MOVE_SPEED;
            velocity.z = direction.z * MQTQUEEN_MOVE_SPEED;

            mqtqueen_transform.rotation =
                Quat::from_rotation_y(
                    direction.x.atan2(direction.z),
                );

            // ใช้ Chase เพื่อให้เล่นอนิเมชันขณะเดินกลับ
            *enemy_state = EnemyState::Chase;
        }
    }
}

fn update_enemy_mqtqueen_animation(
    animation_graph: Res<EnemyMqtQueenAnimationGraph>,
    mqtqueen_query: Query<&EnemyState, With<EnemyMqtQueen>>,
    mut animation_query: Query<(&EnemyMqtQueenAnimationTarget,&mut AnimationPlayer,&mut EnemyMqtQueenAnimState)>,
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    for (
        animation_target,
        mut animation_player,
        mut current_animation,
    ) in &mut animation_query
    {
        let Ok(enemy_state) =
            mqtqueen_query.get(animation_target.root)
        else {
            continue;
        };

        let wanted_animation = match enemy_state {
            EnemyState::Hurt => EnemyMqtQueenAnimState::Hurt,
            EnemyState::Dead => EnemyMqtQueenAnimState::Dead,
            EnemyState::Chase => {
                EnemyMqtQueenAnimState::Chase
            }

            EnemyState::Attack => {
                EnemyMqtQueenAnimState::Attack
            }

            _ => EnemyMqtQueenAnimState::Idle,
        };

        // Animation เดิมกำลังเล่นอยู่ ไม่ต้องเริ่มใหม่ทุก Frame
        if *current_animation == wanted_animation {
            continue;
        }

        animation_player.stop_all();

        match wanted_animation {
            EnemyMqtQueenAnimState::Idle => {
                animation_player
                    .play(animation_graph.idle)
                    .repeat();
            }

            EnemyMqtQueenAnimState::Chase => {
                animation_player
                    .play(animation_graph.chase)
                    .repeat();
            }
            EnemyMqtQueenAnimState::Attack => {
                animation_player
                    .play(animation_graph.attack)
                    .repeat();
            }
            EnemyMqtQueenAnimState::Hurt => {
                animation_player.play(animation_graph.hurt);
                commands.spawn((AudioPlayer::new(asset_server.load("sounds/enemy/fi/mqtqueen_hurt.ogg")),PlaybackSettings::DESPAWN));
            }

            EnemyMqtQueenAnimState::Dead => {
                animation_player.play(animation_graph.dead);
                commands.spawn((AudioPlayer::new(asset_server.load("sounds/enemy/fi/mqtqueen_dead.ogg")),PlaybackSettings::DESPAWN));
            }
        }

        *current_animation = wanted_animation;
    }
}

#[allow(clippy::too_many_arguments)]
fn update_mqtqueen_hurt_and_dead(
    mut commands: Commands,
    time: Res<Time>,
    mut mqtqueen_query: Query<
        (
            Entity,
            &mut Transform,
            &mut EnemyState,
            &mut EnemyStateTimer,
            &mut LinearVelocity,
            Option<&MqtQueenDeathEffectSpawned>,
            Option<&mut CriticalKnockback>,
        ),
        With<EnemyMqtQueen>,
    >,
    warp_query: Query<(), With<WarpToFloatingIsland>>,
) {
    for (
        mqtqueen_entity,
        mut mqtqueen_transform,
        mut enemy_state,
        mut state_timer,
        mut velocity,
        death_effect_spawned,
        critical_knockback,
    ) in &mut mqtqueen_query
    {
         state_timer.0.tick(time.delta());

        let mut allow_knockback = false;
        let mut finished_ground_y: Option<f32> = None;

        if let Some(mut kb) = critical_knockback {
            kb.timer.tick(time.delta());

            if kb.timer.just_finished() {
                finished_ground_y = Some(kb.ground_y);

                commands
                    .entity(mqtqueen_entity)
                    .remove::<CriticalKnockback>();
            } else {
                allow_knockback = true;

                let elapsed = kb.timer.elapsed_secs();
                let duration = kb.timer.duration().as_secs_f32();
                let half_duration = duration * 0.5;

                // ครึ่งแรกให้ลอยขึ้น ครึ่งหลังให้ตกลง
                if elapsed < half_duration {
                    velocity.y = MQTQUEEN_CRITICAL_KNOCKBACK_UP;
                } else {
                    velocity.y = -MQTQUEEN_CRITICAL_KNOCKBACK_UP;
                }

                // ถ้าลงมาถึงพื้นเดิมแล้ว ให้หยุดที่พื้นเดิม
                if mqtqueen_transform.translation.y <= kb.ground_y {
                    mqtqueen_transform.translation.y = kb.ground_y;
                    velocity.y = 0.0;
                }
            }
        }

        // ถ้าไม่ได้กระเด็นคริติคอล ให้หยุดนิ่ง
        if !allow_knockback {
            velocity.x = 0.0;
            velocity.z = 0.0;
            velocity.y = 0.0;

            if let Some(ground_y) = finished_ground_y {
                mqtqueen_transform.translation.y = ground_y;
            }
        }


        // เมื่อ MqtQueen ตาย ให้สร้าง effect ก่อน แล้วค่อยสร้างวาร์ป
        if matches!(*enemy_state, EnemyState::Dead)
            && death_effect_spawned.is_none()
            && warp_query.is_empty()
        {
            // ป้องกันไม่ให้สร้างซ้ำ
            commands
                .entity(mqtqueen_entity)
                .insert(MqtQueenDeathEffectSpawned);
        }

        if !state_timer.0.is_finished() {
            continue;
        }

        match *enemy_state {
            EnemyState::Hurt => {
                *enemy_state = EnemyState::Idle;
                commands
                    .entity(mqtqueen_entity)
                    .remove::<EnemyStateTimer>();
            }
            EnemyState::Dead => {
                commands.entity(mqtqueen_entity).despawn();
            }
            _ => {
                commands
                    .entity(mqtqueen_entity)
                    .remove::<EnemyStateTimer>();
            }
        }
    }
}

fn despawn_mqtqueen_temporary(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut MqtQueenTemporaryLifetime)>,
) {
    for (entity, mut lifetime) in &mut query {
        lifetime.0.tick(time.delta());

        if lifetime.0.just_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn spawn_mqtqueen_punch_hitbox(
    mut commands: Commands,
    time: Res<Time>,

    mut mqtqueen_query: Query<
        (
            Entity,
            &EnemyState,
            &mut MqtQueenAttackTimer,
        ),
        With<EnemyMqtQueen>,
    >,
) {
    for (
        mqtqueen_entity,
        enemy_state,
        mut attack_timer,
    ) in &mut mqtqueen_query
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
            .entity(mqtqueen_entity)
            .with_children(|parent| {
                parent.spawn((
                    MqtQueenPunchHitbox {
                        owner: mqtqueen_entity,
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

fn mqtqueen_punch_hit_player(
    mut commands: Commands,
    mut collision_reader: MessageReader<CollisionStart>,
    mut hitbox_query: Query<&mut MqtQueenPunchHitbox>,
    mqtqueen_query: Query<(&CombatStats,&AtkAndDefElement),(With<EnemyMqtQueen>,Without<Player>)>,
    mut player_query: Query<(Entity,&mut Health,&CombatStats,&AtkAndDefElement,&GlobalTransform),
        (
            With<Player>,
            Without<EnemyMqtQueen>,
        ),
    >,
    anim_graph: Res<PlayerAnimationGraph>,
    mut anim_query: Query<(&mut AnimationPlayer,&mut PlayerAnimState),With<PlayerAnimationTarget>>,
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

        let Ok(mut hitbox) =
            hitbox_query.get_mut(hitbox_entity)
        else {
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
            mqtqueen_stats,
            mqtqueen_element,
        )) = mqtqueen_query.get(hitbox.owner)
        else {
            continue;
        };

        let (
            base_damage,
            is_critical,
        ) = calculate_combat_damage(
            mqtqueen_stats,
            player_stats,
            &mut rng,
        );

        let element_multiplier =
            elemental_multiplier(
                mqtqueen_element.0,
                player_element.0,
            );

        let damage = (
            base_damage as f32
                * element_multiplier
        )
            .round()
            .max(1.0) as i32;

        player_health.current -= damage;

        player_health.current =
            player_health.current.clamp(
                0,
                player_health.max,
            );
        if player_health.current > 0 {
            play_player_hurt_animation(
                &mut commands,
                player_entity,
                &anim_graph,
                &mut anim_query,
                &camera_query,
                &asset_server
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
        commands.spawn((AudioPlayer::new(asset_server.load("sounds/enemy/fi/mqtqueen_atk.ogg")),PlaybackSettings::DESPAWN));
        info!(
            "mqtqueen hit Player: damage={}, critical={}, HP={}/{}",
            damage,
            is_critical,
            player_health.current,
            player_health.max,
        );
    }
}

fn despawn_mqtqueen_punch_hitbox(
    mut commands: Commands,
    time: Res<Time>,

    mut hitbox_query: Query<
        (
            Entity,
            &mut MqtQueenPunchHitbox,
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
fn despawn_cage_on_mqtqueen_defeated(
    mut commands: Commands,
    mqtqueen_query: Query<&EnemyState, With<EnemyMqtQueen>>,
    cage_query: Query<(Entity, &Children), With<Cage>>,
) {
    let mqtqueen_dead = mqtqueen_query
        .iter()
        .any(|state| matches!(*state, EnemyState::Dead));
    if !mqtqueen_dead {
        return;
    }

    for (cage_root, children) in &cage_query {
        for child in children {
            // เอา Collider ออกจากลูกทุกตัว (ตัวที่เป็นโมเดลไม่มี Collider = remove ไม่มีผล, ไม่พัง)
            commands.entity(*child).remove::<Collider>();
        }

        commands
            .entity(cage_root)
            .remove::<RigidBody>()
            .insert(CageDissolve(Timer::from_seconds(5.6, TimerMode::Once)));
    }
}

fn update_cage_dissolve(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut CageDissolve)>,
) {
    for (entity, mut transform, mut dissolve) in &mut query {
        dissolve.0.tick(time.delta());
        // ย่อสเกลลงเรื่อย ๆ จาก 1.0 -> 0.0
        transform.scale = Vec3::splat((1.0 - dissolve.0.fraction()).max(0.05));
        if dissolve.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}