#[derive(Debug, Clone)]
pub struct Shader {
    vertex: &'static str,
    fragment: &'static str,
}

impl Shader {
    #[must_use]
    pub fn new(vertex: &'static str, fragment: &'static str) -> Self {
        Self { vertex, fragment }
    }
}

impl Shader {
    #[inline]
    #[must_use]
    pub fn vertex(&self) -> &str {
        &self.vertex
    }

    #[inline]
    #[must_use]
    pub fn fragment(&self) -> &str {
        &self.fragment
    }
}
