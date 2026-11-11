use {
    bytemuck::{Pod, Zeroable},
    plam::{Mat4, Mat4Error},
};

#[repr(C)]
#[derive(Default, Debug, Clone, Copy, Pod, Zeroable)]
pub(crate) struct ModelUniform {
    model: [[f32; 4]; 4],
    normal: [[f32; 4]; 4],
}

impl TryFrom<Mat4> for ModelUniform {
    type Error = Mat4Error;

    #[inline]
    fn try_from(value: Mat4) -> Result<Self, Self::Error> {
        Ok(Self {
            model: value.to_cols_array_2d(),
            normal: value.inverse()?.transpose()?.to_cols_array_2d(),
        })
    }
}
