use bevy::prelude::*;
use bevy::animation::graph::AnimationGraph;
use bevy::animation::AnimationPlayer;
use avian3d::prelude::*;

use crate::components::*;
use crate::camera::*;
use crate::element_drop::*;
use crate::cel_shader::*;
use crate::pause_menu::GameMode;
use crate::biomes::Quicksand;
use crate::exit_dialog::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<PlayerEnergyMaterial>::default())
        .add_systems(Startup,setup_player_energy_assets)
        .add_systems(Startup, (
            setup_player_animation_graph, 
            spawn_player,
            setup_player_status_ui
        ))
        .add_systems(Update,debug_print_player_position_on_f.run_if(in_state(GameMode::Playing)),)
    //     .add_systems(
    // Update,
    //         (
    //             drain_player_in_quicksand,
    //             update_quicksand_hurt_timer,
    //         )
    //             .chain()
    //             .run_if(in_state(GameMode::Playing)),
    //     )
        .add_systems(Update, (
            setup_player_animation_player,
            player_movement,
            player_jump_input,
            player_jump_update,
            player_combo_input,
            player_dash_input,
            player_dash_move,
            player_chase_enemy, 
            spawn_player_dash_trail_during_dash,
            player_combo_update,
            player_dash_update,
            update_player_dash_effect,
            update_player_animation,
            ).chain().run_if(in_state(GameMode::Playing)))
        .add_systems(Update, (
            player_footstep_from_animation_time,
            drain_player_in_quicksand,
            ).chain().run_if(in_state(GameMode::Playing)))
        .add_systems(Update, (
            update_quicksand_hurt_timer,
            update_player_status_ui,
            rebuild_player_combat_stats_from_exp,
            update_floating_damage_text,
            update_defeat_particles,
            update_critical_hit_particles,
            player_return_after_hurt,
            respawn_player_when_defeated,
            ).chain().run_if(in_state(GameMode::Playing)))
        .add_systems(Update,(
                tag_player_hand_bones,
                spawn_requested_player_punch_hitboxes,
                update_player_punch_hitbox_lifetime,
            ).chain())
        .add_systems(
            Update,(
                spawn_player_slap_hitbox,
                player_slap_hit_enemy,
                despawn_player_slap_hitbox,
            ).chain())
        .add_systems(
            Update,(
                player_energy_input,
                player_power_update,
                update_player_energy_ball,
                player_energy_hit_enemy
            ).chain(),
        );
    }
}

fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let base_stats = BaseStats::PLAYER;

    commands.spawn((
        Player,
        MoveSpeed(6.0),
        Health {current: base_stats.max_hp as i32, max: base_stats.max_hp as i32},
        Mana {current: base_stats.max_mp as i32, max: base_stats.max_mp as i32},
        base_stats,
        CombatStats::from(base_stats),
        AtkAndDefElement(Element::Inw),
        ElementMastery::default(),
        //ElementPointPool::default(), //test
        ElementPointPool { points:100 },
        PlayerCombo {
            current_index: None,
            queued_next: false,
            timer: Timer::from_seconds(0.0, TimerMode::Once),
        },
        Transform::from_xyz(0.0, 2.0, 0.0),
        RigidBody::Dynamic,
        Collider::capsule(0.28, 1.0),
        LockedAxes::ROTATION_LOCKED,
        LinearVelocity::ZERO,
    )).with_children(|parent| {
        parent.spawn((SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("player/PlayerMoya.glb"))),
            Transform::from_xyz(0.0, -0.83, 0.0),
            ApplyToonMaterial,
        ));
    });
}

const GAMEPAD_DEADZONE: f32 = 0.20;

fn apply_gamepad_deadzone(
    input: Vec2,
    deadzone: f32,
) -> Vec2 {
    let length = input.length();

    if length <= deadzone {
        return Vec2::ZERO;
    }

    let adjusted_length =((length - deadzone) / (1.0 - deadzone)).clamp(0.0, 1.0);

    input.normalize() * adjusted_length
}

fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut player_query: Query<(&Health,&MoveSpeed,&mut LinearVelocity,&mut Transform,),With<Player>,>,
    dialog_query: Query<(), Or<(With<GuardianDialogUI>, With<ExitDialogUI>)>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let Ok((health,speed, mut velocity, mut transform)) = player_query.single_mut()
    else { return };
    if health.current <= 0 {
        velocity.x = 0.0;
        velocity.z = 0.0;
        return;
    }
    if !dialog_query.is_empty() {
        velocity.x = 0.0;
        velocity.z = 0.0;
        return;
    }

    let mut movement_input = Vec2::ZERO;

    // Keyboard
    if keyboard.pressed(KeyCode::KeyW) {
        movement_input.y += 1.0;
    }

    if keyboard.pressed(KeyCode::KeyS) {
        movement_input.y -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyA) {
        movement_input.x -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyD) {
        movement_input.x += 1.0;
    }

    if let Some(gamepad) = gamepads.iter().next() {
        let left_stick = apply_gamepad_deadzone(gamepad.left_stick(), GAMEPAD_DEADZONE,);
        let dpad = gamepad.dpad();
        let gamepad_input =
            if left_stick.length_squared() > 0.0 {
                left_stick
            } else {
                dpad
            };

        movement_input += gamepad_input;
    }

    if movement_input.length_squared() > 1.0 {
        movement_input = movement_input.normalize();
    }

    let direction = Vec3::new(movement_input.x, 0.0, -movement_input.y);

    if direction.length_squared() > 0.0001 {
        velocity.x = direction.x * speed.0;
        velocity.z = direction.z * speed.0;
        transform.rotation = Quat::from_rotation_y(direction.x.atan2(direction.z));
    } else {
        velocity.x = 0.0;
        velocity.z = 0.0;
    }

    if transform.translation.y < -5.0 {
        transform.translation = Vec3::new(0.0, 2.0, 0.0);
        commands.spawn((AudioPlayer::new(asset_server.load("sounds/sfx_fall.ogg")), PlaybackSettings::DESPAWN));
        velocity.x = 0.0;
        velocity.y = 0.0;
        velocity.z = 0.0;
    }
}

fn setup_player_animation_graph(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut graph = AnimationGraph::new();

    let idle = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(1).from_asset("player/PlayerMoya.glb")),
        1.0,
        graph.root,
    );

    let walk = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(4).from_asset("player/PlayerMoya.glb")),
        1.0,
        graph.root,
    );
    let slap_r = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(3).from_asset("player/PlayerMoya.glb")),
        1.0,
        graph.root,
    );
    let slap_l = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(2).from_asset("player/PlayerMoya.glb")),
        1.0,
        graph.root,
    );
    let dash = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(0).from_asset("player/PlayerMoya.glb")),
        1.0,
        graph.root,
    );
    let jump = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(6).from_asset("player/PlayerMoya.glb")),
        1.0,
        graph.root,
    );
    let hurt = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(7).from_asset("player/PlayerMoya.glb")),
        1.0,
        graph.root,
    );
    let slap_lr = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(5).from_asset("player/PlayerMoya.glb")),
        1.0,
        graph.root,
    );
    let power = graph.add_clip(
    asset_server.load(
        GltfAssetLabel::Animation(8)
            .from_asset("player/PlayerMoya.glb"),
    ),
    1.0,
    graph.root,
    );
    let dead = graph.add_clip(
    asset_server.load(
        GltfAssetLabel::Animation(9)
            .from_asset("player/PlayerMoya.glb"),
    ),
    1.0,
    graph.root,
    );

    let graph_handle = graphs.add(graph);

    commands.insert_resource(PlayerAnimationGraph {
        graph: graph_handle,
        idle,
        walk,
        slap_r,
        slap_l,
        slap_lr,
        dash,
        jump,
        hurt,
        power,
        dead,
    });
}

fn setup_player_animation_player(
    mut commands: Commands,
    anim_graph: Res<PlayerAnimationGraph>,
    player_root_query: Query<&Children, With<Player>>,
    children_query: Query<&Children>,
    mut anim_query: Query<
        (Entity, &mut AnimationPlayer),
        Added<AnimationPlayer>,
    >,
) {
    let Ok(player_children) = player_root_query.single()
    else {
        return;
    };

    let mut player_anim_entity: Option<Entity> = None;

    for child in player_children.iter() {
        find_animation_player_recursive(
            child,
            &children_query,
            &anim_query,
            &mut player_anim_entity,
        );
    }

    let Some(target_entity) = player_anim_entity
    else {
        return;
    };

    if let Ok((entity, mut player)) =
        anim_query.get_mut(target_entity)
    {
        commands.entity(entity).insert((
            AnimationGraphHandle(anim_graph.graph.clone()),
            PlayerAnimState::Idle,
            PlayerAnimationTarget,
            PlayerFootstepTracker::default(),
        ));

        player.play(anim_graph.idle).repeat();
    }
}

fn player_footstep_from_animation_time(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    anim_graph: Res<PlayerAnimationGraph>,
    mut query: Query<(&AnimationPlayer,&PlayerAnimState,&mut PlayerFootstepTracker),With<PlayerAnimationTarget>>,
) {
    const LEFT_FOOT_TIME: f32 = 6.0 / 24.0;
    const RIGHT_FOOT_TIME: f32 = 17.0 / 24.0;

    for (animation_player, anim_state, mut tracker) in &mut query {
        if *anim_state != PlayerAnimState::Walk {
            tracker.previous_time = 0.0;
            continue;
        }

        let Some(walk_animation) = animation_player.animation(anim_graph.walk)
        else {
            tracker.previous_time = 0.0;
            continue;
        };

        let current_time = walk_animation.seek_time();
        let previous_time = tracker.previous_time;

        // ตรวจว่าเวลาแอนิเมชันผ่านจุดเหยียบพื้นหรือยัง
        // รองรับตอนแอนิเมชันวนกลับไปเริ่มต้นด้วย
        let crossed = |step_time: f32| {
            if current_time >= previous_time {
                previous_time < step_time
                    && current_time >= step_time
            } else {
                // Animation วนจากท้ายกลับไปต้น
                previous_time < step_time
                    || current_time >= step_time
            }
        };

        if crossed(LEFT_FOOT_TIME) || crossed(RIGHT_FOOT_TIME) {
            //info!("PLAY FOOTSTEP");

            commands.spawn((AudioPlayer::new(asset_server.load("sounds/sfx_walk.ogg")),PlaybackSettings::DESPAWN));
        }

        tracker.previous_time = current_time;
    }
}

pub fn player_dash_input(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    anim_graph: Res<PlayerAnimationGraph>,
    player_query: Query<(Entity, &Transform, &PlayerCombo), With<Player>>,
    mut anim_query: Query<(Entity, &mut AnimationPlayer, &mut PlayerAnimState), With<PlayerAnimationTarget>>,
    gamepads: Query<&Gamepad>,
    dialog_query: Query<(), Or<(With<GuardianDialogUI>, With<ExitDialogUI>)>>,
) {
    if !dialog_query.is_empty() { return }

    let dash_pressed =
        keyboard.just_pressed(KeyCode::KeyL)
            || gamepads.iter().any(|gamepad| {
                gamepad.just_pressed(
                    GamepadButton::East,
                )
            });

    if !dash_pressed { return }

    let Ok((player_entity, player_tf, combo)) = player_query.single() 
    else { return };

    if combo.current_index.is_some() { return }

    let Ok((entity, mut anim_player, mut anim_state)) = anim_query.single_mut() 
    else { return };

    anim_player.stop_all();
    anim_player.play(anim_graph.dash);
    *anim_state = PlayerAnimState::Dash;

    if *anim_state == PlayerAnimState::Dead {
        return;
    }

    commands.entity(entity).insert(
        PlayerDashTimer(Timer::from_seconds(0.45, TimerMode::Once))
    );

    let dash_direction = player_tf.rotation * Vec3::Z;

    commands.entity(player_entity).insert((
        PlayerDashMove {
            timer: Timer::from_seconds(0.25, TimerMode::Once),
            direction: dash_direction.normalize(),
            speed: 14.0,
        },
        PlayerDashTrailTimer(Timer::from_seconds(0.05, TimerMode::Repeating)),
    ));
}

pub fn player_dash_update(
    mut commands: Commands,
    time: Res<Time>,
    anim_graph: Res<PlayerAnimationGraph>,
    mut anim_query: Query<(Entity, &mut AnimationPlayer, &mut PlayerAnimState, &mut PlayerDashTimer), With<PlayerAnimationTarget>>,
) {
    for (entity, mut anim_player, mut anim_state, mut dash_timer) in &mut anim_query {
        dash_timer.0.tick(time.delta());

        if dash_timer.0.is_finished() {
            anim_player.stop_all();
            anim_player.play(anim_graph.idle).repeat();

            *anim_state = PlayerAnimState::Idle;

            commands.entity(entity).remove::<PlayerDashTimer>();
        }
    }
}

pub fn player_jump_input(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    anim_graph: Res<PlayerAnimationGraph>,
    combo_query: Query<&PlayerCombo, With<Player>>,
    mut player_query: Query<&mut LinearVelocity, With<Player>>,
    mut anim_query: Query<(Entity, &mut AnimationPlayer, &mut PlayerAnimState), With<PlayerAnimationTarget>,>,
    gamepads: Query<&Gamepad>,
    dialog_query: Query<(), Or<(With<GuardianDialogUI>, With<ExitDialogUI>)>>,
    asset_server: Res<AssetServer>
) {
    if !dialog_query.is_empty() {
        return;
    }

    let jump_pressed = keyboard.just_pressed(KeyCode::KeyK) || gamepads.iter().any(|gamepad| {gamepad.just_pressed(GamepadButton::South,)});

    if !jump_pressed {
        return;
    }

    let Ok(combo) = combo_query.single() 
    else { return };

    if combo.current_index.is_some() {
        return;
    }

    let Ok(mut velocity) = player_query.single_mut() 
    else { return };

    let Ok((anim_entity, mut anim_player, mut anim_state)) = anim_query.single_mut() 
    else { return };

    if velocity.y.abs() > 0.1 {
        return;
    }
    if *anim_state == PlayerAnimState::Dead {
        return;
    }

    velocity.y = 8.0;
    anim_player.stop_all();
    anim_player.play(anim_graph.jump);
    *anim_state = PlayerAnimState::Jump;

    commands.entity(anim_entity).insert(
        PlayerJumpTimer(Timer::from_seconds(0.6, TimerMode::Once))
    );
    commands.spawn((AudioPlayer::new(asset_server.load("sounds/sfx_jump.ogg")), PlaybackSettings::DESPAWN));
}

pub fn player_jump_update(
    mut commands: Commands,
    time: Res<Time>,
    anim_graph: Res<PlayerAnimationGraph>,
    player_query: Query<&LinearVelocity, With<Player>>,
    mut anim_query: Query<(Entity, &mut AnimationPlayer, &mut PlayerAnimState, &mut PlayerJumpTimer), With<PlayerAnimationTarget>>,
) {
    let Ok(velocity) = player_query.single() 
    else { return };
    let is_moving = velocity.x.abs() > 0.01 || velocity.z.abs() > 0.01;

    for (entity, mut anim_player, mut anim_state, mut jump_timer) in &mut anim_query {
        jump_timer.0.tick(time.delta());

        if !jump_timer.0.is_finished() { continue }

        anim_player.stop_all();

        if is_moving {
            anim_player.play(anim_graph.walk).repeat();
            *anim_state = PlayerAnimState::Walk;
        } else {
            anim_player.play(anim_graph.idle).repeat();
            *anim_state = PlayerAnimState::Idle;
        }
        commands.entity(entity).remove::<PlayerJumpTimer>();
    }
}

pub fn player_dash_move(
    mut commands: Commands,
    time: Res<Time>,
    mut player_query: Query<(Entity, &mut LinearVelocity, &mut PlayerDashMove), With<Player>>,
) {
    for (entity, mut velocity, mut dash_move) in &mut player_query {
        dash_move.timer.tick(time.delta());
        velocity.x = dash_move.direction.x * dash_move.speed;
        velocity.z = dash_move.direction.z * dash_move.speed;

        if dash_move.timer.is_finished() {
            commands.entity(entity).remove::<PlayerDashMove>();
            commands.entity(entity).remove::<PlayerDashTrailTimer>();
            velocity.x = 0.0;
            velocity.z = 0.0;
        }
    }
}

pub fn update_player_dash_effect(
    mut commands: Commands,
    time: Res<Time>,
    mut effect_query: Query<(Entity, &mut PlayerDashEffect)>,
) {
    for (entity, mut effect) in &mut effect_query {
        effect.timer.tick(time.delta());
        if effect.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub fn spawn_player_dash_trail_during_dash(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut player_query: Query<(&Transform, &mut PlayerDashTrailTimer), With<PlayerDashMove>>,
) {
    for (player_tf, mut trail_timer) in &mut player_query {
        trail_timer.0.tick(time.delta());

        if !trail_timer.0.just_finished() {
            continue;
        }

        commands.spawn((
            PlayerDashEffect {timer: Timer::from_seconds(0.35, TimerMode::Once),},
            SceneRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("player/PlayerMoyaDash.glb"))),
            Transform {
                translation: player_tf.translation + Vec3::Y * -1.0,
                rotation: player_tf.rotation,
                scale: Vec3::splat(1.0),
            },
            GlobalTransform::default(),
            ApplyToonMaterial,

        ));
        
        commands.spawn((AudioPlayer::new(asset_server.load("sounds/moya_dash.ogg")), PlaybackSettings::DESPAWN));
    }
}

pub fn play_player_hurt_animation(
    commands: &mut Commands,
    player_entity: Entity,
    anim_graph: &PlayerAnimationGraph,
    anim_query: &mut Query<(&mut AnimationPlayer,&mut PlayerAnimState),With<PlayerAnimationTarget>>,
    camera_query: &Query<Entity, With<MainCamera>>,
    asset_server: &Res<AssetServer>
) {
    let Ok((
        mut anim_player,
        mut anim_state,
    )) = anim_query.single_mut()
    else {
        return;
    };

    if matches!(
        *anim_state,
        PlayerAnimState::Hurt | PlayerAnimState::Dead
    ) {
        return;
    }

    anim_player.stop_all();
    anim_player.play(anim_graph.hurt);

    *anim_state = PlayerAnimState::Hurt;

    commands.entity(player_entity).insert(
        PlayerHurtTimer(
            // Timer::from_seconds(
            //     0.5,
            //     TimerMode::Once,
            // ),
        ),
    );
    if let Ok(camera_entity) = camera_query.single() {
            commands
                .entity(camera_entity)
                .insert(CameraShake::new(
                    0.6, // สั่น 0.6 วินาที
                    0.18, // ความแรง
                ));
        }
    
    commands.spawn((AudioPlayer::new(asset_server.load("sounds/moya_hurt.ogg")), PlaybackSettings::DESPAWN));
}

pub fn player_return_after_hurt(
    mut commands: Commands,
    anim_graph: Res<PlayerAnimationGraph>,
    player_query: Query<Entity, (With<Player>, With<PlayerHurtTimer>)>,
    mut anim_query: Query<(&mut AnimationPlayer, &mut PlayerAnimState), With<PlayerAnimationTarget>>,
) {
    let Ok(player_entity) = player_query.single() 
    else { return };

    let Ok((mut anim_player, mut anim_state)) =anim_query.single_mut()
    else { return };

    if *anim_state != PlayerAnimState::Hurt {
        return;
    }

    let hurt_finished = anim_player
        .animation(anim_graph.hurt)
        .is_some_and(|animation| animation.is_finished());

    if !hurt_finished {
        return;
    }

    anim_player.stop_all();
    anim_player.play(anim_graph.idle).repeat();
    *anim_state = PlayerAnimState::Idle;

    commands.entity(player_entity).remove::<PlayerHurtTimer>();
}

pub fn player_combo_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    anim_graph: Res<PlayerAnimationGraph>,
    mut combo_query: Query<(Entity, &mut PlayerCombo), With<Player>>,
    mut anim_query: Query<(&mut AnimationPlayer, &mut PlayerAnimState), With<PlayerAnimationTarget>>,
    gamepads: Query<&Gamepad>,
    dialog_query: Query<(), Or<(With<GuardianDialogUI>, With<ExitDialogUI>)>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    if !dialog_query.is_empty() {
        return;
    }
    let attack_pressed =
        keyboard.just_pressed(KeyCode::KeyJ)
            || gamepads.iter().any(|gamepad| {
                gamepad.just_pressed(
                    GamepadButton::West,
                )
            });
    if !attack_pressed {
        return;
    }

    let Ok((player_entity, mut combo)) =
        combo_query.single_mut()
    else {
        return;
    };
    let Ok((mut anim_player, mut anim_state)) = anim_query.single_mut() else { return };

    if matches!(
        *anim_state,
        PlayerAnimState::Hurt | PlayerAnimState::Dead
    ) {
        return;
    }

    if combo.current_index.is_none() {
        start_player_combo_attack(
            player_entity,
            0,
            &anim_graph,
            &mut anim_player,
            &mut anim_state,
            &mut combo,
            &mut commands,
            &asset_server,
        );
    } else {
        combo.queued_next = true;
    }
}

pub fn player_combo_update(
    time: Res<Time>,
    anim_graph: Res<PlayerAnimationGraph>,
    mut combo_query: Query<(Entity, &mut PlayerCombo), With<Player>>,
    mut anim_query: Query<(&mut AnimationPlayer, &mut PlayerAnimState), With<PlayerAnimationTarget>>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let Ok((player_entity, mut combo)) = combo_query.single_mut()
    else {
        return;
    };
    let Some(current_index) = combo.current_index else { return };
    combo.timer.tick(time.delta());
    if !combo.timer.is_finished() {
        return;
    }

    let Ok((mut anim_player, mut anim_state)) = anim_query.single_mut() else { return };
    let next_index = current_index + 1;
    if combo.queued_next && next_index < PLAYER_COMBO_COUNT {
        start_player_combo_attack(
            player_entity,
            next_index,
            &anim_graph,
            &mut anim_player,
            &mut anim_state,
            &mut combo,
            &mut commands,
            &asset_server,
        );
    } else {
        anim_player.stop_all();
        anim_player.play(anim_graph.idle).repeat();
        *anim_state = PlayerAnimState::Idle;
        combo.current_index = None;
        combo.queued_next = false;
    }
}

fn find_animation_player_recursive(
    entity: Entity,
    children_query: &Query<&Children>,
    anim_query: &Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    result: &mut Option<Entity>,
) {
    if result.is_some() {
        return;
    }

    if anim_query.get(entity).is_ok() {
        *result = Some(entity);
        return;
    }

    if let Ok(children) = children_query.get(entity) {
        for child in children.iter() {
            find_animation_player_recursive(child, children_query, anim_query, result);
        }
    }
}

fn update_player_animation(
    anim_graph: Res<PlayerAnimationGraph>,
    player_query: Query<&LinearVelocity, With<Player>>,
    mut anim_query: Query<(&mut AnimationPlayer, &mut PlayerAnimState), With<PlayerAnimationTarget>>,
) {
    let Ok(velocity) = player_query.single() else {return};
    let is_moving = velocity.x.abs() > 0.01 || velocity.z.abs() > 0.01;

    for (mut player, mut anim_state) in &mut anim_query {
        if matches!(
            *anim_state,
            PlayerAnimState::SlapR | PlayerAnimState::SlapL | PlayerAnimState::SlapLR |
            PlayerAnimState::Jump | PlayerAnimState::Hurt | PlayerAnimState::Dash | 
            PlayerAnimState::Power | PlayerAnimState::Dead            
        ) {
            continue;
        }

        if is_moving {
            if *anim_state != PlayerAnimState::Walk {
                player.stop_all();
                player.play(anim_graph.walk).repeat();
                *anim_state = PlayerAnimState::Walk;
            }
        } else {
            if *anim_state != PlayerAnimState::Idle {
                player.stop_all();
                player.play(anim_graph.idle).repeat();
                *anim_state = PlayerAnimState::Idle;
            }
        }
    }
}

pub fn setup_player_status_ui(mut commands: Commands) {
    commands.spawn((
            PlayerStatusUI,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(20.0),
                left: Val::Px(20.0),
                width: Val::Px(260.0),
                height: Val::Px(70.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
                },
            )).with_children(|parent| {
                    parent.spawn((
                        Node {
                            width: Val::Px(240.0),
                            height: Val::Px(24.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.8)),
                    ))
                .with_children(|bar| {
                    bar.spawn((
                        HealthBarFill,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.1, 0.8, 0.1)),
                    ));
                });
                    parent.spawn((
                            Node {
                                width: Val::Px(240.0),
                                height: Val::Px(24.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.8)),
                        ))
                .with_children(|bar| {
                    bar.spawn((
                        ManaBarFill,
                        Node {
                            width: Val::Percent(50.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.1, 0.2, 0.9)),
                    ));
                });
        });
}

pub fn update_player_status_ui(
    player_query: Query<(&Health, &Mana), With<Player>>,
    mut health_bar_query: Query<&mut Node, (With<HealthBarFill>, Without<ManaBarFill>)>,
    mut mana_bar_query: Query<&mut Node, (With<ManaBarFill>, Without<HealthBarFill>)>,
) {
    let Ok((health, mana)) = player_query.single() else {return;};
    let health_percent = health.current as f32 / health.max as f32 * 100.0;
    let mana_percent = mana.current as f32 / mana.max as f32 * 100.0;

    for mut node in &mut health_bar_query {
        node.width = Val::Percent(health_percent.clamp(0.0, 100.0));
    }

    for mut node in &mut mana_bar_query {
        node.width = Val::Percent(mana_percent.clamp(0.0, 100.0));
    }
}

const PLAYER_COMBO_COUNT: usize = 3;

fn combo_duration(index: usize) -> f32 {
    match index {
        0 => 0.45, // SlapR
        1 => 0.45, // SlapL
        2 => 0.65, // SlapLR
        _ => 0.45,
    }
}
fn combo_hit_sound(index: usize) -> &'static str {
    match index {
        0 => "sounds/moya_hit1.ogg",
        1 => "sounds/moya_hit2.ogg",
        2 => "sounds/moya_hit3.ogg",
        _ => "sounds/moya_hit1.ogg",
    }
}

fn combo_anim_node(
    anim_graph: &PlayerAnimationGraph,
    index: usize,
) -> AnimationNodeIndex {
    match index {
        0 => anim_graph.slap_r,
        1 => anim_graph.slap_l,
        2 => anim_graph.slap_lr,
        _ => anim_graph.slap_r,
    }
}

fn combo_anim_state(index: usize) -> PlayerAnimState {
    match index {
        0 => PlayerAnimState::SlapR,
        1 => PlayerAnimState::SlapL,
        2 => PlayerAnimState::SlapLR,
        _ => PlayerAnimState::SlapR,
    }
}

fn start_player_combo_attack(
    player_entity: Entity,
    index: usize,
    anim_graph: &PlayerAnimationGraph,
    anim_player: &mut AnimationPlayer,
    anim_state: &mut PlayerAnimState,
    combo: &mut PlayerCombo,
    commands: &mut Commands,
    asset_server: &AssetServer,
) {
    anim_player.stop_all();

    anim_player.play(
        combo_anim_node(
            anim_graph,
            index,
        ),
    );

    *anim_state = combo_anim_state(index);
    combo.current_index = Some(index);
    combo.queued_next = false;
    combo.timer = Timer::from_seconds(
        combo_duration(index),
        TimerMode::Once,
    );

    commands.spawn((
        AudioPlayer::new(
            asset_server.load(
                combo_hit_sound(index),
            ),
        ),
        PlaybackSettings::DESPAWN,
    ));

    match index {
        // SlapR
        0 => {
            queue_player_punch_hitbox(
                commands,
                player_entity,
                PlayerHand::Right,
                0.18,
                0.12,
            );
        }

        // SlapL
        1 => {
            queue_player_punch_hitbox(
                commands,
                player_entity,
                PlayerHand::Left,
                0.18,
                0.12,
            );
        }

        // SlapLR
        2 => {
            queue_player_punch_hitbox(
                commands,
                player_entity,
                PlayerHand::Right,
                0.14,
                0.12,
            );

            queue_player_punch_hitbox(
                commands,
                player_entity,
                PlayerHand::Left,
                0.36,
                0.12,
            );
        }

        _ => {}
    }
}

fn queue_player_punch_hitbox(
    commands: &mut Commands,
    owner: Entity,
    hand: PlayerHand,
    delay: f32,
    lifetime: f32,
) {
    commands.spawn(PunchHitboxRequest {
        owner,
        hand,
        delay: Timer::from_seconds(
            delay,
            TimerMode::Once,
        ),
        lifetime,
    });
}

fn spawn_requested_player_punch_hitboxes(
    mut commands: Commands,
    time: Res<Time>,

    mut request_query: Query<
        (Entity, &mut PunchHitboxRequest),
    >,

    hand_query: Query<
        (Entity, &PlayerHandBone),
    >,
) {
    for (request_entity, mut request) in &mut request_query {
        request.delay.tick(time.delta());

        if !request.delay.is_finished() {
            continue;
        }

        let Some((hand_entity, _)) = hand_query
            .iter()
            .find(|(_, hand)| hand.0 == request.hand)
        else {
            warn!("Player hand bone not found");

            commands
                .entity(request_entity)
                .despawn();

            continue;
        };

        commands
            .entity(hand_entity)
            .with_children(|parent| {
                parent.spawn((
                    Name::new("Player Punch Hitbox"),

                    PlayerPunchHitbox {
                        // owner: request.owner,
                        // already_hit: Vec::new(),
                    },

                    PlayerPunchHitboxLifetime(
                        Timer::from_seconds(
                            request.lifetime,
                            TimerMode::Once,
                        ),
                    ),

                    // ขนาดหมัด
                    Collider::sphere(0.22),

                    // ตรวจชนอย่างเดียว ไม่ผลักศัตรู
                    Sensor,

                    // อ่านรายชื่อ Entity ที่กำลังชน
                    CollidingEntities::default(),

                    // Offset จากจุด origin ของ Bone
                    Transform::from_xyz(
                        0.0,
                        0.08,
                        0.0,
                    ),
                ));
            });

        commands
            .entity(request_entity)
            .despawn();
    }
}

fn update_player_punch_hitbox_lifetime(
    mut commands: Commands,
    time: Res<Time>,

    mut hitbox_query: Query<
        (
            Entity,
            &mut PlayerPunchHitboxLifetime,
        ),
    >,
) {
    for (entity, mut lifetime) in &mut hitbox_query {
        lifetime.0.tick(time.delta());

        if lifetime.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub fn spawn_floating_damage_text(
    commands: &mut Commands,
    damage: i32,
    position: Vec3,
    kind: FloatingDamageKind,
) {
    let (text, font_size, color, velocity, lifetime) =
        match kind {
            FloatingDamageKind::EnemyNormal => (
                format!("{}", damage),
                32.0,
                Color::srgb(1.0, 1.0, 1.0),
                Vec3::new(0.0, 1.5, 0.0),
                0.8,
            ),

            FloatingDamageKind::EnemyCritical => (
                format!("{}", damage),
                52.0,
                Color::srgb(1.0, 0.85, 0.1),
                Vec3::new(0.0, 2.0, 0.0),
                1.1,
            ),

            FloatingDamageKind::PlayerHit => (
                format!("{}", damage),
                40.0,
                Color::srgb(1.0, 0.05, 0.05),
                Vec3::new(-0.5, 1.7, 0.0),
                1.0,
            ),

            FloatingDamageKind::PlayerDrain => (
                format!("{}", damage),
                40.0,
                Color::srgb(0.85, 0.0, 0.0),
                Vec3::new(0.5, 1.7, 0.0),
                1.0,
            ),
            FloatingDamageKind::Heal => (
                format!("{}", damage),
                36.0,
                Color::srgb(0.2, 1.0, 0.3),
                Vec3::new(0.0, 1.3, 0.0),
                1.0,
            ),
            FloatingDamageKind::Mana => (
                format!("{}", damage),
                36.0,
                Color::srgb(0.1, 0.2, 0.9),
                Vec3::new(0.0, 1.2, 0.0),
                1.0,
            ),
        };

    commands.spawn((
        FloatingDamageText {
            timer: Timer::from_seconds(
                lifetime,
                TimerMode::Once,
            ),
            world_position: position,
            velocity,
        },
        Text::new(text),
        TextFont {font_size, ..default()},
        TextColor(color),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            ..default()
        },
    ));
}

pub fn update_floating_damage_text(
    mut commands: Commands,
    time: Res<Time>,
    camera_query: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut text_query: Query<(Entity, &mut Node, &mut FloatingDamageText)>,
) {
    let active_camera = camera_query.iter().find(|(cam, _)| cam.is_active);

    for (entity, mut node, mut floating_text) in &mut text_query {
        floating_text.timer.tick(time.delta());
        let velocity = floating_text.velocity;
        let delta_seconds = time.delta_secs();
        floating_text.world_position += velocity * delta_seconds;
        if floating_text.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        let Some((camera, camera_transform)) = active_camera else {
            continue;
        };
        let Ok(screen_pos) = camera.world_to_viewport(camera_transform, floating_text.world_position)
        else {
            continue;
        };
        node.left = Val::Px(screen_pos.x);
        node.top = Val::Px(screen_pos.y);
    }
}

fn pseudo_random(seed: f32) -> f32 {
    (seed.sin() * 43758.5453).fract().abs()
}

fn spawn_defeat_particles(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    position: Vec3,
    seed: f32,
) {
    for i in 0..12 {
        let r1 = pseudo_random(seed + i as f32 * 1.37);
        let r2 = pseudo_random(seed + i as f32 * 2.11);
        let r3 = pseudo_random(seed + i as f32 * 3.73);

        let size = 0.08 + r1 * 0.22;

        let offset = Vec3::new(
            (r2 - 0.5) * 1.2,
            0.3 + r1 * 0.4,
            (r3 - 0.5) * 1.2,
        );

        let velocity = Vec3::new(
            (r2 - 0.5) * 0.6,
            1.2 + r1 * 1.4,
            (r3 - 0.5) * 0.6,
        );

        commands.spawn((
            DefeatParticle {
                velocity,

                state: DefeatParticleState::Rising,

                state_timer: Timer::from_seconds(
                    0.35 + r2 * 0.25,
                    TimerMode::Once,
                ),

                lifetime: Timer::from_seconds(
                    4.0,
                    TimerMode::Once,
                ),
            },

            Mesh3d(
                meshes.add(
                    Sphere::new(size),
                ),
            ),

            MeshMaterial3d(
                materials.add(
                    StandardMaterial {
                        base_color: Color::srgba(
                            1.0,
                            1.0,
                            1.0,
                            0.45,
                        ),

                        alpha_mode:
                            AlphaMode::Blend,

                        ..default()
                    },
                ),
            ),

            Transform::from_translation(
                position + offset,
            ),

            GlobalTransform::default(),
        ));
    }
}
pub fn spawn_critical_hit_particle(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    position: Vec3,
) {
    let duration = 0.5; // เวลาทั้งหมด 0.5 วินาที
    // หมุน 2 รอบ = 4 * PI เรเดียน
    let rotation_speed = (4.0 * std::f32::consts::PI) / duration;

    // ✅ สร้างรูป 5 เหลี่ยม (Pentagon) รัศมี 0.6
    let mesh = meshes.add(RegularPolygon::default());
    let material = materials.add(StandardMaterial {
        // ★ ช่องที่ 4 = alpha, เริ่มที่ 1.0 (ทึบสนิท) แล้วค่อยลดใน update
        base_color: Color::srgba(1.0, 0.85, 0.0, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None, // รูปแบน เปิดไว้ให้เห็นทั้งสองด้าน ไม่งั้นตอนหันหลังจะหายไปเฉยๆ
        ..default()
    });

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(position + Vec3::new(0.0, 0.2, 0.0)),
        CriticalHitParticle {
            lifetime: Timer::from_seconds(duration, TimerMode::Once),
            rotation_speed,
        },
    ));
}
pub fn update_critical_hit_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>, // ★ ต้องเป็น ResMut เพื่อ get_mut ได้
    mut query: Query<(
        Entity,
        &mut Transform,
        &MeshMaterial3d<StandardMaterial>, // ★ ดึง handle ของ material มาด้วย
        &mut CriticalHitParticle,
    )>,
) {
    for (entity, mut transform, material_handle, mut particle) in &mut query {
        particle.lifetime.tick(time.delta());
        let t = particle.lifetime.fraction(); // 0.0 → 1.0

        // หมุน 2 รอบตามปกติ
        transform.rotate_z(particle.rotation_speed * time.delta_secs());

        // ★ fade out: แก้ alpha ของ material ผ่าน handle
        if let Some(mat) = materials.get_mut(&material_handle.0) {
            mat.base_color.set_alpha(1.0 - t);
            // อยากให้สว่างค้างไว้แล้วค่อยหายเร็วๆ: ใช้ (1.0 - t).powi(2)
        }

        if particle.lifetime.is_finished() {
            commands.entity(entity).despawn();
            // ถ้าเกม spawn บ่อยๆ แนะนำเปิดบรรทัดนี้ ไม่งั้น material
            // จะสะสมอยู่ใน Assets ตลอดไป (despawn entity ไม่ได้ลบ asset ให้)
            // materials.remove(&material_handle.0);
        }
    }
}
pub fn update_defeat_particles(
    mut commands: Commands,
    time: Res<Time>,
    player_query: Query<&GlobalTransform, With<Player>>,
    mut particle_query: Query<
        (
            Entity,
            &mut Transform,
            &mut DefeatParticle,
        ),
        Without<Player>,
    >,
) {
    let delta_seconds = time.delta_secs();
    let player_target = player_query.single().ok().map(|player_transform| {player_transform.translation()+ Vec3::Y * 0.4});
    for (particle_entity, mut particle_transform, mut particle,) in &mut particle_query {
        particle.lifetime.tick(time.delta());
        if particle.lifetime.is_finished() {
            commands.entity(particle_entity).despawn();
            continue;
        }
        match particle.state {
            DefeatParticleState::Rising => {
                particle.state_timer.tick(time.delta());
                // ช่วงแรกยังใช้ความเร็วลอยขึ้นแบบเดิม
                particle_transform.translation += particle.velocity * delta_seconds;
                if particle.state_timer.is_finished() {
                    particle.state = DefeatParticleState::ChasingPlayer;
                }
            }
            DefeatParticleState::ChasingPlayer => {
                let Some(target_position) = player_target
                else {
                    continue;
                };
                let to_player = target_position - particle_transform.translation;
                let distance = to_player.length();
                if distance <= 0.35 {
                    commands.entity(particle_entity).despawn();
                    continue;
                }
                let direction = to_player.normalize();
                let desired_velocity = direction * 7.0;
                let turn_amount = (8.0 * delta_seconds).clamp(0.0, 1.0);
                particle.velocity = particle.velocity.lerp(desired_velocity,turn_amount,);
                particle_transform.translation += particle.velocity * delta_seconds;
            }
        }
    }
}

pub fn rebuild_player_combat_stats_from_exp(
    mut player_query: Query<(&BaseStats,&ElementMastery,&mut CombatStats,&mut Health,&mut Mana),(With<Player>,Changed<ElementMastery>,)>,
) {
    for (base,mastery,mut combat,mut health,mut mana) in &mut player_query{
        let new_stats = combat_stats_from_element_exp(base, mastery);
        *combat = new_stats;
        let new_hp_max = new_stats.max_hp.round() as i32;
        let new_mp_max = new_stats.max_mp.round() as i32;
        health.max = new_hp_max;
        health.current = health.current.clamp(0, new_hp_max);
        mana.max = new_mp_max;
        mana.current = mana.current.clamp(0, new_mp_max);
    }
}

pub fn respawn_player_when_defeated(
    mut commands: Commands,
    anim_graph: Res<PlayerAnimationGraph>,
    asset_server: Res<AssetServer>,
    mut next_scene: ResMut<NextState<GameScene>>,
    mut player_query: Query<(Entity,&mut Health,&mut Transform,&mut LinearVelocity,&mut PlayerCombo,),With<Player>,>,
    mut anim_query: Query<(Entity,&mut AnimationPlayer,&mut PlayerAnimState,),With<PlayerAnimationTarget>,>,
    camera_query: Query<Entity, With<MainCamera>>,
) {
    let Ok((
        player_entity,
        mut health,
        mut transform,
        mut velocity,
        mut combo,
    )) = player_query.single_mut()
    else {
        return;
    };

    let Ok((
        animation_entity,
        mut animation_player,
        mut animation_state,
    )) = anim_query.single_mut()
    else {
        return;
    };

    // Player ยังไม่ตาย
    if health.current > 0 {
        return;
    }

    // หยุด Player ขณะตาย
    velocity.x = 0.0;
    velocity.y = 0.0;
    velocity.z = 0.0;

    // เพิ่งตาย เริ่มเล่น Animation Dead
    if *animation_state != PlayerAnimState::Dead {
        combo.current_index = None;
        combo.queued_next = false;
        commands.spawn((AudioPlayer::new(asset_server.load("sounds/moya_dead.ogg")), PlaybackSettings::DESPAWN));
        if let Ok(camera_entity) = camera_query.single() {
            commands
                .entity(camera_entity)
                .insert(CameraShake::new(
                    0.6, // สั่น 0.6 วินาที
                    0.18, // ความแรง
                ));
        }
        // ล้างการเคลื่อนไหวและสถานะเก่าที่อาจค้าง
        commands
            .entity(player_entity)
            .remove::<PlayerDashMove>()
            .remove::<PlayerDashTrailTimer>()
            .remove::<PlayerHurtTimer>()
            .remove::<PlayerChaseTarget>();

        commands
            .entity(animation_entity)
            .remove::<PlayerDashTimer>()
            .remove::<PlayerJumpTimer>()
            .remove::<PlayerPowerTimer>();

        animation_player.stop_all();

        // Dead ต้องไม่ repeat
        animation_player.play(anim_graph.dead);

        *animation_state = PlayerAnimState::Dead;

        commands.spawn((
            AudioPlayer::new(
                asset_server.load("sounds/sfx_fall.ogg"),
            ),
            PlaybackSettings::DESPAWN.with_speed(1.8)
        ));

        return;
    }

    // อยู่ในท่า Dead แล้ว รอให้เล่นจบจริง
    let dead_finished = animation_player
        .animation(anim_graph.dead)
        .is_some_and(|animation| animation.is_finished());

    if !dead_finished {
        return;
    }

    // ==========================================
    // ท่า Dead จบแล้ว ค่อยเตรียม Player เกิดใหม่
    // ==========================================

    // ตำแหน่งเกิด Player ใน Hub
    transform.translation = Vec3::new(0.0, 2.0, 0.0);

    velocity.x = 0.0;
    velocity.y = 0.0;
    velocity.z = 0.0;

    health.current = health.max;

    animation_player.stop_all();
    animation_player
        .play(anim_graph.idle)
        .repeat();

    *animation_state = PlayerAnimState::Idle;

    // ไม่ว่าตายจากฉากไหน ให้โหลด Hub ใหม่
    next_scene.set(GameScene::LoadingHub);
}

const PLAYER_LEFT_HAND_BONE: &str = "mixamorig_LeftHand";
const PLAYER_RIGHT_HAND_BONE: &str = "mixamorig_RightHand";
fn tag_player_hand_bones(
    mut commands: Commands,

    bone_query: Query<
        (Entity, &Name),
        Added<Name>,
    >,

    child_of_query: Query<&ChildOf>,
    player_query: Query<(), With<Player>>,
) {
    for (entity, name) in &bone_query {
        if !belongs_to_player(
            entity,
            &child_of_query,
            &player_query,
        ) {
            continue;
        }

        let hand = match name.as_str() {
            PLAYER_LEFT_HAND_BONE => PlayerHand::Left,
            PLAYER_RIGHT_HAND_BONE => PlayerHand::Right,
            _ => continue,
        };

        commands.entity(entity).insert(PlayerHandBone(hand));
        info!("Found player hand bone: {}", name.as_str());
    }
}
fn belongs_to_player(
    entity: Entity,
    child_of_query: &Query<&ChildOf>,
    player_query: &Query<(), With<Player>>,
) -> bool {
    let mut current = entity;
    loop {
        if player_query.get(current).is_ok() {
            return true;
        }
        let Ok(child_of) = child_of_query.get(current) else {
            return false;
        };
        current = child_of.parent();
    }
}
fn spawn_player_slap_hitbox(
    mut commands: Commands,
    anim_query: Query<
        &PlayerAnimState,
        (
            With<PlayerAnimationTarget>,
            Changed<PlayerAnimState>,
        ),
    >,
    bone_query: Query<(Entity, &Name)>,
    child_of_query: Query<&ChildOf>,
    player_query: Query<(), With<Player>>,
) {
    let Ok(anim_state) = anim_query.single()
    else {
        return;
    };

    let is_slap = matches!(*anim_state,PlayerAnimState::SlapR | PlayerAnimState::SlapL | PlayerAnimState::SlapLR);
    if !is_slap {
        return;
    }
    let mut spawned_count = 0;

    for (bone_entity, bone_name) in &bone_query {
        if !belongs_to_player(bone_entity,&child_of_query,&player_query,) {
            continue;
        }

        let correct_hand = match *anim_state {
            PlayerAnimState::SlapR => {bone_name.as_str() == PLAYER_RIGHT_HAND_BONE}
            PlayerAnimState::SlapL => {bone_name.as_str() == PLAYER_LEFT_HAND_BONE}
            // SlapLR ให้ Collider ออกทั้งสองมือ
            PlayerAnimState::SlapLR => {bone_name.as_str() == PLAYER_RIGHT_HAND_BONE || bone_name.as_str() == PLAYER_LEFT_HAND_BONE}
            _ => false,
        };

        if !correct_hand {
            continue;
        }

        commands.entity(bone_entity)
            .with_children(|parent| {
                parent.spawn((
                    Name::new("Player Slap Hitbox"),
                    PlayerSlapHitbox {lifetime: Timer::from_seconds(0.30,TimerMode::Once,),has_hit: false},
                    // ขนาด Collider ที่มือ
                    Collider::sphere(0.22),
                    // ตรวจชนแต่ไม่ผลัก Enemy
                    Sensor,
                    // จำเป็นสำหรับ CollisionStart
                    CollisionEventsEnabled,
                    // Collider อยู่ตรง origin ของกระดูกมือ
                    Transform::IDENTITY,
                ));
            });
        spawned_count += 1;
    }
    if spawned_count == 0 {
        warn!("Slap hitbox not spawned: hand bone not found");
    }
}

const SLAP_CRIT_KNOCKBACK_SPEED: f32 = 8.0;
const SLAP_CRIT_KNOCKBACK_UP: f32 = 4.5;
const SLAP_CRIT_KNOCKBACK_DURATION: f32 = 0.25;

const SLAP_CRIT_DEATH_KNOCKBACK_SPEED: f32 = 9.0;
const SLAP_CRIT_DEATH_KNOCKBACK_UP: f32 = 5.0;

fn player_slap_hit_enemy(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut collision_reader: MessageReader<CollisionStart>,
    mut hitbox_query: Query<&mut PlayerSlapHitbox>,
    mut player_query: Query<
        (
            Entity,
            &CombatStats,
            &AtkAndDefElement,
            &mut ElementMastery,
            &GlobalTransform,
        ),
        (
            With<Player>,
            Without<CombatTarget>,
        ),
    >,
    mut target_query: Query<
        (
            &mut Health,
            &CombatStats,
            &AtkAndDefElement,
            &GlobalTransform,
            Option<&ElementExpReward>,
            Option<&mut EnemyState>,
            Option<&mut LinearVelocity>,
        ),
        (
            With<CombatTarget>,
            Without<Player>,
        ),
    >,
    camera_query: Query<Entity, With<MainCamera>>,
    element_drop_assets: Res<ElementDropAssets>,
) {
    let Ok((
        player_entity,
        player_stats,
        player_element,
        mut _element_mastery,
        player_transform,
    )) = player_query.single_mut()
    else {
        return;
    };
    let mut rng = rand::rng();
    for event in collision_reader.read() {
        // เช็กว่าฝั่งไหนคือ Hitbox ของ Player
        let (hitbox_entity,target_entity,) = if hitbox_query.contains(event.collider1) {
            (event.collider1,event.body2.unwrap_or(event.collider2))
        } else if hitbox_query.contains(event.collider2,) {
            (event.collider2,event.body1.unwrap_or(event.collider1))
        } else {
            continue;
        };

        let Ok(mut hitbox) = hitbox_query.get_mut(hitbox_entity)
        else {
            continue;
        };
        // Hitbox นี้เคยทำดาเมจแล้ว
        if hitbox.has_hit {
            continue;
        }
        let Ok((
            mut target_health,
            target_stats,
            target_element,
            target_transform,
            reward,
            mut enemy_state,
            mut target_velocity,
        )) = target_query.get_mut(
            target_entity,
        )
        else {
            continue;
        };

        // ห้ามแจก EXP หรือทำดาเมจซ้ำ
        if target_health.current <= 0 {
            commands
                .entity(hitbox_entity)
                .despawn();

            continue;
        }

        hitbox.has_hit = true;

        let (
            base_damage,
            is_critical,
        ) = calculate_combat_damage(
            player_stats,
            target_stats,
            &mut rng,
        );

        let element_multiplier =
            elemental_multiplier(
                player_element.0,
                target_element.0,
            );

        let damage = (base_damage as f32 * element_multiplier).round().max(1.0) as i32;
        let target_position = target_transform.translation();
        if is_critical {
            if let Ok(camera_entity) = camera_query.single() {
                commands.entity(camera_entity).insert(CameraShake::new(0.15, 0.08));
            }
            
            // === เพิ่มบรรทัดนี้เพื่อ Spawn Particle ===
            spawn_critical_hit_particle(
                &mut commands,
                &mut meshes,
                &mut materials,
                target_position + Vec3::new(0.0, 1.0, 0.0), // ปรับตำแหน่ง Y ตามความเหมาะสม
            );
        }
        target_health.current -= damage;

        target_health.current =
            target_health.current.clamp(
                0,
                target_health.max,
            );

        let damage_kind =
            if is_critical {
                FloatingDamageKind::EnemyCritical
            } else {
                FloatingDamageKind::EnemyNormal
            };

        spawn_floating_damage_text(
            &mut commands,
            damage,
            target_position
                + Vec3::new(0.0, 2.0, 0.0),
            damage_kind,
        );

        info!(
            "Slap hit: damage={}, HP={}/{}",
            damage,
            target_health.current,
            target_health.max,
        );

        // ==============================
        // ยังไม่ตาย → เล่น Hurt
        // ==============================
        if target_health.current > 0 {
            if let Some(state) = enemy_state.as_mut() {
                **state = EnemyState::Hurt;

                commands
                    .entity(target_entity)
                    .insert(
                        EnemyStateTimer(
                            Timer::from_seconds(
                                0.45,
                                TimerMode::Once,
                            ),
                        ),
                    );

                // ==============================
                // ถ้าติด Critical → กระเด็นถอยหลัง + ลอยขึ้น
                // ==============================
                if is_critical {
                    let player_position = player_transform.translation();

                    let knockback_direction = Vec3::new(
                        target_position.x - player_position.x,
                        0.0,
                        target_position.z - player_position.z,
                    )
                    .normalize_or_zero();

                    if let Some(velocity) = target_velocity.as_mut() {
                        velocity.x = knockback_direction.x * SLAP_CRIT_KNOCKBACK_SPEED;
                        velocity.z = knockback_direction.z * SLAP_CRIT_KNOCKBACK_SPEED;
                        velocity.y = SLAP_CRIT_KNOCKBACK_UP;
                    }

                    commands
                        .entity(target_entity)
                        .insert(CriticalKnockback {
                            timer: Timer::from_seconds(
                                SLAP_CRIT_KNOCKBACK_DURATION,
                                TimerMode::Once,
                            ),
                            ground_y: target_position.y,
                        });
                }
            }
            commands.entity(player_entity).insert(PlayerChaseTarget {
                target: target_entity,
                timer: Timer::from_seconds(PLAYER_CHASE_WINDOW, TimerMode::Once),
            });
            commands
                .entity(hitbox_entity)
                .despawn();

            continue;
        }

        // ==============================
        // HP เหลือ 0 → แจก EXP
        // ==============================
        if let Some(reward) = reward {
            spawn_element_reward_drops(
                &mut commands,
                &element_drop_assets,
                reward,
                target_transform.translation(),
                target_transform.rotation(),
                &mut rng,
            );
        }

        // ==============================
        // มี EnemyState = Muamua
        // เล่น Dead ก่อน ยังไม่ despawn
        // ==============================
        if let Some(state) = enemy_state.as_mut(){
            **state =EnemyState::Dead;
            let player_position = player_transform.translation();

            let knockback_direction = Vec3::new(
                target_position.x - player_position.x,
                0.0,
                target_position.z - player_position.z,
            )
            .normalize_or_zero();

            if let Some(velocity) = target_velocity.as_mut() {
                let death_knockback_speed = if is_critical {
                    SLAP_CRIT_DEATH_KNOCKBACK_SPEED
                } else {
                    6.0
                };

                velocity.x = knockback_direction.x * death_knockback_speed;
                velocity.z = knockback_direction.z * death_knockback_speed;

                if is_critical {
                    velocity.y = SLAP_CRIT_DEATH_KNOCKBACK_UP;
                }
            }

            if is_critical {
                commands
                    .entity(target_entity)
                    .insert(CriticalKnockback {
                        timer: Timer::from_seconds(
                            SLAP_CRIT_KNOCKBACK_DURATION,
                            TimerMode::Once,
                        ),
                        ground_y: target_position.y,
                    });
            }

            // ป้องกัน Player ตบซ้ำระหว่างเล่น Dead
            commands
                .entity(target_entity)
                .remove::<CombatTarget>();

            spawn_defeat_particles(
                &mut commands,
                &mut meshes,
                &mut materials,
                target_position,
                time.elapsed_secs(),
            );

            commands
                .entity(hitbox_entity)
                .despawn();

            continue;
        }

        // ==============================
        // ไม่มี EnemyState
        // เช่น Basic / Advanced Practice
        // ตายแล้วหายทันทีเหมือนเดิม
        // ==============================
        spawn_defeat_particles(
            &mut commands,
            &mut meshes,
            &mut materials,
            target_position,
            time.elapsed_secs(),
        );

        commands
            .entity(target_entity)
            .despawn();

        commands
            .entity(hitbox_entity)
            .despawn();
    }
}

fn despawn_player_slap_hitbox(
    mut commands: Commands,
    time: Res<Time>,

    mut hitbox_query: Query<
        (
            Entity,
            &mut PlayerSlapHitbox,
        ),
    >,
) {
    for (entity, mut hitbox) in &mut hitbox_query {
        hitbox.lifetime.tick(time.delta());

        if hitbox.lifetime.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
fn setup_player_energy_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<
        Assets<PlayerEnergyMaterial>,
    >,
) {
    commands.insert_resource(
        PlayerEnergyAssets {
            mesh: meshes.add(
                Sphere::new(0.32),
            ),

            material: materials.add(
                PlayerEnergyMaterial {},
            ),
        },
    );
}
fn player_energy_input(
    mut commands: Commands,

    keyboard: Res<ButtonInput<KeyCode>>,

    gamepads: Query<&Gamepad>,

    energy_assets: Res<PlayerEnergyAssets>,

    mut player_query: Query<
        (&Transform, &mut Mana),
        With<Player>,
    >,

    dialog_query: Query<
        (),
        With<GuardianDialogUI>,
    >,
    anim_graph: Res<PlayerAnimationGraph>,

    mut anim_query: Query<
        (
            Entity,
            &mut AnimationPlayer,
            &mut PlayerAnimState,
        ),
        With<PlayerAnimationTarget>,
    >,
    asset_server: Res<AssetServer>
) {
    if !dialog_query.is_empty() {
        return;
    }

    let energy_pressed =
        keyboard.just_pressed(KeyCode::KeyI)
            || gamepads.iter().any(
                |gamepad| {
                    gamepad.just_pressed(
                        GamepadButton::North,
                    )
                },
            );

    if !energy_pressed {
        return;
    }
    let Ok((player_transform, mut mana)) =
        player_query.single_mut()
    else {
        return;
    };

    if mana.current < 3 {
        info!(
            "Not enough mana: {}/{}",
            mana.current,
            mana.max,
        );

        return;
    }
    
    
    let Ok((
        anim_entity,
        mut anim_player,
        mut anim_state,
    )) = anim_query.single_mut()
    else {
        return;
    };

    if matches!(
        *anim_state,
        PlayerAnimState::Hurt
            | PlayerAnimState::Dash
            | PlayerAnimState::Jump
            | PlayerAnimState::Power
            | PlayerAnimState::Dead
    ) {
        return;
    }
    mana.current -= 3;

    anim_player.stop_all();
    anim_player.play(anim_graph.power);

    *anim_state = PlayerAnimState::Power;
    commands.spawn((AudioPlayer::new(asset_server.load("sounds/moya_power.ogg")), PlaybackSettings::DESPAWN));
    commands.entity(anim_entity).insert(
        PlayerPowerTimer(
            Timer::from_seconds(
                0.70,
                TimerMode::Once,
            ),
        ),
    );

    // ใช้ทิศเดียวกับระบบ Dash ของมึง
    let direction =
        player_transform.rotation * Vec3::Z;

    let direction = direction.normalize();

    // ปล่อยจากด้านหน้าบริเวณกลางตัว
    let spawn_position =
        player_transform.translation
            + Vec3::Y * 0.45
            + direction * 0.90;

    commands.spawn((
        Name::new("Player Energy Ball"),

        PlayerEnergyBall {
            direction,
            speed: 12.0,

            lifetime: Timer::from_seconds(
                2.0,
                TimerMode::Once,
            ),
            has_hit: false,
        },

        Mesh3d(
            energy_assets.mesh.clone(),
        ),

        MeshMaterial3d(
            energy_assets.material.clone(),
        ),
        RigidBody::Kinematic,
        Collider::sphere(0.32),
        Sensor,
        CollisionEventsEnabled,

        Transform {
            translation: spawn_position,
            rotation: player_transform.rotation,
            scale: Vec3::ONE,
        },

        GlobalTransform::default(),
    ));
}

fn update_player_energy_ball(
    mut commands: Commands,
    time: Res<Time>,

    mut energy_query: Query<
        (
            Entity,
            &mut Transform,
            &mut PlayerEnergyBall,
        ),
    >,
) {
    let delta_seconds =
        time.delta_secs();

    for (
        entity,
        mut transform,
        mut energy,
    ) in &mut energy_query
    {
        energy.lifetime.tick(
            time.delta(),
        );

        transform.translation +=
            energy.direction
                * energy.speed
                * delta_seconds;

        if energy.lifetime.is_finished() {
            commands
                .entity(entity)
                .despawn();
        }
    }
}
const ENERGY_KNOCKBACK_SPEED: f32 = 6.0;
const ENERGY_CRIT_KNOCKBACK_SPEED: f32 = 8.0;
const ENERGY_CRIT_KNOCKBACK_UP: f32 = 4.5;
const ENERGY_CRIT_DEATH_KNOCKBACK_SPEED: f32 = 9.0;
const ENERGY_CRIT_DEATH_KNOCKBACK_UP: f32 = 5.0;
fn player_energy_hit_enemy(
    mut commands: Commands,
    time: Res <Time >,
    mut meshes: ResMut <Assets <Mesh > >,
    mut materials: ResMut <Assets <StandardMaterial > >,
    mut collision_reader: MessageReader <CollisionStart >,
    mut energy_query: Query < &mut PlayerEnergyBall >,
    mut player_query: Query <
    (
     &CombatStats,
     &AtkAndDefElement,
     &mut ElementMastery,
    ),
    (
    With <Player >,
    Without <CombatTarget >,
    ),
     >,
    mut target_query: Query <
    (
     &mut Health,
     &CombatStats,
     &AtkAndDefElement,
     &GlobalTransform,
    Option < &ElementExpReward >,
    Option < &mut EnemyState >,
    Option < &mut LinearVelocity >,       // ← เพิ่ม
    ),
    (
    With <CombatTarget >,
    Without <Player >,
    ),
     >,
    camera_query: Query <Entity, With <MainCamera > >,
    element_drop_assets: Res <ElementDropAssets >,
    asset_server: Res <AssetServer >
) {
    let Ok((
        player_stats,
        player_element,
        mut _element_mastery,
    )) = player_query.single_mut()
    else {
        return;
    };
    let mut rng = rand::rng();

    for event in collision_reader.read() {
        let (
            energy_entity,
            target_entity,
        ) = if energy_query.contains(
            event.collider1,
        ) {
            (
                event.collider1,
                event.body2
                    .unwrap_or(event.collider2),
            )
        } else if energy_query.contains(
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

        let Ok(mut energy) =
            energy_query.get_mut(energy_entity)
        else {
            continue;
        };

        if energy.has_hit {
            continue;
        }

        let investigate_direction = Vec3::new(
            -energy.direction.x,
            0.0,
            -energy.direction.z,
        )
        .normalize_or_zero();

        let Ok((
            mut target_health,
            target_stats,
            target_element,
            target_transform,
            reward,
            mut enemy_state,
            mut target_velocity,            // ← เพิ่ม
        )) = target_query.get_mut(target_entity)
        else {
            continue;
        };

        if target_health.current <= 0 {
            commands
                .entity(energy_entity)
                .despawn();
            continue;
        }

        energy.has_hit = true;

        let (base_damage, is_critical) =
            calculate_combat_damage(
                player_stats,
                target_stats,
                &mut rng,
            );

        let element_multiplier =
            elemental_multiplier(
                player_element.0,
                target_element.0,
            );

        let damage = (base_damage as f32
            * element_multiplier)
            .round()
            .max(1.0) as i32;

        let target_position =
            target_transform.translation();

        if is_critical {
            commands.spawn((
                AudioPlayer::new(
                    asset_server.load(
                        "sounds/moya_power_detection.ogg",
                    ),
                ),
                PlaybackSettings::DESPAWN,
            ));
            if let Ok(camera_entity) =
                camera_query.single()
            {
                commands
                    .entity(camera_entity)
                    .insert(CameraShake::new(
                        0.15, 0.08,
                    ));
            }
            spawn_critical_hit_particle(
                &mut commands,
                &mut meshes,
                &mut materials,
                target_position
                    + Vec3::new(0.0, 1.0, 0.0),
            );
        }

        target_health.current -= damage;
        target_health.current =
            target_health.current.clamp(
                0,
                target_health.max,
            );

        let damage_kind =
            if is_critical {
                FloatingDamageKind::EnemyCritical
            } else {
                FloatingDamageKind::EnemyNormal
            };

        spawn_floating_damage_text(
            &mut commands,
            damage,
            target_position
                + Vec3::new(0.0, 2.0, 0.0),
            damage_kind,
        );

        info!(
            "Energy hit: damage={}, HP={}/{}",
            damage,
            target_health.current,
            target_health.max,
        );

        commands
            .entity(energy_entity)
            .despawn();

        // ==============================
        // ศัตรูยังไม่ตาย → Hurt + Knockback
        // ==============================
        if target_health.current > 0 {
            if let Some(state) =
                enemy_state.as_mut()
            {
                **state = EnemyState::Hurt;
                commands
                    .entity(target_entity)
                    .insert((
                        EnemyStateTimer(
                            Timer::from_seconds(
                                0.45,
                                TimerMode::Once,
                            ),
                        ),
                        EnemyInvestigateDirection {
                            direction:
                                investigate_direction,
                            timer: Timer::from_seconds(
                                3.0,
                                TimerMode::Once,
                            ),
                        },
                    ));

                // ★ Knockback ตามทิศลูกพลัง
                if let Some(velocity) =
                    target_velocity.as_mut()
                {
                    let knockback_speed =
                        if is_critical {
                            ENERGY_CRIT_KNOCKBACK_SPEED
                        } else {
                            ENERGY_KNOCKBACK_SPEED
                        };

                    velocity.x =
                        energy.direction.x
                            * knockback_speed;
                    velocity.z =
                        energy.direction.z
                            * knockback_speed;

                    if is_critical {
                        velocity.y =
                            ENERGY_CRIT_KNOCKBACK_UP;
                    }
                }

                // ★ Critical → เพิ่ม CriticalKnockback
                if is_critical {
                    commands
                        .entity(target_entity)
                        .insert(CriticalKnockback {
                            timer: Timer::from_seconds(
                                SLAP_CRIT_KNOCKBACK_DURATION,
                                TimerMode::Once,
                            ),
                            ground_y:
                                target_position.y,
                        });
                }
            }
            continue;
        }

        // ==============================
        // ศัตรูตาย → แจก EXP + Dead + Knockback
        // ==============================
        if let Some(reward) = reward {
            spawn_element_reward_drops(
                &mut commands,
                &element_drop_assets,
                reward,
                target_transform.translation(),
                target_transform.rotation(),
                &mut rng,
            );
        }

        spawn_defeat_particles(
            &mut commands,
            &mut meshes,
            &mut materials,
            target_position,
            time.elapsed_secs(),
        );

        if let Some(state) =
            enemy_state.as_mut()
        {
            **state = EnemyState::Dead;
            commands
                .entity(target_entity)
                .insert(
                    EnemyStateTimer(
                        Timer::from_seconds(
                            1.20,
                            TimerMode::Once,
                        ),
                    ),
                )
                .remove::<CombatTarget>();

            // ★ Knockback ตอนตาย
            if let Some(velocity) =
                target_velocity.as_mut()
            {
                let death_knockback_speed =
                    if is_critical {
                        ENERGY_CRIT_DEATH_KNOCKBACK_SPEED
                    } else {
                        ENERGY_KNOCKBACK_SPEED
                    };

                velocity.x =
                    energy.direction.x
                        * death_knockback_speed;
                velocity.z =
                    energy.direction.z
                        * death_knockback_speed;

                if is_critical {
                    velocity.y =
                        ENERGY_CRIT_DEATH_KNOCKBACK_UP;
                }
            }

            // ★ Critical → เพิ่ม CriticalKnockback
            if is_critical {
                commands
                    .entity(target_entity)
                    .insert(CriticalKnockback {
                        timer: Timer::from_seconds(
                            SLAP_CRIT_KNOCKBACK_DURATION,
                            TimerMode::Once,
                        ),
                        ground_y:
                            target_position.y,
                    });
            }

            continue;
        }

        // Practice enemy ไม่มี EnemyState
        commands
            .entity(target_entity)
            .despawn();
    }
}
fn player_power_update(
    mut commands: Commands,
    time: Res<Time>,
    anim_graph: Res<PlayerAnimationGraph>,

    mut anim_query: Query<
        (
            Entity,
            &mut AnimationPlayer,
            &mut PlayerAnimState,
            &mut PlayerPowerTimer,
        ),
        With<PlayerAnimationTarget>,
    >,
) {
    for (
        entity,
        mut anim_player,
        mut anim_state,
        mut power_timer,
    ) in &mut anim_query
    {
        power_timer.0.tick(time.delta());

        if !power_timer.0.is_finished() {
            continue;
        }

        anim_player.stop_all();
        anim_player
            .play(anim_graph.idle)
            .repeat();

        *anim_state = PlayerAnimState::Idle;

        commands
            .entity(entity)
            .remove::<PlayerPowerTimer>();
    }
}
fn debug_print_player_position_on_f(
    keyboard: Res<ButtonInput<KeyCode>>,
    player_query: Query<&Transform, With<Player>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyF) {
        return;
    }

    let Ok(player_tf) = player_query.single() else {
        warn!("Player not found");
        return;
    };

    let root_pos = player_tf.translation;

    // เอาไว้ copy ไปวาง collider/พื้น/กล่องต่อได้เลย
    info!(
        "Transform::from_xyz({:.3}, {:.3}, {:.3})",
        root_pos.x, root_pos.y, root_pos.z
    );
}
const QUICKSAND_DRAIN_PER_SECOND: i32 = 50;

fn drain_player_in_quicksand(
    mut commands: Commands,
    time: Res<Time>,
    anim_graph: Res<PlayerAnimationGraph>,

    // ✅ แก้ตรงนี้: เอา & ออก
    asset_server: Res<AssetServer>,
    camera_query: Query<Entity, With<MainCamera>>,

    mut player_query: Query<
        (Entity, &GlobalTransform, &mut Health, &mut LinearVelocity),
        With<Player>,
    >,
    quicksand_query: Query<(&CollidingEntities, &GlobalTransform), With<Quicksand>>,
    mut drain_timer_query: Query<&mut QuicksandDrainTimer, With<Player>>,
    hurt_timer_query: Query<&mut QuicksandHurtTimer, With<Player>>,
    mut anim_query: Query<
        (&mut AnimationPlayer, &mut PlayerAnimState),
        With<PlayerAnimationTarget>,
    >,
    dialog_query: Query<(), With<GuardianDialogUI>>,
) {
    if !dialog_query.is_empty() {
        return;
    }

    let Ok((player_entity, player_gt, mut health, mut velocity)) =
        player_query.single_mut()
    else {
        return;
    };

    if health.current <= 0 {
        return;
    }

    let player_pos = player_gt.translation();

    let mut in_quicksand = false;
    for (colliding_entities, quicksand_gt) in &quicksand_query {
        if !colliding_entities.contains(&player_entity) {
            continue;
        }
        if player_pos.y <= quicksand_gt.translation().y + 1.2 {
            in_quicksand = true;
            break;
        }
    }

    if !in_quicksand {
        if drain_timer_query.get(player_entity).is_ok() {
            commands
                .entity(player_entity)
                .remove::<QuicksandDrainTimer>();
        }
        return;
    }

    let Ok(mut drain_timer) = drain_timer_query.get_mut(player_entity) else {
        commands.entity(player_entity).insert(QuicksandDrainTimer(
            Timer::from_seconds(0.2, TimerMode::Repeating),
        ));
        return;
    };

    drain_timer.0.tick(time.delta());

    if !drain_timer.0.just_finished() {
        return;
    }

    // ลดพลัง
    health.current = (health.current - QUICKSAND_DRAIN_PER_SECOND).clamp(0, health.max);

    // Spawn ตัวเลขลอยขึ้น
    spawn_floating_damage_text(
        &mut commands,
        QUICKSAND_DRAIN_PER_SECOND,
        player_pos + Vec3::new(0.0, 2.0, 0.0),
        FloatingDamageKind::PlayerHit,
    );

    // ===== เล่น Animation Hurt + สั่นกล้อง + เสียง =====
    let Ok((_anim_player, anim_state)) = anim_query.single_mut() else {
        return;
    };

    // ป้องกันการเล่น Hurt ซ้ำถ้ายังอยู่ในช่วง cooldown หรือตายแล้ว
    if *anim_state == PlayerAnimState::Dead
        || hurt_timer_query.get(player_entity).is_ok()
    {
        return;
    }

    // หยุดการเคลื่อนไหวระหว่างเล่นท่าเจ็บ
    velocity.x = 0.0;
    velocity.z = 0.0;

    // เรียก helper — ผ่าน & เข้าไป
    play_player_hurt_animation(
        &mut commands,
        player_entity,
        &anim_graph,
        &mut anim_query,
        &camera_query,
        &asset_server,
    );

    // ใส่ Cooldown กัน Hurt ถี่เกินไป
    commands.entity(player_entity).insert(QuicksandHurtTimer(
        Timer::from_seconds(0.2, TimerMode::Once),
    ));
}
fn update_quicksand_hurt_timer(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut QuicksandHurtTimer)>,
) {
    for (entity, mut timer) in &mut query {
        timer.0.tick(time.delta());
        if timer.0.is_finished() {
            commands.entity(entity).remove::<QuicksandHurtTimer>();
        }
    }
}
const PLAYER_CHASE_SPEED: f32 = 10.0;        // ต้องเร็วกว่า knockback ศัตรู (คริต = 8.0)
const PLAYER_CHASE_STOP_DISTANCE: f32 = 1.0;  // ถึงระยะตบแล้วเบรก
const PLAYER_CHASE_WINDOW: f32 = 0.5;         // เวลาไล่ตามต่อการตบ 1 ครั้ง

fn player_chase_enemy(
    mut commands: Commands,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut player_query: Query<
        (
            Entity,
            &mut LinearVelocity,
            &mut Transform,
            &mut PlayerChaseTarget,
            Option<&PlayerDashMove>,
        ),
        With<Player>,
    >,
    target_query: Query<(&GlobalTransform, &Health), With<CombatTarget>>,
) {
    let Ok((player_entity, mut velocity, mut transform, mut chase, dash_move)) =
        player_query.single_mut()
    else { return };

    chase.timer.tick(time.delta());

    // 1) เป้าหมายหาย/ตาย/หมดเวลา → เลิกตาม
    let Ok((target_gt, target_health)) = target_query.get(chase.target) else {
        commands.entity(player_entity).remove::<PlayerChaseTarget>();
        return;
    };
    if chase.timer.is_finished() || target_health.current <= 0 {
        commands.entity(player_entity).remove::<PlayerChaseTarget>();
        return;
    }

    // 2) ผู้เล่นกดเดินเอง → เคารพผู้เล่น จบการตามทันที
    let mut manual_input = Vec2::ZERO;
    if keyboard.pressed(KeyCode::KeyW) { manual_input.y += 1.0; }
    if keyboard.pressed(KeyCode::KeyS) { manual_input.y -= 1.0; }
    if keyboard.pressed(KeyCode::KeyA) { manual_input.x -= 1.0; }
    if keyboard.pressed(KeyCode::KeyD) { manual_input.x += 1.0; }
    if let Some(gamepad) = gamepads.iter().next() {
        let stick = apply_gamepad_deadzone(gamepad.left_stick(), GAMEPAD_DEADZONE);
        manual_input += if stick.length_squared() > 0.0 { stick } else { gamepad.dpad() };
    }
    if manual_input.length_squared() > 0.0001 {
        commands.entity(player_entity).remove::<PlayerChaseTarget>();
        return;
    }

    // 3) กำลัง dash อยู่ → ไม่ยุ่งกับความเร็ว dash
    if dash_move.is_some() { return; }

    let to_target = target_gt.translation() + Vec3::Y * 0.4 - transform.translation;
    let flat = Vec3::new(to_target.x, 0.0, to_target.z);
    let distance = flat.length();

    // หันหน้าหาศัตรูเสมอ (เหมือนเดินในโค้ดเดิมของนาย)
    if flat.length_squared() > 0.0001 {
        transform.rotation = Quat::from_rotation_y(flat.x.atan2(flat.z));
    }

    // 4) ถึงระยะตบ → เบรก / ยังไม่ถึง → ไล่ตาม
    if distance <= PLAYER_CHASE_STOP_DISTANCE {
        velocity.x = 0.0;
        velocity.z = 0.0;
    } else {
        let direction = flat / distance;
        velocity.x = direction.x * PLAYER_CHASE_SPEED;
        velocity.z = direction.z * PLAYER_CHASE_SPEED;
    }

    // 5) ศัตรูลอยขึ้นจากคริต → บินตามขึ้นไปด้วย (DBZ!)
    if to_target.y > 0.6 {
        velocity.y = (to_target.y * 3.0).clamp(0.0, 8.0);
    }
}