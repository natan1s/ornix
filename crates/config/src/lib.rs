pub mod loader;
pub mod types;

// Re-export commonly used types at the crate root.
pub use types::AppConfig;
pub use loader::load_config;
