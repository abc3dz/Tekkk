use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};
use bevy::mesh::morph::MorphWeights;

use crate::cel_shader::ApplyToonMaterial;
use crate::components::*;

const ICHUEN_SMILE: f32 = 0.8;
// const ICHUEN_BODY_Y: f32 = 1.0;
const ICHUEN_GLTF: &str = "friends/IchuenM2M.glb";
const ICHUEN_IDLE_INDEX: usize = 0;

/// ตำแหน่งใน Volcano (ในกรง)
const ICHUEN_VOLCANO_POS: Vec3 = Vec3::new(-0.104, 6.5, -27.610);
/// ตำแหน่งที่ Hub หลังถูกช่วย
const ICHUEN_HUB_POS: Vec3 = Vec3::new(3.0, 2.0, 0.0);

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IchuenHome {
    #[default]
    Volcano,
    Hub,
}

#[derive(Component, Debug)]
pub struct FriendIchuenTurntable;

#[allow(dead_code)]
#[derive(Component)]
pub struct IchuenAnimationTarget {
    pub root: Entity,
}

#[derive(Resource)]
pub struct IchuenAnimations {
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
}

pub struct IchuenTurntablePlugin;

impl Plugin for IchuenTurntablePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<IchuenHome>()
            .add_systems(
                OnEnter(GameScene::Volcano),
                spawn_ichuen_in_volcano.run_if(resource_equals(IchuenHome::Volcano)),
            )
            .add_systems(Startup, setup_ichuen_animation_graph)
            .add_systems(OnEnter(GameScene::Hub), spawn_ichuen_in_hub)
            .add_systems(
                Update,
                (
                    setup_ichuen_animation_player,
                    setup_ichuen_smile,
                    rescue_ichuen_on_touch,
                ),
            );
    }
}

fn setup_ichuen_animation_graph(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut graph = AnimationGraph::new();
    let idle = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(ICHUEN_IDLE_INDEX).from_asset(ICHUEN_GLTF),
        ),
        1.0,
        graph.root,
    );
    commands.insert_resource(IchuenAnimations {
        graph: graphs.add(graph),
        idle,
    });
}

// ---------- SPAWN ----------

fn spawn_ichuen_in_volcano(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<IchuenHome>,
) {
    if *home != IchuenHome::Volcano {
        return;
    }
    spawn_ichuen(
        &mut commands,
        &asset_server,
        ICHUEN_VOLCANO_POS,
        GameScene::Volcano,
    );
}

fn spawn_ichuen_in_hub(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<IchuenHome>,
) {
    if *home != IchuenHome::Hub {
        return;
    }
    spawn_ichuen(&mut commands, &asset_server, ICHUEN_HUB_POS, GameScene::Hub);
}

fn spawn_ichuen(
    commands: &mut Commands,
    asset_server: &AssetServer,
    pos: Vec3,
    scene: GameScene,
) -> Entity {
    let ichuen_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(ICHUEN_GLTF));
    commands
        .spawn((
            RigidBody::Dynamic,
            Collider::capsule(0.45, 1.0),
            LockedAxes::ROTATION_LOCKED,
            LinearVelocity::ZERO,
            Transform::from_translation(pos),
            Visibility::default(),
            DespawnOnExit(scene),
            FriendIchuenTurntable,
            Name::new("FriendIchuenTurntable"),
        ))
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(ichuen_scene),
                Transform::from_xyz(0.0, -0.9, 0.0),
                ApplyToonMaterial,
                AnimationPlayer::default(),
            ));
        })
        .id()
}

// ---------- RESCUE: ชน Player แล้วย้ายไป Hub ----------

const ICHUEN_TOUCH_RADIUS: f32 = 1.0;

fn rescue_ichuen_on_touch(
    mut commands: Commands,
    ichuen_query: Query<(Entity, &Transform), With<FriendIchuenTurntable>>,
    player_query: Query<&Transform, With<Player>>,
    cage_query: Query<Entity, With<Cage>>,
    mut home: ResMut<IchuenHome>,
    loc: Res<Localization>,
) {
    if *home == IchuenHome::Hub {
        return;
    }
    let Ok(player_tf) = player_query.single() else {
        return;
    };
    for (ichuen_entity, ichuen_tf) in ichuen_query.iter() {
        let dist = player_tf.translation.distance(ichuen_tf.translation);
        if dist < ICHUEN_TOUCH_RADIUS {
            *home = IchuenHome::Hub;
            commands.entity(ichuen_entity).despawn();
            for cage in cage_query.iter() {
                commands.entity(cage).despawn();
            }
            info!("Ichuen rescued → Hub");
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
                DespawnOnExit(GameScene::Volcano),
            ));
            break;
        }
    }
}

// ---------- ANIMATION / MORPH ----------

fn setup_ichuen_animation_player(
    mut commands: Commands,
    anims: Res<IchuenAnimations>,
    mut animation_players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    child_of_query: Query<&ChildOf>,
    ichuen_query: Query<(), With<FriendIchuenTurntable>>,
) {
    for (anim_entity, mut player) in &mut animation_players {
        let Some(ichuen_root) = find_root_with(anim_entity, &child_of_query, &ichuen_query) else {
            continue;
        };
        commands.entity(anim_entity).insert((
            AnimationGraphHandle(anims.graph.clone()),
            IchuenAnimationTarget { root: ichuen_root },
        ));
        player.stop_all();
        player.play(anims.idle).repeat();
    }
}

fn setup_ichuen_smile(
    meshes: Res<Assets<Mesh>>,
    mut morph_query: Query<(Entity, &mut MorphWeights), Added<MorphWeights>>,
    child_of_query: Query<&ChildOf>,
    ichuen_query: Query<(), With<FriendIchuenTurntable>>,
) {
    for (entity, mut weights) in &mut morph_query {
        if find_root_with(entity, &child_of_query, &ichuen_query).is_none() {
            continue;
        }
        let Some(handle) = weights.first_mesh().cloned() else { continue };
        let Some(names) = meshes.get(&handle).and_then(|m| m.morph_target_names()) else {
            continue;
        };
        for (i, name) in names.iter().enumerate() {
            if name == "MouthSmile.L" || name == "MouthSmile.R" {
                weights.weights_mut()[i] = ICHUEN_SMILE;
            }
        }
    }
}

/// เดินขึ้นตาม ChildOf หา root ที่มี marker ใดๆ (ใช้ทั้ง Ichuen และ Player)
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