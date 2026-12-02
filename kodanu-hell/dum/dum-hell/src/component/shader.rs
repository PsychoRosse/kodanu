#[derive(Debug, Clone)]
pub struct Shader {
    vertex: String,
    fragment: String,
}

impl Shader {
    #[must_use]
    pub fn new(vertex: &str, fragment: &str) -> Self {
        Self {
            vertex: String::from(vertex),
            fragment: String::from(fragment),
        }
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
