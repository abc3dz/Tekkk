use avian3d::prelude::*;
use bevy::{gltf::GltfAssetLabel, prelude::*};
use bevy::mesh::morph::MorphWeights;

use crate::cel_shader::ApplyToonMaterial;
use crate::components::{Cage, GameScene, Player}; // ⚠️ ปรับ path ของ Player/Cage ตามโปรเจกต์
use crate::biomes::cage::*;

const MNO_SMILE: f32 = 0.8;
const MNO_BODY_Y: f32 = 0.95;
const MNO_GLTF: &str = "friends/PlayerMno.glb";
const MNO_IDLE_INDEX: usize = 0;

/// ตำแหน่งในทะเลทราย (ในกรง)
const MNO_DESERT_POS: Vec3 = Vec3::new(-20.1, MNO_BODY_Y, -50.0);
/// ตำแหน่งที่ Hub หลังถูกช่วย ⚠️ ปรับตามฉากจริง
const MNO_HUB_POS: Vec3 = Vec3::new(3.0, MNO_BODY_Y, 2.0);

/// สถานะถาวร: Mno สังกัดฉากไหน
/// เป็น Resource → รอดข้ามการเปลี่ยนฉาก (Entity โดน despawn แต่ค่านี้ยังอยู่)
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MnoHome {
    #[default]
    Desert, // ยังไม่ถูกช่วย → อยู่ในกรงที่ Desert
    Hub, // ถูกช่วยแล้ว → อยู่ Hub ตลอด ไม่กลับมา Desert อีก
}

#[derive(Component, Debug)]
pub struct FriendMnoBass;
#[allow(dead_code)]
#[derive(Component)]
pub struct MnoAnimationTarget {
    pub root: Entity,
}

#[derive(Resource)]
pub struct MnoAnimations {
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
}

pub struct MnoBassPlugin;

impl Plugin for MnoBassPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MnoHome>()
            //.add_systems(OnEnter(GameScene::Desert), spawn_desert_cage)
            .add_systems(OnEnter(GameScene::Desert),(spawn_mno_in_desert, spawn_desert_cage).run_if(resource_equals(MnoHome::Desert)),)
            .add_systems(Startup, setup_mno_animation_graph)
            // spawn ตามสถานะ — แต่ละระบบเช็คเองว่าตัวเองควรเกิดไหม
            //.add_systems(OnEnter(GameScene::Desert), spawn_mno_in_desert)
            .add_systems(OnEnter(GameScene::Hub), spawn_mno_in_hub)
            .add_systems(
                Update,
                (
                    setup_mno_animation_player,
                    setup_mno_smile,
                    rescue_mno_on_touch, // 👈 ตัวใหม่
                ),
            );
    }
}

fn setup_mno_animation_graph(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut graph = AnimationGraph::new();
    let idle = graph.add_clip(
        asset_server.load(GltfAssetLabel::Animation(MNO_IDLE_INDEX).from_asset(MNO_GLTF)),
        1.0,
        graph.root,
    );
    commands.insert_resource(MnoAnimations {
        graph: graphs.add(graph),
        idle,
    });
}

// ---------- SPAWN ----------

fn spawn_mno_in_desert(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<MnoHome>,
) {
    // ถูกช่วยไปแล้ว → ไม่เกิดที่ Desert อีก (กรงก็เช่นกัน ดูข้อ 2)
    if *home != MnoHome::Desert {
        return;
    }
    spawn_mno(&mut commands, &asset_server, MNO_DESERT_POS, GameScene::Desert);
}

fn spawn_mno_in_hub(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    home: Res<MnoHome>,
) {
    if *home != MnoHome::Hub {
        return;
    }
    spawn_mno(&mut commands, &asset_server, MNO_HUB_POS, GameScene::Hub);
}

/// ตัว spawn กลาง — สำคัญตรง `DespawnOnExit(scene)` ต้องเป็นฉากที่ตัวเองเกิด
fn spawn_mno(
    commands: &mut Commands,
    asset_server: &AssetServer,
    pos: Vec3,
    scene: GameScene,
) -> Entity {
    let mno_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(MNO_GLTF));

    commands
        .spawn((
            RigidBody::Dynamic,
            Collider::capsule(0.45, 1.0),
            LockedAxes::ROTATION_LOCKED,
            LinearVelocity::ZERO,
            Transform::from_translation(pos),
            Visibility::default(),
            DespawnOnExit(scene), // 👈 ตามฉากที่เกิด ไม่ใช่ Desert ตายตัว
            FriendMnoBass,
            Name::new("FriendMnoBass"),
        ))
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(mno_scene),
                Transform::from_xyz(0.0, -MNO_BODY_Y, 0.0),
                ApplyToonMaterial,
                AnimationPlayer::default(),
            ));
        })
        .id()
}

// ---------- RESCUE: ชน Player แล้วย้ายไป Hub ----------

const MNO_TOUCH_RADIUS: f32 = 1.0; // ปรับระยะตามฟีลเกม

fn rescue_mno_on_touch(
    mut commands: Commands,
    mno_query: Query<(Entity, &Transform), With<FriendMnoBass>>,
    player_query: Query<&Transform, With<Player>>,
    cage_query: Query<Entity, With<Cage>>,
    mut home: ResMut<MnoHome>,
) {
    if *home == MnoHome::Hub {
        return;
    }

    let Ok(player_tf) = player_query.single() else {
        return;
    };

    for (mno_entity, mno_tf) in mno_query.iter() {
        let dist = player_tf.translation.distance(mno_tf.translation);

        if dist < MNO_TOUCH_RADIUS {
            // 1) จำสถานะถาวร
            *home = MnoHome::Hub;

            // 2) ลบ Mno ออกจาก Desert
            commands.entity(mno_entity).despawn();

            // 3) ลบกรงด้วย
            for cage in cage_query.iter() {
                commands.entity(cage).despawn();
            }

            info!("Mno rescued → Hub");
            break;
        }
    }
}

// ---------- ANIMATION / MORPH ----------

fn setup_mno_animation_player(
    mut commands: Commands,
    anims: Res<MnoAnimations>,
    mut animation_players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    child_of_query: Query<&ChildOf>,
    mno_query: Query<(), With<FriendMnoBass>>,
) {
    for (anim_entity, mut player) in &mut animation_players {
        let Some(mno_root) = find_root_with(anim_entity, &child_of_query, &mno_query) else {
            continue;
        };
        commands.entity(anim_entity).insert((
            AnimationGraphHandle(anims.graph.clone()),
            MnoAnimationTarget { root: mno_root },
        ));
        player.stop_all();
        player.play(anims.idle).repeat();
    }
}

fn setup_mno_smile(
    meshes: Res<Assets<Mesh>>,
    mut morph_query: Query<(Entity, &mut MorphWeights), Added<MorphWeights>>,
    child_of_query: Query<&ChildOf>,
    mno_query: Query<(), With<FriendMnoBass>>,
) {
    for (entity, mut weights) in &mut morph_query {
        if find_root_with(entity, &child_of_query, &mno_query).is_none() {
            continue;
        }
        let Some(handle) = weights.first_mesh().cloned() else { continue };
        let Some(names) = meshes.get(&handle).and_then(|m| m.morph_target_names()) else {
            continue;
        };
        for (i, name) in names.iter().enumerate() {
            if name == "MouthSmile.L" || name == "MouthSmile.R" {
                weights.weights_mut()[i] = MNO_SMILE;
            }
        }
    }
}

/// เดินขึ้นตาม ChildOf หา root ที่มี marker ใดๆ (ใช้ทั้ง Mno และ Player)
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