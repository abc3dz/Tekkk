use bevy::window::{MonitorSelection, PresentMode, WindowMode};
use bevy::prelude::*;
use avian3d::prelude::*;

mod player;
mod camera;
mod world;
mod components;
use crate::components::*;
//mod fps;
mod biomes;
mod npc;
mod element_drop;
mod element_ui;
mod enemy;
mod warp_portal;
mod cel_shader;
mod pause_menu;
mod save_load;
mod settings;
mod musical;
mod friends;
mod exit_dialog;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Tekkk".into(),
                    present_mode: PresentMode::AutoVsync,
                    //mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                    ..default()
                }),
                ..default()
            }),
            PhysicsPlugins::default(),
            PhysicsDebugPlugin,
            cel_shader::CelShaderPlugin,
        ))
        .add_plugins((
            world::WorldPlugin,
            player::PlayerPlugin,
            camera::CameraPlugin,
            //fps::FpsPlugin,
            element_ui::ElementUiPlugin,
            element_drop::ElementDropPlugin,
            pause_menu::PauseMenuPlugin,
            save_load::SaveLoadPlugin,
            settings::SettingsPlugin,
            
        ))
        .add_plugins(exit_dialog::ExitDialogPlugin)
        .add_systems(PreStartup, load_fonts)
        .run();
}
