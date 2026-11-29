use {
    app::Kodanu,
    glumy::{EventLoopError, WindowAttributes, WindowPlugin},
};

fn main() -> Result<(), EventLoopError> {
    Kodanu::default()
        .with_plugin(WindowPlugin)
        .run_from(WindowAttributes::default())
}
