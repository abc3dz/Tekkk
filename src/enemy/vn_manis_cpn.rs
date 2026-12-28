use bevy::prelude::*;

#[derive(Resource)]
pub struct EnemyManisAnimationGraph {
    pub graph: Handle<AnimationGraph>,
    pub idle: AnimationNodeIndex,
    pub chase: AnimationNodeIndex,
    pub attack: AnimationNodeIndex,
    pub hurt: AnimationNodeIndex,
    pub dead: AnimationNodeIndex,
}

#[derive(Component)]
pub struct EnemyManisAnimationTarget {
    pub root: Entity,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyManisAnimState {
    Idle,
    Chase,
    Attack,
    Hurt,
    Dead,
}

#[derive(Component)]
pub struct ManisPunchHitbox {
    pub owner: Entity,
    pub has_hit: bool,
    pub lifetime: Timer,
}

#[derive(Component)]
pub struct ManisAttackTimer(pub Timer);

#[derive(Resource)]
pub struct ManisRespawnTimer(pub Timer);

#[derive(Component)]
pub struct ManisPatrol {
    pub direction: Vec3,
    pub timer: Timer,
    pub center: Vec3,
    pub radius: f32,
}

#[derive(Resource, Default, Debug)]
pub struct ManisSpawnedCount(pub u32);

#[derive(Resource, Default)]
pub struct ManisDefeatedCount(pub u32);

pub const MANIS_DEFEAT_GOAL: u32 = 5;

#[derive(Resource)]
pub struct ManisGroupAggro {
    pub active: bool,
    pub timer: Timer,
}

impl Default for ManisGroupAggro {
    fn default() -> Self {
        Self {
            active: false,
            timer: Timer::from_seconds(0.0, TimerMode::Once),
        }
    }
}

impl ManisGroupAggro {
    pub fn trigger(&mut self, duration: f32) {
        self.active = true;
        self.timer = Timer::from_seconds(duration, TimerMode::Once);
    }

    pub fn tick(&mut self, delta: std::time::Duration) {
        if !self.active {
            return;
        }
        self.timer.tick(delta);
        if self.timer.is_finished() {
            self.active = false;
        }
    }
}