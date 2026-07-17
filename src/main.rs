use bevy_app::{App, PanicHandlerPlugin, Startup, TaskPoolPlugin};
use bevy_ecs::system::Commands;

use bevy_log::LogPlugin;

use bevy_time::TimePlugin;
use bevy_transform::TransformPlugin;

use bevy_input::InputPlugin;
use bevy_input_focus::{InputDispatchPlugin, InputFocusPlugin};

use bevy_window::WindowPlugin;
use bevy_winit::WinitPlugin;

use bevy_asset::AssetPlugin;

use bevy_image::ImagePlugin;
use bevy_mesh::MeshPlugin;
use bevy_render::RenderPlugin;
use bevy_render::pipelined_rendering::PipelinedRenderingPlugin;

use bevy_camera::CameraPlugin;
use bevy_light::LightPlugin;

use bevy_anti_alias::AntiAliasPlugin;
use bevy_core_pipeline::CorePipelinePlugin;
use bevy_post_process::PostProcessPlugin;

use bevy_pbr::PbrPlugin;

use bevy_animation::AnimationPlugin;
use bevy_audio::AudioPlugin;

use bevy_state::app::StatesPlugin;

use bevy_hanabi::prelude::HanabiPlugin;

use avian3d::{
    PhysicsPlugins,
    prelude::{Collider, RigidBody},
};

fn main() {
    let mut app = App::new();
    app.add_plugins(PanicHandlerPlugin);

    app.add_plugins(LogPlugin::default());

    app.add_plugins(TaskPoolPlugin::default());
    app.add_plugins(TimePlugin);
    app.add_plugins(TransformPlugin);

    app.add_plugins(PhysicsPlugins::default());

    app.add_plugins(WindowPlugin::default());
    app.add_plugins(WinitPlugin::default());

    app.add_plugins(InputPlugin);
    app.add_plugins(InputFocusPlugin);
    app.add_plugins(InputDispatchPlugin);

    app.add_plugins(AssetPlugin::default());

    app.add_plugins(RenderPlugin::default());
    app.add_plugins(ImagePlugin);
    app.add_plugins(MeshPlugin);

    app.add_plugins(PipelinedRenderingPlugin);

    app.add_plugins(CameraPlugin);
    app.add_plugins(LightPlugin);

    app.add_plugins(CorePipelinePlugin);
    app.add_plugins(PostProcessPlugin);
    app.add_plugins(AntiAliasPlugin);

    app.add_plugins(PbrPlugin);

    app.add_plugins(AudioPlugin);
    app.add_plugins(AnimationPlugin);

    app.add_plugins(StatesPlugin);

    app.add_plugins(HanabiPlugin);

    app.add_systems(Startup, setup);

    app.run();
}

fn setup(mut commands: Commands) {
    commands.spawn((RigidBody::Dynamic, Collider::sphere(1.0)));
}
