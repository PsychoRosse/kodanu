#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    view_projection: [[f32; 4]; 4],
}

impl CameraUniform {
    #[inline]
    #[must_use]
    pub const fn from_mat4(matrix: plam::Mat4) -> Self {
        Self {
            view_projection: matrix.to_cols_array_2d(),
        }
    }
}
