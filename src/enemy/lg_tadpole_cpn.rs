use bevy::prelude::*;

#[derive(Resource)]
pub struct EnemyTadpoleAnimationGraph {
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
    pub chase: AnimationNodeIndex,
    pub attack: AnimationNodeIndex,
    pub hurt: AnimationNodeIndex,
    pub dead: AnimationNodeIndex,
}

#[derive(Component)]
pub struct EnemyTadpoleAnimationTarget {
    pub root: Entity,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyTadpoleAnimState {
    Idle,
    Chase,
    Attack,
    Hurt,
    Dead,
}

#[derive(Component)]
pub struct TadpolePunchHitbox {
    pub owner: Entity,
    pub has_hit: bool,
    pub lifetime: Timer,
}

#[derive(Component)]
pub struct TadpoleAttackTimer(pub Timer);

#[derive(Resource)]
pub struct TadpoleRespawnTimer(pub Timer);

pub const TADPOLE_SPAWN_LIMIT: u32 = 7;

#[derive(Resource, Default, Debug)]
pub struct TadpoleSpawnedCount(pub u32);