use bevy::prelude::*;

#[derive(Resource)]
pub struct EnemyMqtQueenAnimationGraph {
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
    pub chase: AnimationNodeIndex,
    pub attack: AnimationNodeIndex,
    pub hurt: AnimationNodeIndex,
    pub dead: AnimationNodeIndex,
}

#[derive(Component)]
pub struct EnemyMqtQueenAnimationTarget {
    pub root: Entity,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyMqtQueenAnimState {
    Idle,
    Chase,
    Attack,
    Hurt,
    Dead,
}

#[derive(Component)]
pub struct MqtQueenPunchHitbox {
    pub owner: Entity,
    pub has_hit: bool,
    pub lifetime: Timer,
}

#[derive(Component)]
pub struct MqtQueenAttackTimer(pub Timer);

#[derive(Resource, Default)]
pub struct MqtQueenHasSpawned(pub bool);

#[derive(Component)]
pub struct MqtQueenHuntSoundPlayed;

#[derive(Component)]
pub struct MqtQueenDeathEffectSpawned;

#[derive(Component)]
pub struct MqtQueenTemporaryLifetime(pub Timer);

#[derive(Component, Debug)]
pub struct EnemyMqtQueen;
