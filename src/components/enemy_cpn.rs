use bevy::prelude::*;

#[derive(Component)]
pub struct DefeatParticle {
    pub velocity: Vec3,

    // ตอนนี้ลูกกลมอยู่ช่วงไหน
    pub state: DefeatParticleState,

    // เวลาที่ให้ลอยขึ้นก่อนเริ่มวิ่งหา Player
    pub state_timer: Timer,

    // กันลูกกลมค้าง หากหา Player ไม่เจอ
    pub lifetime: Timer,
}

#[derive(Component, Debug)]
pub struct Enemy;

#[derive(Component, Debug, Default, Clone, Copy)]
pub enum EnemyState {
    #[default]
    Idle,
    Chase,
    Attack,
    Hurt,
    Dead,
    Patrol,
}

#[derive(Component)]
pub struct EnemyStateTimer(pub Timer);

#[derive(Component, Debug)]
pub struct EnemyInvestigateDirection {
    pub direction: Vec3,
    pub timer: Timer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefeatParticleState {
    Rising,
    ChasingPlayer,
}

#[derive(Component)]
pub struct PassivePatrol {
    pub direction: Vec3,
    pub timer: Timer,
    pub center: Vec3,
    pub radius: f32,
}

#[derive(Component)]
pub struct Provoked;

#[derive(Component)]
pub struct CriticalKnockback {
    pub timer: Timer,
    pub ground_y: f32,
}

#[derive(Component)]
pub struct Cage;

#[derive(Component)]
pub struct CageDissolve(pub Timer);