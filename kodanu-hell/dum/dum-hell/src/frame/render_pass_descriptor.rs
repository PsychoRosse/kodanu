use crate::Color;

#[derive(Debug, Clone, Copy)]
pub struct RenderPassDescriptor {
    pub clear_color: Color,
}
