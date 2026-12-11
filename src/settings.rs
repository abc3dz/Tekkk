use bevy::prelude::*;

use crate::components::{MusicAudio, GameFonts, Localization, Language};
use crate::pause_menu::{GameMode, PauseMenuScreen, PauseMenuState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsItem {
    Resolution,
    DisplayMode,
    MasterVolume,
    Language,
    Apply,
    Back,
}

#[derive(Resource)]
pub struct SettingsState {
    pub selected: SettingsItem,

    pub pending_resolution_index: usize,
    pub pending_display_mode_index: usize,
    pub pending_master_volume: f32,

    pub current_resolution_index: usize,
    pub current_display_mode_index: usize,
    pub current_master_volume: f32,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            selected: SettingsItem::Resolution,

            pending_resolution_index: 0,
            pending_display_mode_index: 0,
            pending_master_volume: 1.0,

            current_resolution_index: 0,
            current_display_mode_index: 0,
            current_master_volume: 1.0,
        }
    }
}

#[derive(Resource, Default)]
pub struct SettingsApplyRequest(pub bool);

// UI COMPONENT
#[derive(Component)]
pub struct SettingsUI;

#[derive(Component)]
struct SettingsButton(SettingsItem);

// VALUES
const RESOLUTIONS: &[(u32, u32)] = &[
    (1280, 720),
    (1600, 900),
    (1920, 1080),
];

const DISPLAY_MODES: &[&str] = &[
    "Fullscreen",
    "Borderless",
    "Windowed",
];

// PLUGIN
pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) { app
            .init_resource::<SettingsState>()
            .init_resource::<SettingsApplyRequest>()

            .add_systems(
                Startup,
                initialize_settings_from_window,
            )

            .add_systems(
                Update,
                (
                    settings_input,
                    settings_button_system,
                    settings_button_visual_system,
                )
                    .after(crate::pause_menu::pause_menu_input)
                    .run_if(in_state(GameMode::Paused)),
            )

            .add_systems(
                Update,
                (
                    apply_master_volume,
                    apply_display_settings,
                ),
            );
    }
}

// SETTINGS UI

pub fn spawn_settings_screen(
    parent: &mut ChildSpawnerCommands,
    fonts: &GameFonts,
    settings: &SettingsState,
    loc: &Localization,
) {
    parent
        .spawn((
            SettingsUI,
            Node {
                width: Val::Px(620.0),
                padding: UiRect::all(Val::Px(35.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.96)),
        ))
        .with_children(|menu| {
            // ==========================================
            // TITLE
            // ==========================================

            menu.spawn((
                Text::new(loc.get("settings_title")), 
                TextFont {
                    font: fonts.abc3dz.clone(),
                    font_size: 42.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.82, 0.20)),
            ));

            // ==========================================
            // RESOLUTION
            // ==========================================

            let (width, height) = RESOLUTIONS[settings.pending_resolution_index];

            spawn_settings_button(
                menu,
                fonts,
                SettingsItem::Resolution,
                &format!("{} {} x {}", loc.get("resolution"), width, height),
                settings.selected == SettingsItem::Resolution,
            );

            // ==========================================
            // DISPLAY MODE
            // ==========================================

            let display_mode = DISPLAY_MODES
                .get(settings.pending_display_mode_index)
                .copied()
                .unwrap_or("Windowed");

            let mode_key = match display_mode {
                "Fullscreen" => "fullscreen",
                "Borderless" => "borderless",
                "Windowed" => "windowed",
                _ => "windowed",
            };

            spawn_settings_button(
                menu,
                fonts,
                SettingsItem::DisplayMode,
                &format!("{} {}", loc.get("display_mode"), loc.get(mode_key)),
                settings.selected == SettingsItem::DisplayMode,
            );

            // ==========================================
            // MASTER VOLUME
            // ==========================================

            let volume = (settings.pending_master_volume * 100.0) as u32;

            spawn_settings_button(
                menu,
                fonts,
                SettingsItem::MasterVolume,
                &format!("{} {}%", loc.get("master_volume"), volume),
                settings.selected == SettingsItem::MasterVolume,
            );
            //Language
            let lang_str = match loc.current {
                Language::English => loc.get("lang_en"),
                Language::Thai => loc.get("lang_th"),
                Language::NorthernThai => loc.get("lang_nth"),
            };
            spawn_settings_button(
                menu,
                fonts,
                SettingsItem::Language,
                &format!("{}: {}", loc.get("language"), lang_str),
                settings.selected == SettingsItem::Language,
            );

            // ==========================================
            // APPLY
            // ==========================================

            spawn_settings_button(
                menu,
                fonts,
                SettingsItem::Apply,
                loc.get("apply"),
                settings.selected == SettingsItem::Apply,
            );

            // ==========================================
            // BACK
            // ==========================================

            spawn_settings_button(
                menu,
                fonts,
                SettingsItem::Back,
                loc.get("back"),
                settings.selected == SettingsItem::Back,
            );
        });
}

// ==========================================
// BUTTON
// ==========================================

fn spawn_settings_button(
    parent: &mut ChildSpawnerCommands,
    fonts: &GameFonts,
    item: SettingsItem,
    label: &str,
    selected: bool,
) {
    let background = if selected {
        Color::srgb(0.25, 0.25, 0.30)
    } else {
        Color::srgb(0.10, 0.10, 0.13)
    };

    parent
        .spawn((
            Button,
            SettingsButton(item),
            Node {
                width: Val::Px(550.0),
                height: Val::Px(62.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(background),
        ))
        .with_children(|button| {
            let prefix = if selected { "> " } else { "" };

            button.spawn((
                Text::new(format!("{}{}", prefix, label)),
                TextFont {
                    font: fonts.abc3dz.clone(),
                    font_size: 25.0,
                    ..default()
                },
                TextColor(if selected {
                    Color::srgb(1.0, 0.82, 0.20)
                } else {
                    Color::WHITE
                }),
            ));
        });
}

// ==========================================
// KEYBOARD / GAMEPAD
// ==========================================

fn settings_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut settings: ResMut<SettingsState>,
    mut pause_state: ResMut<PauseMenuState>,
    mut apply_request: ResMut<SettingsApplyRequest>,
    mut loc: ResMut<Localization>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let up = keyboard.just_pressed(KeyCode::ArrowUp)
        || keyboard.just_pressed(KeyCode::KeyW)
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::DPadUp));

    let down = keyboard.just_pressed(KeyCode::ArrowDown)
        || keyboard.just_pressed(KeyCode::KeyS)
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::DPadDown));

    let left = keyboard.just_pressed(KeyCode::ArrowLeft)
        || keyboard.just_pressed(KeyCode::KeyA)
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::DPadLeft));

    let right = keyboard.just_pressed(KeyCode::ArrowRight)
        || keyboard.just_pressed(KeyCode::KeyD)
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::DPadRight));

    let confirm = keyboard.just_pressed(KeyCode::Enter)
        || keyboard.just_pressed(KeyCode::Space)
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::South));

    let cancel = keyboard.just_pressed(KeyCode::Escape)
        || gamepads
            .iter()
            .any(|g| g.just_pressed(GamepadButton::East));

    // ==========================================
    // UP
    // ==========================================

    if up {
        settings.selected = match settings.selected {
            SettingsItem::Resolution => SettingsItem::Back,
            SettingsItem::DisplayMode => SettingsItem::Resolution,
            SettingsItem::MasterVolume => SettingsItem::DisplayMode,
            SettingsItem::Language => SettingsItem::MasterVolume,
            SettingsItem::Apply => SettingsItem::Language,
            SettingsItem::Back => SettingsItem::Apply,
        };
        // commands.spawn((
        //     AudioPlayer::new(asset_server.load("sounds/npc/scroll_menu.ogg")),
        //     PlaybackSettings::ONCE.with_speed(3.7),
        // ));
    }

    // ==========================================
    // DOWN
    // ==========================================

    if down {
        settings.selected = match settings.selected {
            SettingsItem::Resolution => SettingsItem::DisplayMode,
            SettingsItem::DisplayMode => SettingsItem::MasterVolume,
            SettingsItem::MasterVolume => SettingsItem::Language,
            SettingsItem::Language => SettingsItem::Apply,
            SettingsItem::Apply => SettingsItem::Back,
            SettingsItem::Back => SettingsItem::Resolution,
        };
        // commands.spawn((
        //     AudioPlayer::new(asset_server.load("sounds/npc/scroll_menu.ogg")),
        //     PlaybackSettings::ONCE.with_speed(4.7),
        // ));
    }

    // ==========================================
    // LEFT / RIGHT
    // ==========================================

    match settings.selected {
        SettingsItem::Resolution => {
            if left && settings.pending_resolution_index > 0 {
                settings.pending_resolution_index -= 1;
                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/setting/resolution.ogg")),
                    PlaybackSettings::ONCE.with_speed(0.4),
                ));
            }

            if right && settings.pending_resolution_index < RESOLUTIONS.len() - 1{
                settings.pending_resolution_index += 1;
                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/setting/resolution.ogg")),
                    PlaybackSettings::ONCE.with_speed(0.8),
                ));
            }
            
        }

        SettingsItem::DisplayMode => {
            if left {
                settings.pending_display_mode_index =
                    (settings.pending_display_mode_index + DISPLAY_MODES.len() - 1) % DISPLAY_MODES.len();

                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/setting/resolution.ogg")),
                    PlaybackSettings::ONCE.with_speed(2.4),
                ));
            }

            if right {
                settings.pending_display_mode_index =
                    (settings.pending_display_mode_index + 1) % DISPLAY_MODES.len();

                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/setting/resolution.ogg")),
                    PlaybackSettings::ONCE.with_speed(2.8),
                ));
            }
        }

        SettingsItem::MasterVolume => {
            if left {
                settings.pending_master_volume = (settings.pending_master_volume - 0.05).max(0.0);
                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/setting/sound.ogg")),
                    PlaybackSettings::ONCE.with_speed(1.8),
                ));
            }

            if right {
                settings.pending_master_volume = (settings.pending_master_volume + 0.05).min(1.0);
                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/setting/sound.ogg")),
                    PlaybackSettings::ONCE.with_speed(0.8),
                ));
            }
            
        }
        SettingsItem::Language => {
            if left || right {
                loc.current = match loc.current {
                    Language::English => Language::Thai,
                    Language::Thai => Language::NorthernThai,
                    Language::NorthernThai => Language::English,
                };
                commands.spawn((
                AudioPlayer::new(asset_server.load("sounds/setting/change_lang.ogg")),
                PlaybackSettings::ONCE.with_speed(0.8),
            ));
            }
            
        }
        _ => {}
    }

    // ==========================================
    // CONFIRM
    // ==========================================

    if confirm {
        match settings.selected {
            SettingsItem::Apply => {
                settings.current_resolution_index = settings.pending_resolution_index;
                settings.current_display_mode_index = settings.pending_display_mode_index;
                settings.current_master_volume = settings.pending_master_volume;
                apply_request.0 = true;
                commands.spawn((
                    AudioPlayer::new(asset_server.load("sounds/setting/setting_confirm.ogg")),
                    PlaybackSettings::ONCE.with_speed(1.2),
                ));
            }

            SettingsItem::Back => {
                settings.pending_resolution_index = settings.current_resolution_index;
                settings.pending_display_mode_index = settings.current_display_mode_index;
                settings.pending_master_volume = settings.current_master_volume;
                settings.selected = SettingsItem::Resolution;
                pause_state.screen = PauseMenuScreen::Main;
            }

            SettingsItem::Language => {
                loc.current = match loc.current {
                    Language::English => Language::Thai,
                    Language::Thai => Language::NorthernThai,
                    Language::NorthernThai => Language::English,
                };
            }
            _ => {}
        }
    }

    // ==========================================
    // CANCEL
    // ==========================================

    if cancel {
        pause_state.screen = PauseMenuScreen::Main;
        settings.selected = SettingsItem::Resolution; 
    }
}

// ==========================================
// MOUSE
// ==========================================

fn settings_button_system(
    mut interaction_query: Query<
        (&Interaction, &SettingsButton),
        (Changed<Interaction>, With<Button>),
    >,
    mut settings: ResMut<SettingsState>,
    mut pause_state: ResMut<PauseMenuState>,
    mut apply_request: ResMut<SettingsApplyRequest>,
    mut loc: ResMut<Localization>,
) {
    for (interaction, button) in &mut interaction_query {
        match *interaction {
            Interaction::Hovered => {
                settings.selected = button.0;
            }

            Interaction::Pressed => {
                match button.0 { 
                    SettingsItem::Resolution => { settings.pending_resolution_index = (settings.pending_resolution_index + 1) % RESOLUTIONS.len();}
                    SettingsItem::DisplayMode => { settings.pending_display_mode_index = (settings.pending_display_mode_index + 1) % DISPLAY_MODES.len();}
                    SettingsItem::MasterVolume => { settings.pending_master_volume = (settings.pending_master_volume + 0.05).min(1.0); }
                    SettingsItem::Language => {
                        loc.current = match loc.current {
                            Language::English => Language::Thai,
                            Language::Thai => Language::NorthernThai,
                            Language::NorthernThai => Language::English,
                        };
                    }

                    SettingsItem::Apply => {
                        settings.current_resolution_index = settings.pending_resolution_index;
                        settings.current_display_mode_index = settings.pending_display_mode_index;
                        settings.current_master_volume = settings.pending_master_volume;
                        apply_request.0 = true;
                    }

                    SettingsItem::Back => {
                        settings.pending_resolution_index = settings.current_resolution_index;
                        settings.pending_display_mode_index = settings.current_display_mode_index;
                        settings.pending_master_volume = settings.current_master_volume;
                        settings.selected = SettingsItem::Resolution;
                        pause_state.screen = PauseMenuScreen::Main;
                    }
                }
            }

            Interaction::None => {}
        }
    }
}
// ==========================================
// BUTTON VISUAL FEEDBACK (HOVER / PRESS)
// ==========================================
fn settings_button_visual_system(
    mut interaction_query: Query<
        (&Interaction, &SettingsButton, &mut BackgroundColor),
        Changed<Interaction>,
    >,
    settings: Res<SettingsState>,
) {
    for (interaction, button, mut color) in &mut interaction_query {
        // สีพื้นฐานตามสถานะ selected
        let base_color = if settings.selected == button.0 {
            Color::srgb(0.25, 0.25, 0.30)
        } else {
            Color::srgb(0.10, 0.10, 0.13)
        };

        match *interaction {
            Interaction::Pressed => {
                // สีเมื่อคลิกกด
                *color = BackgroundColor(Color::srgb(0.35, 0.35, 0.40));
            }
            Interaction::Hovered => {
                // สีเมื่อเอาเมาส์ไปชี้
                *color = BackgroundColor(Color::srgb(0.20, 0.20, 0.25));
            }
            Interaction::None => {
                // กลับเป็นสีพื้นฐาน
                *color = BackgroundColor(base_color);
            }
        }
    }
}

fn apply_master_volume(
    settings: Res<SettingsState>,
    mut music_query: Query<&mut AudioSink, With<MusicAudio>>,
) {
    if !settings.is_changed() {
        return;
    }

    for mut sink in &mut music_query {
        sink.set_volume(
            bevy::audio::Volume::Linear(
                settings.current_master_volume
            )
        );
    }
}
fn apply_display_settings(
    mut apply_request: ResMut<SettingsApplyRequest>,
    settings: Res<SettingsState>,
    mut windows: Query<&mut Window>,
) {
    if !apply_request.0 {
        return;
    }

    let resolutions = [
        (1280.0, 720.0),
        (1600.0, 900.0),
        (1920.0, 1080.0),
    ];

    let resolution_index = settings
        .current_resolution_index
        .min(resolutions.len() - 1);

    let (width, height) = resolutions[resolution_index];

    let mode = match settings.current_display_mode_index {
        0 => bevy::window::WindowMode::Fullscreen(MonitorSelection::Current, bevy::window::VideoModeSelection::Current,),
        1 => bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        2 => bevy::window::WindowMode::Windowed,
        _ => bevy::window::WindowMode::Windowed,
    };

    for mut window in &mut windows {
        window.resolution.set(width, height);
        window.mode = mode;
    }

    apply_request.0 = false;
}
fn initialize_settings_from_window(
    mut settings: ResMut<SettingsState>,
    windows: Query<&Window>,
    music_query: Query<&AudioSink, With<MusicAudio>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    let width = window.resolution.width();
    let height = window.resolution.height();

    let resolutions = [
        (1280.0, 720.0),
        (1600.0, 900.0),
        (1920.0, 1080.0),
    ];

    if let Some(index) = resolutions
        .iter()
        .position(|&(w, h)| w == width && h == height)
    {
        settings.current_resolution_index = index;
        settings.pending_resolution_index = index;
    }

    let display_mode_index = match window.mode {
        bevy::window::WindowMode::Fullscreen(..) => 0,
        bevy::window::WindowMode::BorderlessFullscreen(..) => 1,
        bevy::window::WindowMode::Windowed => 2,
    };

    settings.current_display_mode_index = display_mode_index;
    settings.pending_display_mode_index = display_mode_index;

    if let Ok(sink) = music_query.single() {
        settings.current_master_volume = sink.volume().to_linear();
        settings.pending_master_volume = sink.volume().to_linear();
    }
}