use crate::{ActiveCamera, MainCamera};

use {
    clama::{Commands, Plugin, Query, Read, Registry, Res, Stage, With, Write},
    dum::{Camera, Color, RawOrchestrator, RenderPassDescriptor, Transform},
    plam::Mat4,
};

pub struct RendererPlugin;

impl Plugin for RendererPlugin {
    fn build(&self, registry: &mut impl Registry) {
        registry
            .with_system(Stage::Startup, Self::camera_renderer_startup)
            .with_system(Stage::Render, Self::renderer_update_system);
    }
}

impl RendererPlugin {
    fn camera_renderer_startup(commands: Commands, orcshest: Res<RawOrchestrator>) {
        let (camera, gpu_camera) = (
            Camera::default(),
            orcshest.create_gpu_camera(Mat4::IDENTITY),
        );

        commands.spawn((
            Transform::default(),
            MainCamera::new(camera, gpu_camera),
            ActiveCamera,
        ));
    }

    fn renderer_update_system(
        orchest: Res<RawOrchestrator>,
        query: Query<(Write<MainCamera>, Read<Transform>), With<ActiveCamera>>,
    ) {
        for (camera, transform) in query {
            if let Ok(mut frame) = orchest.begin_frame() {
                camera.update(
                    orchest.device(),
                    camera.view_projection_matrix(transform.inverse_matrix()),
                );

                frame.render_pass(
                    RenderPassDescriptor {
                        clear_color: Color::BLACK,
                    },
                    |pass| {
                        pass.set_camera(camera.raw_camera());
                    },
                );

                orchest.end_frame(frame);
            }
        }
    }
}
