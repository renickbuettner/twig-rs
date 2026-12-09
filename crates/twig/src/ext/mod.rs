//! The extensions shipped with the engine.

pub mod core;
mod debug;
mod escaper;
mod sandbox;
mod sandbox_bridge;
mod string_loader;

pub use self::core::CoreExtension;
pub use debug::DebugExtension;
pub use escaper::EscaperExtension;
pub use sandbox::{SandboxExtension, SecurityPolicy};
pub use sandbox_bridge::SandboxBridgeExtension;
pub use string_loader::StringLoaderExtension;

use crate::env::Environment;

/// Registers what `Twig\Environment::__construct()` does: the core and escaper extensions.
pub fn register_defaults(env: &mut Environment) {
    let strategy = env.options().autoescape.clone();
    // Registration of distinct built-in extensions cannot fail on a fresh environment.
    let _ = env.add_extension(CoreExtension);
    let _ = env.add_extension(EscaperExtension::new(strategy));
    core::register_natives(env.natives_mut());
}
