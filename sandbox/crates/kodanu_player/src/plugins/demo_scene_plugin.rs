use clama::{Commands, Plugin, Registry, Stage};

use kodanu::{
    graphics::{Color, DirectLight, MeshRenderer},
    math::{Quat, Vec3},
    physics::{Collider, RigidBody},
    transform::Transform,
};

pub struct DemoScenePlugin;

impl Plugin for DemoScenePlugin {
    fn build(&self, registry: &mut impl Registry) {
        registry.with_system(Stage::Startup, demo_scene_system);
    }
}

fn demo_scene_system(commands: Commands) {
    let (Ok(floor_position), Ok(floor_rotation), Ok(floor_scale)) = (
        Vec3::new(0.0, -5.0, -15.0),
        Quat::from_rotation_y(45.0),
        Vec3::new(25.0, 0.25, 25.0),
    ) else {
        return;
    };

    let (Ok(cube_position), Ok(cube_scale)) = (
        Vec3::new(0.0, 1.0, -15.0),
        Vec3::new(1.0, 1.0, 1.0),
    ) else {
        return;
    };

    let (Ok(floating_position), Ok(floating_scale)) = (
        Vec3::new(0.75, 3.0, -15.0),
        Vec3::new(1.0, 1.0, 1.0),
    ) else {
        return;
    };

    let (Ok(tilted_position), Ok(tilted_scale)) = (
        Vec3::new(-0.75, 2.5, -15.0),
        Vec3::new(1.0, 1.0, 1.0),
    ) else {
        return;
    };

    let Some(floor_collider) = Collider::cube(floor_scale) else {
        return;
    };
    let Some(cube_collider) = Collider::cube(cube_scale) else {
        return;
    };
    let Some(floating_collider) = Collider::cube(floating_scale) else {
        return;
    };
    let Some(tilted_collider) = Collider::cube(tilted_scale) else {
        return;
    };

    commands.spawn((
        Transform::new(floor_position, floor_rotation, floor_scale),
        MeshRenderer::cube(Color::GREEN),
        RigidBody::fixed(),
        floor_collider,
    ));

    commands.spawn((
        Transform::from_position(cube_position),
        MeshRenderer::cube(Color::BLUE),
        RigidBody::dynamic(),
        cube_collider,
    ));

    commands.spawn((
        Transform::from_position(floating_position),
        MeshRenderer::cube(Color::WHITE),
        RigidBody::dynamic(),
        floating_collider,
    ));

    commands.spawn((
        Transform::from_position(tilted_position),
        MeshRenderer::cube(Color::RED),
        RigidBody::dynamic(),
        tilted_collider,
    ));

    let Ok(light_direction) = Vec3::new(0.25, 1.0, 0.0).and_then(|direction| -direction) else {
        return;
    };

    commands.spawn((
        Transform::default(),
        DirectLight::new(light_direction, Color::WHITE, 1.0),
    ));
}
