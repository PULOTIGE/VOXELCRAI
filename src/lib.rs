// CrimeAI Rust Library

pub mod training;
pub mod chat_app;

// Legacy modules
pub mod archguard;
pub mod ecs;
pub mod evolution;
pub mod lighting;
pub mod voxel;

// Re-export main types
pub use training::{NeuralNetwork, TrainingDataset, Trainer, TrainingConfig};
pub use chat_app::{ChatApp, AppMode, ChatMessage};

// Legacy exports
pub use archguard::ArchGuard;
pub use evolution::EvolutionEngine;
pub use lighting::{LightPattern, LightingSystem};
pub use voxel::{Voxel, VoxelWorld, Genome};
