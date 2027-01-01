use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};
use bevy::mesh::morph::MorphWeights;

use crate::cel_shader::ApplyToonMaterial;
use crate::components::*;

const SPENG_SMILE: f32 = 0.8;
const SPENG_BODY_Y: f32 = 1.0;
const SPENG_GLTF: &str = "friends/SpengM2M.glb";
const SPENG_IDLE_INDEX: usize = 0;

/// ตำแหน่งใน Lagoon (ในกรง)
const SPENG_LAGOON_POS: Vec3 = Vec3::new(28.1, SPENG_BODY_Y, -146.7);
/// ตำแหน่งที่ Hub หลังถูกช่วย
const SPENG_HUB_POS: Vec3 = Vec3::new(-3.0, 2.0, 0.0);

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpengHome {
    #[default]
    Lagoon,
    Hub,
}

#[derive(Component, Debug)]
pub struct FriendSpengGuitar;

#[allow(dead_code)]
#[derive(Component)]
pub struct SpengAnimationTarget {
    pub root: Entity,
}

#[derive(Resource)]
pub struct SpengAnimations {
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
}

pub struct SpengGuitarPlugin;

impl Plugin for SpengGuitarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpengHome>()
            .add_systems(
                OnEnter(GameScene::Lagoon),
                spawn_speng_in_lagoon.run_if(resource_equals(SpengHome::Lagoon)),
            )
            .add_systems(Startup, setup_speng_animation_graph)
            .add_systems(OnEnter(GameScene::Hub), spawn_speng_in_hub)
            .add_systems(
                Update,
                (
                    setup_speng_animation_player,
                    setup_speng_smile,
                    rescue_speng_on_touch,
                ),
            );
    }
}

fn setup_speng_animation_graph(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut graph = AnimationGraph::new();
    let idle = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(SPENG_IDLE_INDEX).from_asset(SPENG_GLTF),
        ),
        1.0,
        graph.root,
    );
    commands.insert_resource(SpengAnimations {
        graph: graphs.add(graph),
        idle,
    });
}

// ---------- SPAWN ----------
fn spawn_speng_in_lagoon(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<SpengHome>,
) {
    if *home != SpengHome::Lagoon {
        return;
    }
    spawn_speng(
        &mut commands,
        &asset_server,
        SPENG_LAGOON_POS,
        GameScene::Lagoon,
    );
}

fn spawn_speng_in_hub(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<SpengHome>,
) {
    if *home != SpengHome::Hub {
        return;
    }
    spawn_speng(&mut commands, &asset_server, SPENG_HUB_POS, GameScene::Hub);
}

fn spawn_speng(
    commands: &mut Commands,
    asset_server: &AssetServer,
    pos: Vec3,
    scene: GameScene,
) -> Entity {
    let speng_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(SPENG_GLTF));
    commands
        .spawn((
            RigidBody::Dynamic,
            Collider::capsule(0.45, 1.0),
            LockedAxes::ROTATION_LOCKED,
            LinearVelocity::ZERO,
            Transform::from_translation(pos),
            Visibility::default(),
            DespawnOnExit(scene),
            FriendSpengGuitar,
            Name::new("FriendSpengGuitar"),
        ))
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(speng_scene),
                Transform::from_xyz(0.0, -0.9, 0.0),
                ApplyToonMaterial,
                AnimationPlayer::default(),
            ));
        })
        .id()
}

// ---------- RESCUE: ชน Player แล้วย้ายไป Hub ----------
const SPENG_TOUCH_RADIUS: f32 = 1.0;

fn rescue_speng_on_touch(
    mut commands: Commands,
    speng_query: Query<(Entity, &Transform), With<FriendSpengGuitar>>,
    player_query: Query<&Transform, With<Player>>,
    cage_query: Query<Entity, With<Cage>>,
    mut home: ResMut<SpengHome>,
    loc: Res<Localization>,
) {
    if *home == SpengHome::Hub {
        return;
    }
    let Ok(player_tf) = player_query.single() else {
        return;
    };
    for (speng_entity, speng_tf) in speng_query.iter() {
        let dist = player_tf.translation.distance(speng_tf.translation);
        if dist < SPENG_TOUCH_RADIUS {
            *home = SpengHome::Hub;
            commands.entity(speng_entity).despawn();
            for cage in cage_query.iter() {
                commands.entity(cage).despawn();
            }
            info!("Speng rescued → Hub");
            // txt
            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(12.0),
                    right: Val::Px(50.0),
                    ..default()
                },
                Text::new(loc.get("see_u")),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                CurrentScene,
                DespawnOnExit(GameScene::Lagoon),
            ));
            break;
        }
    }
}

// ---------- ANIMATION / MORPH ----------
fn setup_speng_animation_player(
    mut commands: Commands,
    anims: Res<SpengAnimations>,
    mut animation_players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    child_of_query: Query<&ChildOf>,
    speng_query: Query<(), With<FriendSpengGuitar>>,
) {
    for (anim_entity, mut player) in &mut animation_players {
        let Some(speng_root) = find_root_with(anim_entity, &child_of_query, &speng_query) else {
            continue;
        };
        commands.entity(anim_entity).insert((
            AnimationGraphHandle(anims.graph.clone()),
            SpengAnimationTarget { root: speng_root },
        ));
        player.stop_all();
        player.play(anims.idle).repeat();
    }
}

fn setup_speng_smile(
    meshes: Res<Assets<Mesh>>,
    mut morph_query: Query<(Entity, &mut MorphWeights), Added<MorphWeights>>,
    child_of_query: Query<&ChildOf>,
    speng_query: Query<(), With<FriendSpengGuitar>>,
) {
    for (entity, mut weights) in &mut morph_query {
        if find_root_with(entity, &child_of_query, &speng_query).is_none() {
            continue;
        }
        let Some(handle) = weights.first_mesh().cloned() else { continue };
        let Some(names) = meshes.get(&handle).and_then(|m| m.morph_target_names()) else {
            continue;
        };
        for (i, name) in names.iter().enumerate() {
            if name == "MouthSmile.L" || name == "MouthSmile.R" {
                weights.weights_mut()[i] = SPENG_SMILE;
            }
        }
    }
}

/// เดินขึ้นตาม ChildOf หา root ที่มี marker ใดๆ (ใช้ทั้ง Speng และ Player)
fn find_root_with<F: bevy::ecs::query::QueryFilter>(
    entity: Entity,
    child_of_query: &Query<&ChildOf>,
    root_query: &Query<(), F>,
) -> Option<Entity> {
    let mut current = entity;
    loop {
        if root_query.get(current).is_ok() {
            return Some(current);
        }
        let Ok(child_of) = child_of_query.get(current) else {
            return None;
        };
        current = child_of.parent();
    }
}