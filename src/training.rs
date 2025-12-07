use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Neural network layer with fp64 precision
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Layer {
    pub weights: Vec<Vec<f64>>,
    pub biases: Vec<f64>,
    pub activation: ActivationType,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ActivationType {
    ReLU,
    Sigmoid,
    Tanh,
    Linear,
}

impl Layer {
    pub fn new(input_size: usize, output_size: usize, activation: ActivationType) -> Self {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        // Xavier initialization
        let limit = (6.0 / (input_size + output_size) as f64).sqrt();
        
        let weights = (0..output_size)
            .map(|_| {
                (0..input_size)
                    .map(|_| rng.gen_range(-limit..limit))
                    .collect()
            })
            .collect();
        
        let biases = vec![0.0; output_size];
        
        Self {
            weights,
            biases,
            activation,
        }
    }
    
    pub fn forward(&self, input: &[f64]) -> Vec<f64> {
        let mut output = Vec::with_capacity(self.biases.len());
        
        for (weights, bias) in self.weights.iter().zip(self.biases.iter()) {
            let sum: f64 = weights.iter()
                .zip(input.iter())
                .map(|(w, x)| w * x)
                .sum::<f64>() + bias;
            
            output.push(self.activate(sum));
        }
        
        output
    }
    
    fn activate(&self, x: f64) -> f64 {
        match self.activation {
            ActivationType::ReLU => x.max(0.0),
            ActivationType::Sigmoid => 1.0 / (1.0 + (-x).exp()),
            ActivationType::Tanh => x.tanh(),
            ActivationType::Linear => x,
        }
    }
    
    fn activate_derivative(&self, x: f64) -> f64 {
        match self.activation {
            ActivationType::ReLU => if x > 0.0 { 1.0 } else { 0.0 },
            ActivationType::Sigmoid => {
                let s = self.activate(x);
                s * (1.0 - s)
            },
            ActivationType::Tanh => {
                let t = x.tanh();
                1.0 - t * t
            },
            ActivationType::Linear => 1.0,
        }
    }
}

/// Neural network model with fp64 precision
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NeuralNetwork {
    pub layers: Vec<Layer>,
    pub learning_rate: f64,
}

impl NeuralNetwork {
    pub fn new(layer_sizes: &[usize]) -> Self {
        let mut layers = Vec::new();
        
        for i in 0..layer_sizes.len() - 1 {
            let activation = if i == layer_sizes.len() - 2 {
                ActivationType::Linear
            } else {
                ActivationType::ReLU
            };
            
            layers.push(Layer::new(layer_sizes[i], layer_sizes[i + 1], activation));
        }
        
        Self {
            layers,
            learning_rate: 0.001,
        }
    }
    
    pub fn forward(&self, input: &[f64]) -> Vec<f64> {
        let mut current = input.to_vec();
        
        for layer in &self.layers {
            current = layer.forward(&current);
        }
        
        current
    }
    
    /// Train on a single example using backpropagation
    pub fn train_step(&mut self, input: &[f64], target: &[f64]) -> f64 {
        // Forward pass - store activations
        let mut activations = vec![input.to_vec()];
        let mut current = input.to_vec();
        
        for layer in &self.layers {
            current = layer.forward(&current);
            activations.push(current.clone());
        }
        
        // Calculate loss (MSE)
        let output = activations.last().unwrap();
        let loss: f64 = output.iter()
            .zip(target.iter())
            .map(|(o, t)| (o - t).powi(2))
            .sum::<f64>() / output.len() as f64;
        
        // Backward pass
        let mut deltas = vec![Vec::new(); self.layers.len()];
        
        // Output layer delta
        let output_delta: Vec<f64> = output.iter()
            .zip(target.iter())
            .map(|(o, t)| 2.0 * (o - t) / output.len() as f64)
            .collect();
        deltas[self.layers.len() - 1] = output_delta;
        
        // Hidden layers deltas
        for i in (0..self.layers.len() - 1).rev() {
            let next_delta = &deltas[i + 1];
            let layer = &self.layers[i + 1];
            let activation = &activations[i + 1];
            
            let mut delta = vec![0.0; activation.len()];
            
            for j in 0..activation.len() {
                let mut sum = 0.0;
                for k in 0..next_delta.len() {
                    sum += next_delta[k] * layer.weights[k][j];
                }
                delta[j] = sum * layer.activate_derivative(activation[j]);
            }
            
            deltas[i] = delta;
        }
        
        // Update weights and biases
        for (i, layer) in self.layers.iter_mut().enumerate() {
            let delta = &deltas[i];
            let prev_activation = &activations[i];
            
            for j in 0..layer.weights.len() {
                for k in 0..layer.weights[j].len() {
                    layer.weights[j][k] -= self.learning_rate * delta[j] * prev_activation[k];
                }
                layer.biases[j] -= self.learning_rate * delta[j];
            }
        }
        
        loss
    }
    
    /// Train on a batch of examples
    pub fn train_batch(&mut self, inputs: &[Vec<f64>], targets: &[Vec<f64>]) -> f64 {
        let mut total_loss = 0.0;
        
        for (input, target) in inputs.iter().zip(targets.iter()) {
            total_loss += self.train_step(input, target);
        }
        
        total_loss / inputs.len() as f64
    }
}

/// Training dataset
#[derive(Clone, Debug)]
pub struct TrainingDataset {
    pub inputs: Vec<Vec<f64>>,
    pub targets: Vec<Vec<f64>>,
}

impl TrainingDataset {
    pub fn new() -> Self {
        Self {
            inputs: Vec::new(),
            targets: Vec::new(),
        }
    }
    
    pub fn add_example(&mut self, input: Vec<f64>, target: Vec<f64>) {
        self.inputs.push(input);
        self.targets.push(target);
    }
    
    pub fn from_text(&mut self, text: &str, vocab_size: usize) {
        // Simple character-level encoding
        let chars: Vec<char> = text.chars().collect();
        let vocab: HashMap<char, usize> = chars.iter()
            .enumerate()
            .map(|(i, c)| (*c, i % vocab_size))
            .collect();
        
        // Create sequences
        let seq_len = 10;
        for i in 0..chars.len().saturating_sub(seq_len) {
            let input_chars = &chars[i..i + seq_len];
            let target_char = chars[i + seq_len];
            
            // One-hot encode input
            let mut input = vec![0.0; seq_len * vocab_size];
            for (j, c) in input_chars.iter().enumerate() {
                if let Some(&idx) = vocab.get(c) {
                    input[j * vocab_size + idx] = 1.0;
                }
            }
            
            // One-hot encode target
            let mut target = vec![0.0; vocab_size];
            if let Some(&idx) = vocab.get(&target_char) {
                target[idx] = 1.0;
            }
            
            self.add_example(input, target);
        }
    }
    
    pub fn from_csv(&mut self, csv_text: &str, input_cols: usize, target_cols: usize) {
        for line in csv_text.lines().skip(1) {
            let values: Vec<f64> = line.split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();
            
            if values.len() >= input_cols + target_cols {
                let input = values[..input_cols].to_vec();
                let target = values[input_cols..input_cols + target_cols].to_vec();
                self.add_example(input, target);
            }
        }
    }
    
    pub fn len(&self) -> usize {
        self.inputs.len()
    }
    
    pub fn is_empty(&self) -> bool {
        self.inputs.is_empty()
    }
}

/// Training configuration
#[derive(Clone, Debug)]
pub struct TrainingConfig {
    pub epochs: usize,
    pub batch_size: usize,
    pub learning_rate: f64,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            epochs: 100,
            batch_size: 32,
            learning_rate: 0.001,
        }
    }
}

/// Trainer for neural networks
pub struct Trainer {
    pub config: TrainingConfig,
    pub history: Vec<f64>,
}

impl Trainer {
    pub fn new(config: TrainingConfig) -> Self {
        Self {
            config,
            history: Vec::new(),
        }
    }
    
    pub fn train(&mut self, model: &mut NeuralNetwork, dataset: &TrainingDataset) -> Result<(), String> {
        if dataset.is_empty() {
            return Err("Dataset is empty".to_string());
        }
        
        model.learning_rate = self.config.learning_rate;
        self.history.clear();
        
        for epoch in 0..self.config.epochs {
            let mut epoch_loss = 0.0;
            let mut batch_count = 0;
            
            // Mini-batch training
            for batch_start in (0..dataset.len()).step_by(self.config.batch_size) {
                let batch_end = (batch_start + self.config.batch_size).min(dataset.len());
                let batch_inputs = &dataset.inputs[batch_start..batch_end];
                let batch_targets = &dataset.targets[batch_start..batch_end];
                
                let loss = model.train_batch(batch_inputs, batch_targets);
                epoch_loss += loss;
                batch_count += 1;
            }
            
            let avg_loss = epoch_loss / batch_count as f64;
            self.history.push(avg_loss);
            
            if epoch % 10 == 0 {
                println!("Epoch {}/{}: Loss = {:.6}", epoch + 1, self.config.epochs, avg_loss);
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_neural_network() {
        let mut nn = NeuralNetwork::new(&[2, 4, 1]);
        let input = vec![1.0, 0.5];
        let output = nn.forward(&input);
        assert_eq!(output.len(), 1);
    }
    
    #[test]
    fn test_training() {
        let mut nn = NeuralNetwork::new(&[2, 4, 1]);
        let input = vec![1.0, 0.5];
        let target = vec![0.8];
        let loss = nn.train_step(&input, &target);
        assert!(loss >= 0.0);
    }
}
