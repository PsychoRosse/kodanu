use crate::{ActivePlayer, PlayerSettings, PlayerState, Velocity};

use kodanu::{
    camera::{ActiveCamera, Camera, CameraSettings, CameraState},
    input::{Axis, Input},
    physics::{Collider, PhysicsWorld, RigidBody},
    time::Time,
    transform::Transform,
};

use {
    clama::{Commands, Plugin, Query, Read, Registry, Res, Stage, With, Write},
    glumy::Key,
    plam::{Quat, Vec3},
};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, registry: &mut impl Registry) {
        registry
            .with_res(CameraSettings::default())
            .with_res(PlayerSettings::default());

        registry
            .with_system(Stage::Startup, player_startup_system)
            .with_system(Stage::LateUpdate, first_person_camera_system)
            .with_system(Stage::Update, player_ground_check_system)
            .with_system(Stage::Update, player_move_system);
    }
}

#[allow(clippy::type_complexity)]
fn player_move_system(
    time: Res<Time>,
    input: Res<Input>,
    settings: Res<PlayerSettings>,
    query: Query<(Write<Transform>, Write<Velocity>, Read<PlayerState>), With<ActivePlayer>>,
) {
    for (transform, velocity, state) in query {
        let delta = time.delta();

        let (Ok(forward), Ok(left)) = (transform.forward(), transform.left()) else {
            continue;
        };

        let (Ok(forward), Ok(left)) = (
            Vec3::new(forward.x(), 0.0, forward.z()),
            Vec3::new(left.x(), 0.0, left.z()),
        ) else {
            continue;
        };

        let (Ok(forward_step), Ok(left_step)) = (
            forward * input.axis(Axis::MoveY),
            left * input.axis(Axis::MoveX),
        ) else {
            continue;
        };

        let Ok(combined) = forward_step + left_step else {
            continue;
        };

        let direction = combined.normalize().unwrap_or(Vec3::ZERO);

        let smoth_factor = (-settings.smooth_factor * delta).exp();
        let Ok(target_velocity) = direction * settings.speed else {
            continue;
        };

        let linear = velocity.linear;
        let x = linear.x() + (target_velocity.x() - linear.x()) * smoth_factor;
        let z = linear.z() + (target_velocity.z() - linear.z()) * smoth_factor;

        let y = if input.key_pressed(Key::Space) && state.is_ground() {
            (2.0 * Velocity::BASE_GRAVITY * settings.jump_height).sqrt()
        } else {
            linear.y()
        };

        let Ok(linear) = Vec3::new(x, y, z) else {
            continue;
        };

        let Ok(displacement) = linear * delta else {
            continue;
        };

        let Ok(position) = transform.position + displacement else {
            continue;
        };

        velocity.linear = linear;
        transform.position = position;
    }
}

#[allow(clippy::type_complexity)]
fn player_ground_check_system(
    physics: Res<PhysicsWorld>,
    time: Res<Time>,
    query: Query<
        (
            Write<Transform>,
            Write<Velocity>,
            Write<PlayerState>,
            Read<RigidBody>,
            Read<Collider>,
        ),
        With<ActivePlayer>,
    >,
) {
    for (transform, velocity, state, rigid_body, collider) in query {
        let grounded = physics
            .spherecast(
                transform.position,
                1.0,
                1.08,
                Vec3::DOWN,
                Some(&[collider]),
                Some(&[rigid_body]),
            )
            .is_some()
            && velocity.linear.y() <= 0.0;

        let y = if grounded {
            state.set(true);
            0.0
        } else {
            state.set(false);
            velocity.linear.y() - Velocity::BASE_GRAVITY * time.delta()
        };

        if let Ok(linear) = Vec3::new(velocity.linear.x(), y, velocity.linear.z()) {
            velocity.linear = linear;
        }
    }
}

fn first_person_camera_system(
    time: Res<Time>,
    input: Res<Input>,
    settings: Res<CameraSettings>,
    query: Query<(Write<Transform>, Write<CameraState>), With<ActiveCamera>>,
) {
    for (transform, state) in query {
        let delta = time.delta();

        state.yaw += input.axis(Axis::LookX) * settings.sens * delta;
        state.pitch += input.axis(Axis::LookY) * settings.sens * delta;

        state.pitch = state
            .pitch
            .clamp(CameraState::MIN_PITCH, CameraState::MAX_PITCH);

        let (Ok(yaw), Ok(pitch)) = (
            Quat::from_rotation_y(state.yaw),
            Quat::from_rotation_x(state.pitch),
        ) else {
            continue;
        };

        let Ok(rotation) = yaw * pitch else {
            continue;
        };

        transform.rotation = rotation;
    }
}

fn player_startup_system(commands: Commands) {
    let Ok(position) = Vec3::new(0.0, 10.0, 0.0) else {
        return;
    };

    commands.spawn((
        Transform::from_position(position),
        Camera::default(),
        CameraState::default(),
        PlayerState::default(),
        RigidBody::kinematic(),
        Collider::sphere(3.0),
        Velocity::default(),
        ActivePlayer,
        ActiveCamera,
    ));
}
