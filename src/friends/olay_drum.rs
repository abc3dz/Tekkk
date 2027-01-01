use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};
use bevy::mesh::morph::MorphWeights;
use crate::cel_shader::ApplyToonMaterial;
use crate::components::*;

const OLAY_SMILE: f32 = 0.8;
const OLAY_BODY_Y: f32 = 34.5;
const OLAY_GLTF: &str = "friends/PlayerOlay.glb";
const OLAY_IDLE_INDEX: usize = 0;

/// ตำแหน่งใน Floating (ในกรง)
const OLAY_FLOATING_POS: Vec3 = Vec3::new(65.5, OLAY_BODY_Y, -24.0);

/// ตำแหน่งที่ Hub หลังถูกช่วย
const OLAY_HUB_POS: Vec3 = Vec3::new(-3.0, 1.0, 2.0);

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OlayHome {
    #[default]
    Floating,
    Hub,
}

#[derive(Component, Debug)]
pub struct FriendOlayDrum;
#[allow(dead_code)]
#[derive(Component)]
pub struct OlayAnimationTarget {
    pub root: Entity,
}

#[derive(Resource)]
pub struct OlayAnimations {
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
}

pub struct OlayDrumPlugin;

impl Plugin for OlayDrumPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OlayHome>()
            .add_systems(OnEnter(GameScene::FloatingIsland),spawn_olay_in_floating.run_if(resource_equals(OlayHome::Floating)),)
            .add_systems(Startup, setup_olay_animation_graph)
            .add_systems(OnEnter(GameScene::Hub), spawn_olay_in_hub)
            .add_systems(Update,(setup_olay_animation_player,setup_olay_smile,rescue_olay_on_touch,),);
    }
}

fn setup_olay_animation_graph(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut graph = AnimationGraph::new();

    let idle = graph.add_clip(
        asset_server.load(
            GltfAssetLabel::Animation(OLAY_IDLE_INDEX)
                .from_asset(OLAY_GLTF),
        ),
        1.0,
        graph.root,
    );

    commands.insert_resource(OlayAnimations {
        graph: graphs.add(graph),
        idle,
    });
}

// ---------- SPAWN ----------

fn spawn_olay_in_floating(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<OlayHome>,
) {
    if *home != OlayHome::Floating {
        return;
    }

    spawn_olay(
        &mut commands,
        &asset_server,
        OLAY_FLOATING_POS,
        GameScene::FloatingIsland,
    );
}

fn spawn_olay_in_hub(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<OlayHome>,
) {
    if *home != OlayHome::Hub {
        return;
    }

    spawn_olay(
        &mut commands,
        &asset_server,
        OLAY_HUB_POS,
        GameScene::Hub,
    );
}

fn spawn_olay(
    commands: &mut Commands,
    asset_server: &AssetServer,
    pos: Vec3,
    scene: GameScene,
) -> Entity {
    let olay_scene =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(OLAY_GLTF));

    commands
        .spawn((
            RigidBody::Dynamic,
            Collider::capsule(0.45, 1.0),
            LockedAxes::ROTATION_LOCKED,
            LinearVelocity::ZERO,
            Transform::from_translation(pos),
            Visibility::default(),
            DespawnOnExit(scene),
            FriendOlayDrum,
            Name::new("FriendOlayDrum"),
        ))
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(olay_scene),
                Transform::from_xyz(0.0, -0.9, 0.0),
                ApplyToonMaterial,
                AnimationPlayer::default(),
            ));
        })
        .id()
}

// ---------- RESCUE: ชน Player แล้วย้ายไป Hub ----------

const OLAY_TOUCH_RADIUS: f32 = 1.0;

fn rescue_olay_on_touch(
    mut commands: Commands,
    olay_query: Query<(Entity, &Transform), With<FriendOlayDrum>>,
    player_query: Query<&Transform, With<Player>>,
    cage_query: Query<Entity, With<Cage>>,
    mut home: ResMut<OlayHome>,
    loc: Res<Localization>,
    
) {
    if *home == OlayHome::Hub {
        return;
    }

    let Ok(player_tf) = player_query.single() else {
        return;
    };

    for (olay_entity, olay_tf) in olay_query.iter() {
        let dist = player_tf.translation.distance(olay_tf.translation);

        if dist < OLAY_TOUCH_RADIUS {
            *home = OlayHome::Hub;

            commands.entity(olay_entity).despawn();

            for cage in cage_query.iter() {
                commands.entity(cage).despawn();
            }

            info!("Olay rescued → Hub");
            //txt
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
                DespawnOnExit(GameScene::FloatingIsland),
            ));
            break;
        }
    }
    
}

// ---------- ANIMATION / MORPH ----------

fn setup_olay_animation_player(
    mut commands: Commands,
    anims: Res<OlayAnimations>,
    mut animation_players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    child_of_query: Query<&ChildOf>,
    olay_query: Query<(), With<FriendOlayDrum>>,
) {
    for (anim_entity, mut player) in &mut animation_players {
        let Some(olay_root) = find_root_with(anim_entity, &child_of_query, &olay_query) else {
            continue;
        };
        commands.entity(anim_entity).insert((
            AnimationGraphHandle(anims.graph.clone()),
            OlayAnimationTarget { root: olay_root },
        ));
        player.stop_all();
        player.play(anims.idle).repeat();
    }
}

fn setup_olay_smile(
    meshes: Res<Assets<Mesh>>,
    mut morph_query: Query<(Entity, &mut MorphWeights), Added<MorphWeights>>,
    child_of_query: Query<&ChildOf>,
    olay_query: Query<(), With<FriendOlayDrum>>,
) {
    for (entity, mut weights) in &mut morph_query {
        if find_root_with(entity, &child_of_query, &olay_query).is_none() {
            continue;
        }
        let Some(handle) = weights.first_mesh().cloned() else { continue };
        let Some(names) = meshes.get(&handle).and_then(|m| m.morph_target_names()) else {
            continue;
        };
        for (i, name) in names.iter().enumerate() {
            if name == "MouthSmile.L" || name == "MouthSmile.R" {
                weights.weights_mut()[i] = OLAY_SMILE;
            }
        }
    }
}

/// เดินขึ้นตาม ChildOf หา root ที่มี marker ใดๆ (ใช้ทั้ง Olay และ Player)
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