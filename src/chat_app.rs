use crate::training::{NeuralNetwork, TrainingDataset, Trainer, TrainingConfig};
use eframe::egui;
use std::sync::{Arc, Mutex};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppMode {
    Chat,
    Training,
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub text: String,
    pub is_user: bool,
    pub timestamp: String,
}

pub struct ChatApp {
    // UI State
    mode: AppMode,
    input_text: String,
    messages: Vec<ChatMessage>,
    
    // Training State
    model: Arc<Mutex<NeuralNetwork>>,
    dataset: Arc<Mutex<TrainingDataset>>,
    trainer: Arc<Mutex<Trainer>>,
    is_training: bool,
    training_progress: String,
    
    // Training Configuration
    epochs: String,
    batch_size: String,
    learning_rate: String,
    layer_config: String,
    
    // File upload
    loaded_files: Vec<String>,
    file_path_input: String,
}

impl Default for ChatApp {
    fn default() -> Self {
        Self::new()
    }
}

impl ChatApp {
    pub fn new() -> Self {
        // Default model: input=100, hidden=64, hidden=32, output=100
        let model = NeuralNetwork::new(&[100, 64, 32, 100]);
        let dataset = TrainingDataset::new();
        let trainer = Trainer::new(TrainingConfig::default());
        
        Self {
            mode: AppMode::Chat,
            input_text: String::new(),
            messages: Vec::new(),
            model: Arc::new(Mutex::new(model)),
            dataset: Arc::new(Mutex::new(dataset)),
            trainer: Arc::new(Mutex::new(trainer)),
            is_training: false,
            training_progress: String::new(),
            epochs: "100".to_string(),
            batch_size: "32".to_string(),
            learning_rate: "0.001".to_string(),
            layer_config: "100,64,32,100".to_string(),
            loaded_files: Vec::new(),
            file_path_input: String::new(),
        }
    }
    
    fn add_message(&mut self, text: String, is_user: bool) {
        let timestamp = chrono::Local::now().format("%H:%M:%S").to_string();
        self.messages.push(ChatMessage {
            text,
            is_user,
            timestamp,
        });
    }
    
    fn generate_response(&self, input: &str) -> String {
        // Simple response generation using the model
        let model = self.model.lock().unwrap();
        
        // Convert input to vector (simple character encoding)
        let mut input_vec = vec![0.0; 100];
        for (i, c) in input.chars().enumerate().take(100) {
            input_vec[i] = (c as u32 as f64) / 255.0;
        }
        
        let output = model.forward(&input_vec);
        
        // Convert output back to text
        let response: String = output.iter()
            .take(20)
            .map(|&v| ((v * 255.0).round() as u8 % 26 + 97) as char)
            .collect();
        
        if response.trim().is_empty() {
            "Модель еще не обучена. Переключитесь в режим обучения и загрузите данные.".to_string()
        } else {
            response
        }
    }
    
    fn handle_send(&mut self) {
        if self.input_text.trim().is_empty() {
            return;
        }
        
        let user_input = self.input_text.clone();
        self.add_message(user_input.clone(), true);
        
        // Generate response
        let response = self.generate_response(&user_input);
        self.add_message(response, false);
        
        self.input_text.clear();
    }
    
    fn load_file(&mut self, content: String, filename: String) {
        let mut dataset = self.dataset.lock().unwrap();
        
        // Detect file type and load accordingly
        if filename.ends_with(".txt") {
            // Text file - use for language modeling
            dataset.from_text(&content, 100);
            self.loaded_files.push(format!("{} (text, {} examples)", filename, dataset.len()));
        } else if filename.ends_with(".csv") {
            // CSV file - parse as structured data
            let input_cols = 10; // Default
            let target_cols = 1;
            dataset.from_csv(&content, input_cols, target_cols);
            self.loaded_files.push(format!("{} (csv, {} examples)", filename, dataset.len()));
        } else {
            // Unknown format - try as text
            dataset.from_text(&content, 100);
            self.loaded_files.push(format!("{} (auto, {} examples)", filename, dataset.len()));
        }
        
        self.training_progress = format!("Loaded {} - Total examples: {}", filename, dataset.len());
    }
    
    fn start_training(&mut self) {
        if self.is_training {
            return;
        }
        
        let dataset = self.dataset.lock().unwrap();
        if dataset.is_empty() {
            self.training_progress = "Ошибка: загрузите данные для обучения".to_string();
            return;
        }
        drop(dataset);
        
        // Parse configuration
        let epochs: usize = self.epochs.parse().unwrap_or(100);
        let batch_size: usize = self.batch_size.parse().unwrap_or(32);
        let learning_rate: f64 = self.learning_rate.parse().unwrap_or(0.001);
        
        // Parse layer configuration
        let layers: Vec<usize> = self.layer_config
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        
        if layers.len() < 2 {
            self.training_progress = "Ошибка: укажите минимум 2 слоя (например: 100,64,100)".to_string();
            return;
        }
        
        // Create new model with specified architecture
        let mut model = self.model.lock().unwrap();
        *model = NeuralNetwork::new(&layers);
        drop(model);
        
        // Update trainer config
        let mut trainer = self.trainer.lock().unwrap();
        trainer.config.epochs = epochs;
        trainer.config.batch_size = batch_size;
        trainer.config.learning_rate = learning_rate;
        drop(trainer);
        
        self.is_training = true;
        self.training_progress = "Начинается обучение...".to_string();
        
        // Train in background (simplified - in real app use async)
        let model_clone = Arc::clone(&self.model);
        let dataset_clone = Arc::clone(&self.dataset);
        let trainer_clone = Arc::clone(&self.trainer);
        
        std::thread::spawn(move || {
            let mut model = model_clone.lock().unwrap();
            let dataset = dataset_clone.lock().unwrap();
            let mut trainer = trainer_clone.lock().unwrap();
            
            let _ = trainer.train(&mut model, &dataset);
        });
    }
    
    fn render_chat_mode(&mut self, ui: &mut egui::Ui) {
        // Messages area
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .max_height(ui.available_height() - 100.0)
            .show(ui, |ui| {
                for msg in &self.messages {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        
                        if msg.is_user {
                            ui.add_space(ui.available_width() - 400.0);
                            ui.label(
                                egui::RichText::new(&msg.timestamp)
                                    .small()
                                    .color(egui::Color32::GRAY)
                            );
                            ui.label(
                                egui::RichText::new(&msg.text)
                                    .color(egui::Color32::BLACK)
                            );
                        } else {
                            ui.label(
                                egui::RichText::new(&msg.text)
                                    .color(egui::Color32::DARK_GRAY)
                            );
                            ui.label(
                                egui::RichText::new(&msg.timestamp)
                                    .small()
                                    .color(egui::Color32::GRAY)
                            );
                        }
                    });
                    ui.add_space(8.0);
                }
            });
        
        ui.add_space(20.0);
        ui.separator();
        ui.add_space(10.0);
        
        // Input area
        ui.horizontal(|ui| {
            let text_edit = egui::TextEdit::singleline(&mut self.input_text)
                .hint_text("Введите сообщение...")
                .desired_width(ui.available_width() - 100.0);
            
            let response = ui.add(text_edit);
            
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.handle_send();
                response.request_focus();
            }
            
            if ui.button("Отправить").clicked() {
                self.handle_send();
            }
        });
    }
    
    fn render_training_mode(&mut self, ui: &mut egui::Ui) {
        ui.heading("Конфигурация модели");
        ui.add_space(10.0);
        
        egui::Grid::new("config_grid")
            .num_columns(2)
            .spacing([20.0, 10.0])
            .show(ui, |ui| {
                ui.label("Архитектура слоев:");
                ui.text_edit_singleline(&mut self.layer_config);
                ui.end_row();
                
                ui.label("Эпохи:");
                ui.text_edit_singleline(&mut self.epochs);
                ui.end_row();
                
                ui.label("Размер батча:");
                ui.text_edit_singleline(&mut self.batch_size);
                ui.end_row();
                
                ui.label("Learning rate:");
                ui.text_edit_singleline(&mut self.learning_rate);
                ui.end_row();
            });
        
        ui.add_space(20.0);
        ui.separator();
        ui.add_space(20.0);
        
        ui.heading("Загрузка данных");
        ui.add_space(10.0);
        
        ui.horizontal(|ui| {
            ui.label("Путь к файлу/папке:");
            ui.text_edit_singleline(&mut self.file_path_input);
            
            if ui.button("📁 Загрузить").clicked() {
                let path = PathBuf::from(&self.file_path_input);
                
                if path.is_file() {
                    // Load single file
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        let filename = path.file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("unknown")
                            .to_string();
                        self.load_file(content, filename);
                    } else {
                        self.training_progress = format!("Ошибка: не удалось прочитать файл {}", self.file_path_input);
                    }
                } else if path.is_dir() {
                    // Load directory
                    if let Ok(entries) = std::fs::read_dir(&path) {
                        let mut count = 0;
                        for entry in entries.flatten() {
                            if let Ok(content) = std::fs::read_to_string(entry.path()) {
                                let filename = entry.file_name()
                                    .to_string_lossy()
                                    .to_string();
                                self.load_file(content, filename);
                                count += 1;
                            }
                        }
                        self.training_progress = format!("Загружено {} файлов из папки", count);
                    } else {
                        self.training_progress = format!("Ошибка: не удалось прочитать папку {}", self.file_path_input);
                    }
                } else {
                    self.training_progress = format!("Ошибка: путь не существует {}", self.file_path_input);
                }
            }
        });
        
        ui.add_space(10.0);
        
        if !self.loaded_files.is_empty() {
            ui.label("Загруженные файлы:");
            egui::ScrollArea::vertical()
                .max_height(150.0)
                .show(ui, |ui| {
                    for file in &self.loaded_files {
                        ui.label(format!("• {}", file));
                    }
                });
        }
        
        ui.add_space(20.0);
        ui.separator();
        ui.add_space(20.0);
        
        ui.horizontal(|ui| {
            let button_text = if self.is_training {
                "⏸ Обучается..."
            } else {
                "▶ Начать обучение"
            };
            
            if ui.button(button_text).clicked() && !self.is_training {
                self.start_training();
            }
            
            ui.label(&self.training_progress);
        });
        
        // Show training history
        let trainer = self.trainer.lock().unwrap();
        if !trainer.history.is_empty() {
            ui.add_space(20.0);
            ui.heading("История обучения");
            ui.add_space(10.0);
            
            let last_loss = trainer.history.last().unwrap_or(&0.0);
            ui.label(format!("Последняя ошибка: {:.6}", last_loss));
            ui.label(format!("Эпох пройдено: {}", trainer.history.len()));
            
            // Simple text-based loss display
            if trainer.history.len() > 1 {
                ui.add_space(10.0);
                ui.label("История ошибки (последние 10 эпох):");
                
                let recent: Vec<_> = trainer.history.iter()
                    .rev()
                    .take(10)
                    .rev()
                    .collect();
                
                for (i, loss) in recent.iter().enumerate() {
                    let epoch = trainer.history.len() - recent.len() + i + 1;
                    ui.label(format!("  Эпоха {}: {:.6}", epoch, loss));
                }
            }
        }
    }
}

impl eframe::App for ChatApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Style - minimal white theme
        let mut style = (*ctx.style()).clone();
        style.visuals = egui::Visuals::light();
        style.visuals.window_fill = egui::Color32::WHITE;
        style.visuals.panel_fill = egui::Color32::WHITE;
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        ctx.set_style(style);
        
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                ui.heading(
                    egui::RichText::new("🤖 CrimeAI Assistant")
                        .size(24.0)
                        .color(egui::Color32::BLACK)
                );
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(20.0);
                    
                    ui.selectable_value(&mut self.mode, AppMode::Training, "🎓 Обучение");
                    ui.selectable_value(&mut self.mode, AppMode::Chat, "💬 Разговор");
                });
            });
            ui.add_space(10.0);
        });
        
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(20.0);
            
            match self.mode {
                AppMode::Chat => self.render_chat_mode(ui),
                AppMode::Training => self.render_training_mode(ui),
            }
            
            ui.add_space(20.0);
        });
        
        // Check if training is done
        if self.is_training {
            let trainer = self.trainer.lock().unwrap();
            if !trainer.history.is_empty() {
                let progress = trainer.history.len();
                let total = trainer.config.epochs;
                
                if progress >= total {
                    drop(trainer);
                    self.is_training = false;
                    self.training_progress = format!("Обучение завершено! Итоговая ошибка: {:.6}", 
                        self.trainer.lock().unwrap().history.last().unwrap_or(&0.0));
                } else {
                    drop(trainer);
                    self.training_progress = format!("Обучение: {}/{} эпох", progress, total);
                    ctx.request_repaint();
                }
            } else {
                ctx.request_repaint();
            }
        }
    }
}
