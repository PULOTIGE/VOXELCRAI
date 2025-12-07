// Adaptive Entity Engine v1.0 Library

pub mod archguard;
pub mod ecs;
pub mod evolution;
pub mod lighting;
pub mod voxel;
pub mod ai;
pub mod chat_ui;

// Re-export main types
pub use archguard::ArchGuard;
pub use evolution::EvolutionEngine;
pub use lighting::{LightPattern, LightingSystem};
pub use voxel::{Voxel, VoxelWorld, Genome};
pub use ai::{AIModel, ModelStats};
pub use chat_ui::{ChatUI, ChatMessage, AppMode};
