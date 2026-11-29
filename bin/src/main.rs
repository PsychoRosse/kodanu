use {
    app::Kodanu,
    glumy::{EventLoopError, WindowAttributes, WindowPlugin},
    plugin::RendererPlugin,
};

fn main() -> Result<(), EventLoopError> {
    Kodanu::default()
        .with_plugin(WindowPlugin)
        .with_plugin(RendererPlugin)
        .run_from(WindowAttributes::default())
}
