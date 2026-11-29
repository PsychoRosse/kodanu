use {
    app::App,
    glumy::{WindowAttributes, WindowPlugin},
    miette::{MietteHandlerOpts, Result, set_hook},
    plugin::RendererPlugin,
};

fn main() -> Result<()> {
    set_hook(Box::new(|_| {
        Box::new(
            MietteHandlerOpts::new()
                .terminal_links(true)
                .context_lines(3)
                .build(),
        )
    }))?;

    let _ = App::default()
        .with_plugin(WindowPlugin)
        .with_plugin(RendererPlugin)
        .run_from(WindowAttributes::default());

    Ok(())
}
