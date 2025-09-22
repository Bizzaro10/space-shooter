#![allow(unused)]

use bevy::prelude::*;
use bevy::text::scale_value;
use bevy::window::{PrimaryWindow, WindowPlugin};

// region --assets constants
const PLAYER_SPRITE: &str = "player_a_01.png";
const PLAYER_SIZE: (f32, f32) = (144., 75.);
const SPRITE_SCALE: f32 = 0.5;

// endregion

//region --resources
#[derive(Resource)]
pub struct  Winsize{
    pub w: f32,
    pub h:f32,

}





//endregion --resources

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::rgb(0.04, 0.04, 0.04)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Space Shooter!".to_string(),
                resolution: (800.0, 600.0).into(),
                resizable: false,
                position: WindowPosition::At(IVec2::new(2780, 4900)), // 👈 set window position here
                ..Default::default()
            }),
            ..Default::default()
        }))
        .add_systems(Startup, setup_system)
        .add_systems(Startup,player_spawn_system)
        .run();
}

fn setup_system(mut commands: Commands, asset_server: Res<AssetServer>, q_window: Query<&Window, With<PrimaryWindow>>) {
    // camera
    commands.spawn(Camera2dBundle::default());

    // capture window size
    let window = q_window.single();
    let (win_w, win_h) = (window.width(), window.height());
    info!("Window size: {}x{}", win_w, win_h);

    let win_size = Winsize {w:win_w,h:win_h};
    commands.insert_resource(win_size);

}

fn player_spawn_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    win_size:Res<Winsize>
){
        // add player sprite
    let bottom = -win_size.h / 2.0;
 commands.spawn(SpriteBundle {
    texture: asset_server.load(PLAYER_SPRITE),
    transform: Transform {
        translation: Vec3::new(
            0.0,
            bottom + PLAYER_SIZE.1 / 2. * SPRITE_SCALE + 5.0,
            10.0,
        ),
        scale: Vec3::new(SPRITE_SCALE, SPRITE_SCALE, 1.0), 
        ..Default::default()
    },
    sprite: Sprite {
        custom_size: Some(Vec2::new(PLAYER_SIZE.0, PLAYER_SIZE.1)), 
        ..Default::default()
    },
    ..Default::default()
});


}