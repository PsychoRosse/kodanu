mod dev_plugins;
mod window_event_plugin;

pub mod prelude {
    pub use crate::{DevPlugins, WindowEventPlugin};
}

pub use {dev_plugins::DevPlugins, window_event_plugin::WindowEventPlugin};
