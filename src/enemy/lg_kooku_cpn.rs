use bevy::prelude::*;

#[derive(Resource)]
pub struct EnemyKookuAnimationGraph {
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
    pub chase: AnimationNodeIndex,
    pub attack: AnimationNodeIndex,
    pub hurt: AnimationNodeIndex,
    pub dead: AnimationNodeIndex,
}

#[derive(Component)]
pub struct EnemyKookuAnimationTarget {
    pub root: Entity,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKookuAnimState {
    Idle,
    Chase,
    Attack,
    Hurt,
    Dead,
}

#[derive(Component)]
pub struct KookuPunchHitbox {
    pub owner: Entity,
    pub has_hit: bool,
    pub lifetime: Timer,
}

#[derive(Component)]
pub struct KookuAttackTimer(pub Timer);

#[derive(Resource, Default)]
pub struct KookuHasSpawned(pub bool);

#[derive(Component)]
pub struct KookuHuntSoundPlayed;

#[derive(Component)]
pub struct KookuDeathEffectSpawned;

#[derive(Component)]
pub struct KookuTemporaryLifetime(pub Timer);

#[derive(Component, Debug)]
pub struct EnemyKooku;