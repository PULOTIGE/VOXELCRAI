// Adaptive Entity Engine v1.0 Library

pub mod archguard;
pub mod ecs;
pub mod evolution;
pub mod lighting;
pub mod neural;
pub mod chat_ui;
pub mod ui;
pub mod voxel;

#[cfg(feature = "renderer")]
pub mod renderer;

// Re-export main types
pub use archguard::ArchGuard;
pub use evolution::EvolutionEngine;
pub use lighting::{LightPattern, LightingSystem};
pub use voxel::{Voxel, VoxelWorld, Genome};
pub use neural::{NeuralNetwork, Tokenizer, Layer};
pub use chat_ui::{ChatUI, Message, AppMode};
