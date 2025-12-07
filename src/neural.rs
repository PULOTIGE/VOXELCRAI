use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Neural network layer with FP64 precision
#[derive(Clone, Serialize, Deserialize)]
pub struct Layer {
    pub weights: Vec<Vec<f64>>,
    pub biases: Vec<f64>,
    pub input_size: usize,
    pub output_size: usize,
}

impl Layer {
    pub fn new(input_size: usize, output_size: usize) -> Self {
        let mut rng = rand::thread_rng();
        let scale = (2.0 / input_size as f64).sqrt();
        
        let weights = (0..output_size)
            .map(|_| {
                (0..input_size)
                    .map(|_| rng.gen::<f64>() * scale - scale / 2.0)
                    .collect()
            })
            .collect();
        
        let biases = (0..output_size).map(|_| 0.0).collect();
        
        Self {
            weights,
            biases,
            input_size,
            output_size,
        }
    }
    
    pub fn forward(&self, input: &[f64]) -> Vec<f64> {
        assert_eq!(input.len(), self.input_size, "Input size mismatch");
        
        self.weights
            .iter()
            .zip(&self.biases)
            .map(|(w, b)| {
                let sum: f64 = w.iter().zip(input).map(|(wi, xi)| wi * xi).sum();
                sum + b
            })
            .collect()
    }
    
    pub fn backward(&mut self, input: &[f64], grad_output: &[f64], learning_rate: f64) -> Vec<f64> {
        let mut grad_input = vec![0.0; self.input_size];
        
        for (i, grad_out) in grad_output.iter().enumerate() {
            // Update biases
            self.biases[i] -= learning_rate * grad_out;
            
            // Update weights and compute gradient for input
            for (j, input_val) in input.iter().enumerate() {
                self.weights[i][j] -= learning_rate * grad_out * input_val;
                grad_input[j] += grad_out * self.weights[i][j];
            }
        }
        
        grad_input
    }
}

/// Activation functions
pub fn relu(x: f64) -> f64 {
    x.max(0.0)
}

pub fn relu_derivative(x: f64) -> f64 {
    if x > 0.0 { 1.0 } else { 0.0 }
}

pub fn tanh_activation(x: f64) -> f64 {
    x.tanh()
}

pub fn tanh_derivative(x: f64) -> f64 {
    let t = x.tanh();
    1.0 - t * t
}

pub fn softmax(x: &[f64]) -> Vec<f64> {
    let max = x.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let exp_sum: f64 = x.iter().map(|&xi| (xi - max).exp()).sum();
    x.iter().map(|&xi| (xi - max).exp() / exp_sum).collect()
}

/// Neural Network with multiple layers (FP64)
#[derive(Clone, Serialize, Deserialize)]
pub struct NeuralNetwork {
    pub layers: Vec<Layer>,
    pub learning_rate: f64,
    pub vocab_size: usize,
    pub embedding_dim: usize,
    pub embeddings: Vec<Vec<f64>>, // Token embeddings
}

impl NeuralNetwork {
    pub fn new(vocab_size: usize, embedding_dim: usize, hidden_sizes: Vec<usize>) -> Self {
        let mut rng = rand::thread_rng();
        
        // Initialize embeddings
        let embeddings = (0..vocab_size)
            .map(|_| {
                (0..embedding_dim)
                    .map(|_| rng.gen::<f64>() * 0.1 - 0.05)
                    .collect()
            })
            .collect();
        
        // Create layers
        let mut layers = Vec::new();
        let mut prev_size = embedding_dim;
        
        for &size in &hidden_sizes {
            layers.push(Layer::new(prev_size, size));
            prev_size = size;
        }
        
        // Output layer (back to vocab size for next token prediction)
        layers.push(Layer::new(prev_size, vocab_size));
        
        Self {
            layers,
            learning_rate: 0.001,
            vocab_size,
            embedding_dim,
            embeddings,
        }
    }
    
    pub fn forward(&self, token_ids: &[usize]) -> Vec<f64> {
        // Average embeddings
        let mut input: Vec<f64> = vec![0.0; self.embedding_dim];
        for &token_id in token_ids {
            if token_id < self.vocab_size {
                for (i, &emb) in self.embeddings[token_id].iter().enumerate() {
                    input[i] += emb;
                }
            }
        }
        
        let count = token_ids.len().max(1) as f64;
        for val in &mut input {
            *val /= count;
        }
        
        // Forward through layers with activation
        let mut output = input;
        for (i, layer) in self.layers.iter().enumerate() {
            output = layer.forward(&output);
            
            // Apply activation (tanh for hidden layers, softmax for output)
            if i < self.layers.len() - 1 {
                output = output.iter().map(|&x| tanh_activation(x)).collect();
            }
        }
        
        // Softmax for output layer
        softmax(&output)
    }
    
    pub fn train(&mut self, training_data: &[(Vec<usize>, usize)], epochs: usize) -> Vec<f64> {
        let mut loss_history = Vec::new();
        
        for epoch in 0..epochs {
            let mut total_loss = 0.0;
            
            for (input_tokens, target_token) in training_data {
                // Forward pass
                let output = self.forward(input_tokens);
                
                // Compute loss (cross-entropy)
                let loss = -output[*target_token].ln().max(-10.0);
                total_loss += loss;
                
                // Backward pass (simplified)
                let mut grad = output.clone();
                grad[*target_token] -= 1.0; // Gradient of cross-entropy + softmax
                
                // Backpropagate through layers
                self.backpropagate(input_tokens, &grad);
            }
            
            let avg_loss = total_loss / training_data.len() as f64;
            loss_history.push(avg_loss);
            
            if epoch % 10 == 0 {
                println!("Epoch {}/{}, Loss: {:.6}", epoch, epochs, avg_loss);
            }
        }
        
        loss_history
    }
    
    fn backpropagate(&mut self, input_tokens: &[usize], grad_output: &[f64]) {
        // Average input embeddings
        let mut input: Vec<f64> = vec![0.0; self.embedding_dim];
        for &token_id in input_tokens {
            if token_id < self.vocab_size {
                for (i, &emb) in self.embeddings[token_id].iter().enumerate() {
                    input[i] += emb;
                }
            }
        }
        
        let count = input_tokens.len().max(1) as f64;
        for val in &mut input {
            *val /= count;
        }
        
        // Store activations for each layer
        let mut activations = vec![input.clone()];
        let mut current = input;
        
        for (i, layer) in self.layers.iter().enumerate() {
            current = layer.forward(&current);
            if i < self.layers.len() - 1 {
                current = current.iter().map(|&x| tanh_activation(x)).collect();
            }
            activations.push(current.clone());
        }
        
        // Backward pass through layers
        let mut grad = grad_output.to_vec();
        
        for i in (0..self.layers.len()).rev() {
            let input_activation = &activations[i];
            
            // Apply activation derivative (for hidden layers)
            if i < self.layers.len() - 1 {
                for (j, g) in grad.iter_mut().enumerate() {
                    *g *= tanh_derivative(activations[i + 1][j]);
                }
            }
            
            grad = self.layers[i].backward(input_activation, &grad, self.learning_rate);
        }
        
        // Update embeddings
        for &token_id in input_tokens {
            if token_id < self.vocab_size {
                for (i, g) in grad.iter().enumerate().take(self.embedding_dim) {
                    self.embeddings[token_id][i] -= self.learning_rate * g / count;
                }
            }
        }
    }
    
    pub fn generate(&self, input_tokens: &[usize], max_length: usize) -> Vec<usize> {
        let mut result = input_tokens.to_vec();
        
        for _ in 0..max_length {
            let output = self.forward(&result);
            
            // Sample from output distribution
            let next_token = sample_from_distribution(&output);
            result.push(next_token);
        }
        
        result
    }
    
    pub fn save(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string(self)?;
        fs::write(path, json)?;
        Ok(())
    }
    
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let json = fs::read_to_string(path)?;
        let network = serde_json::from_str(&json)?;
        Ok(network)
    }
}

fn sample_from_distribution(probs: &[f64]) -> usize {
    let mut rng = rand::thread_rng();
    let r: f64 = rng.gen();
    let mut cumsum = 0.0;
    
    for (i, &p) in probs.iter().enumerate() {
        cumsum += p;
        if r < cumsum {
            return i;
        }
    }
    
    probs.len() - 1
}

/// Simple tokenizer
#[derive(Clone, Serialize, Deserialize)]
pub struct Tokenizer {
    pub vocab: Vec<String>,
    pub token_to_id: std::collections::HashMap<String, usize>,
}

impl Tokenizer {
    pub fn new() -> Self {
        let vocab = vec!["<PAD>".to_string(), "<UNK>".to_string(), "<START>".to_string(), "<END>".to_string()];
        let mut token_to_id = std::collections::HashMap::new();
        for (i, token) in vocab.iter().enumerate() {
            token_to_id.insert(token.clone(), i);
        }
        
        Self { vocab, token_to_id }
    }
    
    pub fn add_text(&mut self, text: &str) {
        for word in text.split_whitespace() {
            let word_lower = word.to_lowercase();
            if !self.token_to_id.contains_key(&word_lower) {
                let id = self.vocab.len();
                self.vocab.push(word_lower.clone());
                self.token_to_id.insert(word_lower, id);
            }
        }
    }
    
    pub fn encode(&self, text: &str) -> Vec<usize> {
        let mut tokens = vec![self.token_to_id["<START>"]];
        
        for word in text.split_whitespace() {
            let word_lower = word.to_lowercase();
            let id = self.token_to_id.get(&word_lower).copied().unwrap_or(self.token_to_id["<UNK>"]);
            tokens.push(id);
        }
        
        tokens.push(self.token_to_id["<END>"]);
        tokens
    }
    
    pub fn decode(&self, token_ids: &[usize]) -> String {
        token_ids
            .iter()
            .filter_map(|&id| {
                if id < self.vocab.len() && id > 3 { // Skip special tokens
                    Some(self.vocab[id].clone())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl Default for Tokenizer {
    fn default() -> Self {
        Self::new()
    }
}
