use bevy::prelude::*;
use avian3d::prelude::*;
use crate::components::*;
use crate::pause_menu::GameMode;

// ==========================================
// COMPONENTS
// ==========================================

#[derive(Component)]
pub struct ExitGameZone;

#[derive(Component)]
pub struct ExitDialogUI;

// ==========================================
// PLUGIN
// ==========================================

pub struct ExitDialogPlugin;

impl Plugin for ExitDialogPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            check_exit_zone_touch.run_if(in_state(GameMode::Playing)),
        );
    }
}

// ==========================================
// ระบบตรวจชน — ใช้ CollidingEntities เหมือน Quicksand
// ==========================================

fn check_exit_zone_touch(
    player_query: Query<Entity, With<Player>>,
    exit_zone_query: Query<&CollidingEntities, With<ExitGameZone>>,
    mut app_exit: MessageWriter<AppExit>,
) {
    let Ok(player_entity) = player_query.single() else {
        return;
    };

    for colliding in &exit_zone_query {
        if colliding.contains(&player_entity) {
            info!("Player touched exit zone — quitting game.");
            app_exit.write(AppExit::Success);
            return;
        }
    }
}