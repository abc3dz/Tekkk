use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Component)]
pub struct CurrentScene;

#[derive(Component)]
pub struct LoadingUI;

#[derive(Component)]
pub struct WarpToDesert;

#[derive(Component)]
pub struct WarpToHub;

#[derive(Component)]
pub struct WarpToFloatingIsland;

#[derive(Component)]
pub struct WarpToLagoon;

#[derive(Component)]
pub struct WarpToVolcano;

#[derive(Component)]
pub struct HubOnly;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameScene {
    #[default]
    LoadingHub,
    Hub,
    LoadingDesert,
    Desert,
    LoadingFloatingIsland,
    FloatingIsland,
    LoadingLagoon,
    Lagoon,
    LoadingVolcano,
    Volcano,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum SaveScene {
    Hub,
    Desert,
    FloatingIsland,
    Lagoon,
    Volcano,
}

#[derive(Component)]
pub struct MusicAudio;

#[derive(Resource, Default)]
pub struct SceneSpawnPoint {
    pub position: Option<Vec3>,
}

#[derive(Component)]
pub struct FloatingWarpParticle {
    pub base_y: f32,
    pub phase: f32,
    pub speed: f32,
    pub amplitude: f32,
}

#[derive(Component)]
pub struct EaterEgg;

#[derive(Component)]
pub struct Boat;
#[derive(Component)]
pub struct LotusFlower;
#[derive(Component)]
pub struct LotusLeaf;
#[derive(Component)]
pub struct StructureRoof;
#[derive(Component)]
pub struct StructurePf;


#[derive(Component)]
pub struct MysticBackground;
#[derive(Component)]
pub struct BackgroundCamera;
