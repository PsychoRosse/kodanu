use winit::{dpi, window};

#[derive(Debug, Clone)]
pub struct WindowAttributes {
    title: String,
    size: plam::Extent,
    min_size: plam::Extent,
    maximized: bool,
    decorations: bool,
}

impl Default for WindowAttributes {
    fn default() -> Self {
        Self {
            title: String::from("Engine"),
            size: plam::Extent::default(),
            min_size: plam::Extent::default(),
            maximized: false,
            decorations: true,
        }
    }
}

impl WindowAttributes {
    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn with_size(mut self, width: u32, height: u32) -> Self {
        self.size = plam::Extent::clamped(width, height);
        self
    }

    pub fn with_min_size(mut self, min_width: u32, min_height: u32) -> Self {
        self.min_size = plam::Extent::clamped(min_width, min_height);
        self
    }

    pub const fn with_maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    pub const fn with_decorations(mut self, decorations: bool) -> Self {
        self.decorations = decorations;
        self
    }

    pub fn from_winit_attributes(attributes: &WindowAttributes) -> window::WindowAttributes {
        let surface_size =
            dpi::PhysicalSize::new(attributes.size.width(), attributes.size.height());

        let min_surface_size =
            dpi::PhysicalSize::new(attributes.min_size.width(), attributes.min_size.height());

        window::WindowAttributes::default()
            .with_title(&attributes.title)
            .with_surface_size(surface_size)
            .with_min_surface_size(min_surface_size)
            .with_maximized(attributes.maximized)
            .with_decorations(attributes.decorations)
    }
}
