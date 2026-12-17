use avian3d::prelude::*;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PresentMode, WindowMode};

mod camera;
mod components;
mod player;
mod world;
use crate::components::*;
//mod fps;
mod biomes;
mod cel_shader;
mod element_drop;
mod element_ui;
mod enemy;
mod exit_dialog;
mod friends;
mod musical;
mod npc;
mod pause_menu;
mod save_load;
mod scene_background;
mod settings;
mod warp_portal;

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
            //PhysicsDebugPlugin,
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
        .add_plugins(scene_background::SceneBackgroundPlugin)
        .add_plugins(exit_dialog::ExitDialogPlugin)
        .add_systems(PreStartup, load_fonts)
        .run();
}
