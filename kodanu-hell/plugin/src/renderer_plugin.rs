use clama::{
    Commands, EventReader, Plugin, Query, Read, Registry, Res, ResMut, Stage, With, Write,
};

use dum::{
    ActiveCamera, Camera, Color, DrawPassDescriptor, MainCamera, Material, Mesh, MeshRenderer,
    RawOrchestrator, RenderItem, RenderQueue, Shader, Space, Transform,
};

use {
    glumy::{Axis, Input, Time, WindowResizedEvent},
    plam::{Mat4, Quat, Vec3},
};

pub struct RendererPlugin;

impl Plugin for RendererPlugin {
    fn build(&self, registry: &mut impl Registry) {
        registry.with_res(RenderQueue::default());

        registry
            .with_system(Stage::Startup, demo_scene_startup_system)
            .with_system(Stage::Startup, camera_renderer_startup);

        registry
            .with_system(Stage::Update, free_camera_move_system)
            .with_system(Stage::PreRender, update_render_target_system)
            .with_system(Stage::PreRender, render_queue_system)
            .with_system(Stage::Render, renderer_update_system);
    }
}

fn demo_scene_startup_system(commands: Commands) {
    commands.spawn((
        Transform::default(),
        MeshRenderer::new(
            Mesh::cube(),
            Material::new(Color::RED),
            Shader::new(
                include_str!("../../../kodanu-resources/wgsl/vertex.wgsl"),
                include_str!("../../../kodanu-resources/wgsl/fragment.wgsl"),
            ),
        ),
    ));

    commands.spawn((
        Transform::new(
            Vec3::unchecked_new(0.0, 2.0, 0.0),
            Quat::IDENTITY,
            Vec3::ONE,
        ),
        MeshRenderer::new(
            Mesh::cube(),
            Material::new(Color::BLACK),
            Shader::new(
                include_str!("../../../kodanu-resources/wgsl/vertex.wgsl"),
                include_str!("../../../kodanu-resources/wgsl/fragment.wgsl"),
            ),
        ),
    ));
}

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

fn free_camera_move_system(
    time: Res<Time>,
    input: Res<Input>,
    query: Query<Write<Transform>, With<ActiveCamera>>,
) {
    const HORIZONTAL_SENS: f32 = 100.0;
    const VERTICAL_SENS: f32 = 100.0;
    const MOVE_SPEED: f32 = 10.0;

    for transform in query {
        let delta = time.delta();

        let yaw = plam::Quat::unchecked_from_axis_angle(
            plam::Vec3::UP,
            input.axis(Axis::LookX) * HORIZONTAL_SENS * delta,
        );

        let pitch = plam::Quat::unchecked_from_axis_angle(
            plam::Vec3::RIGHT,
            input.axis(Axis::LookY) * VERTICAL_SENS * delta,
        );

        let direction = transform.forward() * input.axis(Axis::MoveY) * MOVE_SPEED * delta
            + transform.left() * input.axis(Axis::MoveX) * MOVE_SPEED * delta
            + transform.up() * input.axis(Axis::MoveZ) * MOVE_SPEED * delta;

        transform.translate(direction, Space::Global);
        transform.set_rotation(yaw * transform.rotation() * pitch);
    }
}

fn update_render_target_system(
    mut orchest: ResMut<RawOrchestrator>,
    event: EventReader<WindowResizedEvent>,
) {
    for event in event.iter() {
        orchest.resize(event.size());
    }
}

fn render_queue_system(
    mut queue: ResMut<RenderQueue>,
    orcshest: Res<RawOrchestrator>,
    query: Query<(Read<Transform>, Read<MeshRenderer>)>,
) {
    queue.clear();

    for (transform, mesh_renderer) in query {
        queue.push(RenderItem::new(
            orcshest.create_gpu_mesh(mesh_renderer.mesh()),
            orcshest.create_gpu_model(transform.matrix()),
            orcshest.create_gpu_material(mesh_renderer.material(), mesh_renderer.shader()),
        ));
    }
}

fn renderer_update_system(
    queue: Res<RenderQueue>,
    orchest: Res<RawOrchestrator>,
    event: EventReader<WindowResizedEvent>,
    query: Query<(Write<MainCamera>, Read<Transform>), With<ActiveCamera>>,
) {
    for (camera, transform) in query {
        if let Ok(mut frame) = orchest.begin_frame() {
            for event in event.iter() {
                camera.set_aspect_from_surface(event.size());
            }

            camera.update(
                orchest.device(),
                camera.view_projection_matrix(transform.inverse_matrix()),
            );

            frame.render_pass(DrawPassDescriptor { color: Color::GRAY }, |pass| {
                pass.set_camera(camera.raw());

                for item in queue.iter() {
                    pass.set_pipeline(item.pipeline());

                    pass.draw(item.mesh(), item.material(), item.model());
                }
            });

            orchest.end_frame(frame);
        }
    }
}
