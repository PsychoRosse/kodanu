fn main() -> Result<(), glumy::EventLoopError> {
    app::Kodanu::default()
        .with_plugin(glumy::WindowPlugin)
        .with_plugin(plugin::RendererPlugin)
        .run_from(glumy::WindowAttributes::default())
}
