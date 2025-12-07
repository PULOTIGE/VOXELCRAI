use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// AI Model with FP64 precision for training
#[derive(Clone, Serialize, Deserialize)]
pub struct AIModel {
    /// Weight matrices in FP64 for high precision training
    pub weights: Vec<Vec<f64>>,
    /// Biases in FP64
    pub biases: Vec<f64>,
    /// Vocabulary mapping
    pub vocabulary: HashMap<String, usize>,
    /// Reverse vocabulary for generation
    pub reverse_vocab: HashMap<usize, String>,
    /// Training data
    pub training_data: Vec<TrainingExample>,
    /// Model hyperparameters
    pub learning_rate: f64,
    pub hidden_size: usize,
    pub vocab_size: usize,
    /// Training statistics
    pub epochs_trained: usize,
    pub total_loss: f64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TrainingExample {
    pub input: String,
    pub output: String,
    pub context: Vec<String>,
}

impl AIModel {
    pub fn new(hidden_size: usize) -> Self {
        Self {
            weights: vec![vec![0.0; hidden_size]; hidden_size],
            biases: vec![0.0; hidden_size],
            vocabulary: HashMap::new(),
            reverse_vocab: HashMap::new(),
            training_data: Vec::new(),
            learning_rate: 0.01,
            hidden_size,
            vocab_size: 0,
            epochs_trained: 0,
            total_loss: 0.0,
        }
    }

    /// Add text to training data
    pub fn add_training_text(&mut self, text: String) {
        // Split text into sentences
        let sentences: Vec<&str> = text.split(&['.', '!', '?', '\n'][..])
            .filter(|s| !s.trim().is_empty())
            .collect();

        for (i, sentence) in sentences.iter().enumerate() {
            let trimmed = sentence.trim().to_string();
            if trimmed.len() > 5 {
                // Create context from previous sentences
                let context: Vec<String> = if i > 0 {
                    sentences[i.saturating_sub(2)..i]
                        .iter()
                        .map(|s| s.trim().to_string())
                        .collect()
                } else {
                    Vec::new()
                };

                // Add as training example
                self.training_data.push(TrainingExample {
                    input: if i > 0 {
                        sentences[i - 1].trim().to_string()
                    } else {
                        "".to_string()
                    },
                    output: trimmed,
                    context,
                });

                // Update vocabulary
                self.update_vocabulary(sentence);
            }
        }
    }

    /// Load training data from file
    pub fn load_from_file(&mut self, path: &Path) -> Result<(), String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Ошибка чтения файла: {}", e))?;
        
        self.add_training_text(content);
        Ok(())
    }

    /// Update vocabulary with new text
    fn update_vocabulary(&mut self, text: &str) {
        let words: Vec<String> = text
            .split_whitespace()
            .map(|w| w.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric()).to_string())
            .filter(|w| !w.is_empty())
            .collect();

        for word in words {
            if !self.vocabulary.contains_key(&word) {
                let idx = self.vocab_size;
                self.vocabulary.insert(word.clone(), idx);
                self.reverse_vocab.insert(idx, word);
                self.vocab_size += 1;
            }
        }

        // Reinitialize weights if vocabulary changed
        if self.vocab_size > self.weights.len() {
            self.initialize_weights();
        }
    }

    /// Initialize weights with Xavier initialization
    fn initialize_weights(&mut self) {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        let limit = (6.0_f64 / (self.vocab_size + self.hidden_size) as f64).sqrt();
        
        self.weights = vec![vec![0.0; self.hidden_size]; self.vocab_size.max(1)];
        for i in 0..self.weights.len() {
            for j in 0..self.weights[i].len() {
                self.weights[i][j] = rng.gen_range(-limit..limit);
            }
        }

        self.biases = vec![0.0; self.hidden_size];
        for bias in &mut self.biases {
            *bias = rng.gen_range(-limit..limit);
        }
    }

    /// Train model on current data (one epoch)
    pub fn train_epoch(&mut self) {
        if self.training_data.is_empty() {
            return;
        }

        let mut epoch_loss = 0.0;
        
        // Clone training examples to avoid borrow checker issues
        let examples: Vec<(String, String)> = self.training_data.iter()
            .map(|ex| (ex.input.clone(), ex.output.clone()))
            .collect();
        
        for (input, output) in examples {
            // Simple training: update weights based on input-output pairs
            let loss = self.forward_backward(&input, &output);
            epoch_loss += loss;
        }

        self.total_loss += epoch_loss;
        self.epochs_trained += 1;
    }

    /// Forward-backward pass with FP64 precision
    fn forward_backward(&mut self, input: &str, target: &str) -> f64 {
        // Tokenize input and target
        let input_tokens = self.tokenize(input);
        let target_tokens = self.tokenize(target);

        if input_tokens.is_empty() || target_tokens.is_empty() {
            return 0.0;
        }

        // Simple loss calculation based on token overlap
        let mut loss = 0.0;
        
        // Calculate embedding for input
        let input_embedding = self.embed_tokens(&input_tokens);
        let target_embedding = self.embed_tokens(&target_tokens);

        // Calculate MSE loss
        for i in 0..input_embedding.len().min(target_embedding.len()) {
            let diff = input_embedding[i] - target_embedding[i];
            loss += diff * diff;
        }

        // Gradient descent update (simplified)
        for token_idx in input_tokens {
            if token_idx < self.weights.len() {
                for j in 0..self.hidden_size.min(self.weights[token_idx].len()) {
                    // Simple gradient update
                    self.weights[token_idx][j] -= self.learning_rate * loss / self.training_data.len() as f64;
                }
            }
        }

        loss
    }

    /// Tokenize text to vocabulary indices
    fn tokenize(&self, text: &str) -> Vec<usize> {
        text.split_whitespace()
            .filter_map(|word| {
                let clean_word = word.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric()).to_string();
                self.vocabulary.get(&clean_word).copied()
            })
            .collect()
    }

    /// Embed tokens into hidden space
    fn embed_tokens(&self, tokens: &[usize]) -> Vec<f64> {
        let mut embedding = vec![0.0; self.hidden_size];
        
        for &token_idx in tokens {
            if token_idx < self.weights.len() {
                for (i, weight) in self.weights[token_idx].iter().enumerate() {
                    if i < embedding.len() {
                        embedding[i] += weight;
                    }
                }
            }
        }

        // Average
        let count = tokens.len().max(1) as f64;
        for val in &mut embedding {
            *val /= count;
        }

        embedding
    }

    /// Generate response based on input
    pub fn generate_response(&self, input: &str) -> String {
        if self.training_data.is_empty() {
            return "Модель еще не обучена. Загрузите данные для обучения.".to_string();
        }

        // Find most relevant training example
        let input_lower = input.to_lowercase();
        let input_tokens = self.tokenize(&input_lower);
        
        if input_tokens.is_empty() {
            return self.get_random_response();
        }

        let input_embedding = self.embed_tokens(&input_tokens);

        // Find best matching training example
        let mut best_similarity = f64::NEG_INFINITY;
        let mut best_response = String::new();

        for example in &self.training_data {
            let example_tokens = self.tokenize(&example.input);
            if example_tokens.is_empty() {
                continue;
            }
            
            let example_embedding = self.embed_tokens(&example_tokens);
            
            // Calculate cosine similarity
            let similarity = self.cosine_similarity(&input_embedding, &example_embedding);
            
            if similarity > best_similarity {
                best_similarity = similarity;
                best_response = example.output.clone();
            }
        }

        if best_response.is_empty() {
            self.get_random_response()
        } else {
            best_response
        }
    }

    /// Calculate cosine similarity between two vectors
    fn cosine_similarity(&self, a: &[f64], b: &[f64]) -> f64 {
        let mut dot_product = 0.0;
        let mut norm_a = 0.0;
        let mut norm_b = 0.0;

        for i in 0..a.len().min(b.len()) {
            dot_product += a[i] * b[i];
            norm_a += a[i] * a[i];
            norm_b += b[i] * b[i];
        }

        if norm_a == 0.0 || norm_b == 0.0 {
            return 0.0;
        }

        dot_product / (norm_a.sqrt() * norm_b.sqrt())
    }

    /// Get random response from training data
    fn get_random_response(&self) -> String {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        if self.training_data.is_empty() {
            return "Я еще учусь. Пожалуйста, добавьте данные для обучения.".to_string();
        }

        let idx = rng.gen_range(0..self.training_data.len());
        self.training_data[idx].output.clone()
    }

    /// Get model statistics
    pub fn get_stats(&self) -> ModelStats {
        ModelStats {
            vocab_size: self.vocab_size,
            training_examples: self.training_data.len(),
            epochs_trained: self.epochs_trained,
            average_loss: if self.epochs_trained > 0 {
                self.total_loss / self.epochs_trained as f64
            } else {
                0.0
            },
            hidden_size: self.hidden_size,
            learning_rate: self.learning_rate,
        }
    }

    /// Save model to file
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Ошибка сериализации: {}", e))?;
        
        fs::write(path, json)
            .map_err(|e| format!("Ошибка записи файла: {}", e))?;
        
        Ok(())
    }

    /// Load model from file
    pub fn load(path: &Path) -> Result<Self, String> {
        let json = fs::read_to_string(path)
            .map_err(|e| format!("Ошибка чтения файла: {}", e))?;
        
        let model: AIModel = serde_json::from_str(&json)
            .map_err(|e| format!("Ошибка десериализации: {}", e))?;
        
        Ok(model)
    }
}

#[derive(Clone)]
pub struct ModelStats {
    pub vocab_size: usize,
    pub training_examples: usize,
    pub epochs_trained: usize,
    pub average_loss: f64,
    pub hidden_size: usize,
    pub learning_rate: f64,
}

impl Default for AIModel {
    fn default() -> Self {
        Self::new(128) // Default hidden size
    }
}
