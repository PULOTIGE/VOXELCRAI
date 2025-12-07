use crate::neural::{NeuralNetwork, Tokenizer};
use eframe::egui;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct Message {
    pub content: String,
    pub is_user: bool,
    pub timestamp: String,
}

#[derive(PartialEq, Clone, Copy)]
pub enum AppMode {
    Conversation,
    Training,
}

pub struct ChatUI {
    // Chat state
    pub messages: Vec<Message>,
    pub input_text: String,
    
    // Neural network
    pub network: Arc<Mutex<NeuralNetwork>>,
    pub tokenizer: Arc<Mutex<Tokenizer>>,
    
    // Training state
    pub mode: AppMode,
    pub training_data: Vec<String>,
    pub training_in_progress: bool,
    pub training_progress: f64,
    pub training_loss: Vec<f64>,
    
    // File upload
    pub selected_files: Vec<PathBuf>,
    pub file_content: String,
    pub file_path_input: String,
    
    // UI state
    pub scroll_to_bottom: bool,
    pub epochs: usize,
    pub show_training_stats: bool,
}

impl ChatUI {
    pub fn new() -> Self {
        // Initialize with a small network
        let vocab_size = 1000;
        let embedding_dim = 128;
        let hidden_sizes = vec![256, 128];
        
        let network = NeuralNetwork::new(vocab_size, embedding_dim, hidden_sizes);
        let tokenizer = Tokenizer::new();
        
        // Add some initial vocabulary
        let mut tok = tokenizer.clone();
        tok.add_text("привет как дела что нового");
        tok.add_text("хорошо отлично спасибо здравствуй");
        tok.add_text("обучение тренировка модель нейросеть");
        
        Self {
            messages: vec![Message {
                content: "Привет! Я готов к разговору и обучению. Выбери режим выше.".to_string(),
                is_user: false,
                timestamp: Self::current_timestamp(),
            }],
            input_text: String::new(),
            network: Arc::new(Mutex::new(network)),
            tokenizer: Arc::new(Mutex::new(tok)),
            mode: AppMode::Conversation,
            training_data: Vec::new(),
            training_in_progress: false,
            training_progress: 0.0,
            training_loss: Vec::new(),
            selected_files: Vec::new(),
            file_content: String::new(),
            file_path_input: String::new(),
            scroll_to_bottom: false,
            epochs: 100,
            show_training_stats: false,
        }
    }
    
    fn current_timestamp() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let hours = (now / 3600) % 24;
        let minutes = (now / 60) % 60;
        format!("{:02}:{:02}", hours, minutes)
    }
    
    pub fn send_message(&mut self) {
        if self.input_text.trim().is_empty() {
            return;
        }
        
        let user_message = self.input_text.clone();
        self.messages.push(Message {
            content: user_message.clone(),
            is_user: true,
            timestamp: Self::current_timestamp(),
        });
        
        match self.mode {
            AppMode::Conversation => {
                // Generate response using neural network
                let response = self.generate_response(&user_message);
                self.messages.push(Message {
                    content: response,
                    is_user: false,
                    timestamp: Self::current_timestamp(),
                });
            }
            AppMode::Training => {
                // Add to training data
                self.training_data.push(user_message.clone());
                self.messages.push(Message {
                    content: format!("Добавлено в обучающие данные. Всего примеров: {}", self.training_data.len()),
                    is_user: false,
                    timestamp: Self::current_timestamp(),
                });
            }
        }
        
        self.input_text.clear();
        self.scroll_to_bottom = true;
    }
    
    fn generate_response(&self, input: &str) -> String {
        let tokenizer = self.tokenizer.lock().unwrap();
        let network = self.network.lock().unwrap();
        
        // Encode input
        let tokens = tokenizer.encode(input);
        
        // Generate response (simple approach: predict next few tokens)
        let generated_tokens = network.generate(&tokens, 10);
        
        // Decode
        let response = tokenizer.decode(&generated_tokens);
        
        if response.is_empty() {
            "Я обучаюсь понимать тебя лучше. Продолжай общаться со мной!".to_string()
        } else {
            response
        }
    }
    
    pub fn start_training(&mut self) {
        if self.training_data.is_empty() && self.file_content.is_empty() {
            self.messages.push(Message {
                content: "Нет данных для обучения! Добавь примеры или загрузи файлы.".to_string(),
                is_user: false,
                timestamp: Self::current_timestamp(),
            });
            return;
        }
        
        self.training_in_progress = true;
        self.messages.push(Message {
            content: format!("Начинаю обучение на {} примерах (FP64)...", self.training_data.len()),
            is_user: false,
            timestamp: Self::current_timestamp(),
        });
        
        // Prepare training data
        let mut tokenizer = self.tokenizer.lock().unwrap();
        
        // Add file content to training data
        if !self.file_content.is_empty() {
            for line in self.file_content.lines() {
                if !line.trim().is_empty() {
                    self.training_data.push(line.to_string());
                    tokenizer.add_text(line);
                }
            }
        }
        
        // Add all words to tokenizer
        for text in &self.training_data {
            tokenizer.add_text(text);
        }
        
        // Prepare training pairs
        let mut training_pairs = Vec::new();
        for text in &self.training_data {
            let tokens = tokenizer.encode(text);
            for i in 0..tokens.len().saturating_sub(1) {
                let context = tokens[..=i].to_vec();
                let target = tokens[i + 1];
                training_pairs.push((context, target));
            }
        }
        
        drop(tokenizer);
        
        // Train network
        let mut network = self.network.lock().unwrap();
        self.training_loss = network.train(&training_pairs, self.epochs);
        drop(network);
        
        self.training_in_progress = false;
        self.training_progress = 100.0;
        
        let final_loss = self.training_loss.last().copied().unwrap_or(0.0);
        self.messages.push(Message {
            content: format!("✓ Обучение завершено! Финальная ошибка: {:.6}", final_loss),
            is_user: false,
            timestamp: Self::current_timestamp(),
        });
        
        self.scroll_to_bottom = true;
    }
    
    pub fn load_file(&mut self, path: PathBuf) {
        match std::fs::read_to_string(&path) {
            Ok(content) => {
                self.file_content = content.clone();
                self.selected_files.push(path.clone());
                
                let lines = content.lines().count();
                self.messages.push(Message {
                    content: format!("✓ Загружен файл: {:?} ({} строк)", path.file_name().unwrap(), lines),
                    is_user: false,
                    timestamp: Self::current_timestamp(),
                });
                
                self.scroll_to_bottom = true;
            }
            Err(e) => {
                self.messages.push(Message {
                    content: format!("✗ Ошибка загрузки файла: {}", e),
                    is_user: false,
                    timestamp: Self::current_timestamp(),
                });
            }
        }
    }
    
    pub fn save_model(&self) {
        let network = self.network.lock().unwrap();
        let tokenizer = self.tokenizer.lock().unwrap();
        
        if let Err(e) = network.save(std::path::Path::new("model.json")) {
            eprintln!("Error saving model: {}", e);
        }
        
        if let Err(e) = serde_json::to_writer(
            std::fs::File::create("tokenizer.json").unwrap(),
            &*tokenizer,
        ) {
            eprintln!("Error saving tokenizer: {}", e);
        }
    }
    
    pub fn load_model(&mut self) {
        if let Ok(network) = NeuralNetwork::load(std::path::Path::new("model.json")) {
            *self.network.lock().unwrap() = network;
            
            if let Ok(file) = std::fs::File::open("tokenizer.json") {
                if let Ok(tokenizer) = serde_json::from_reader(file) {
                    *self.tokenizer.lock().unwrap() = tokenizer;
                }
            }
            
            self.messages.push(Message {
                content: "✓ Модель загружена успешно!".to_string(),
                is_user: false,
                timestamp: Self::current_timestamp(),
            });
            self.scroll_to_bottom = true;
        }
    }
}

impl eframe::App for ChatUI {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Set white theme
        let mut style = (*ctx.style()).clone();
        style.visuals = egui::Visuals::light();
        style.visuals.window_fill = egui::Color32::from_rgb(255, 255, 255);
        style.visuals.panel_fill = egui::Color32::from_rgb(250, 250, 250);
        ctx.set_style(style);
        
        // Top panel: Mode selection and controls
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading("🤖 CrimeaAI Chat");
                
                ui.separator();
                
                ui.label("Режим:");
                ui.selectable_value(&mut self.mode, AppMode::Conversation, "💬 Разговор");
                ui.selectable_value(&mut self.mode, AppMode::Training, "📚 Обучение");
                
                ui.separator();
                
                // File path input
                ui.label("Файл:");
                ui.add_sized(
                    [200.0, 20.0],
                    egui::TextEdit::singleline(&mut self.file_path_input)
                        .hint_text("/path/to/file.txt")
                );
                
                if ui.button("📁 Загрузить").clicked() {
                    if !self.file_path_input.is_empty() {
                        self.load_file(PathBuf::from(self.file_path_input.clone()));
                    }
                }
                
                // Training button (only in training mode)
                if self.mode == AppMode::Training {
                    if ui.button("🚀 Начать обучение").clicked() && !self.training_in_progress {
                        self.start_training();
                    }
                    
                    ui.label(format!("Эпохи: {}", self.epochs));
                    if ui.button("−").clicked() && self.epochs > 10 {
                        self.epochs -= 10;
                    }
                    if ui.button("+").clicked() {
                        self.epochs += 10;
                    }
                }
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("💾 Сохранить").clicked() {
                        self.save_model();
                    }
                    if ui.button("📂 Загрузить").clicked() {
                        self.load_model();
                    }
                    
                    ui.checkbox(&mut self.show_training_stats, "📊 Статистика");
                });
            });
            ui.add_space(8.0);
        });
        
        // Side panel: Training stats (if enabled)
        if self.show_training_stats {
            egui::SidePanel::right("stats_panel")
                .default_width(300.0)
                .show(ctx, |ui| {
                    ui.heading("Статистика обучения");
                    ui.separator();
                    
                    let network = self.network.lock().unwrap();
                    let tokenizer = self.tokenizer.lock().unwrap();
                    
                    ui.label(format!("Размер словаря: {}", tokenizer.vocab.len()));
                    ui.label(format!("Размерность эмбеддингов: {}", network.embedding_dim));
                    ui.label(format!("Количество слоёв: {}", network.layers.len()));
                    ui.label(format!("Точность: FP64"));
                    
                    ui.separator();
                    ui.label(format!("Примеров для обучения: {}", self.training_data.len()));
                    
                    if !self.training_loss.is_empty() {
                        ui.separator();
                        ui.label("История потерь:");
                        
                        // Display last 10 loss values as text
                        let recent_losses: Vec<f64> = self.training_loss.iter()
                            .rev()
                            .take(10)
                            .copied()
                            .collect();
                        
                        for (i, loss) in recent_losses.iter().rev().enumerate() {
                            let epoch = self.training_loss.len() - recent_losses.len() + i;
                            ui.label(format!("  Эпоха {}: {:.6}", epoch, loss));
                        }
                        
                        if let Some(&last_loss) = self.training_loss.last() {
                            ui.separator();
                            ui.label(format!("Текущая ошибка: {:.6}", last_loss));
                        }
                        
                        // Show progress bar
                        ui.separator();
                        let progress = self.training_loss.len() as f32 / self.epochs as f32;
                        ui.add(egui::ProgressBar::new(progress).text(format!("{:.0}%", progress * 100.0)));
                    }
                    
                    drop(network);
                    drop(tokenizer);
                });
        }
        
        // Central panel: Chat messages
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    ui.add_space(10.0);
                    
                    // Display messages
                    for msg in &self.messages {
                        ui.horizontal(|ui| {
                            if msg.is_user {
                                ui.add_space(50.0);
                            }
                            
                            let bg_color = if msg.is_user {
                                egui::Color32::from_rgb(230, 240, 255)
                            } else {
                                egui::Color32::from_rgb(245, 245, 245)
                            };
                            
                            egui::Frame::none()
                                .fill(bg_color)
                                .rounding(8.0)
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new(&msg.content)
                                                .size(14.0)
                                                .color(egui::Color32::from_rgb(30, 30, 30))
                                        );
                                        ui.label(
                                            egui::RichText::new(&msg.timestamp)
                                                .size(10.0)
                                                .color(egui::Color32::from_rgb(150, 150, 150))
                                        );
                                    });
                                });
                            
                            if !msg.is_user {
                                ui.add_space(50.0);
                            }
                        });
                        
                        ui.add_space(8.0);
                    }
                    
                    // Training progress indicator
                    if self.training_in_progress {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Обучение в процессе... (FP64)");
                        });
                    }
                    
                    if self.scroll_to_bottom {
                        ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                        self.scroll_to_bottom = false;
                    }
                });
        });
        
        // Bottom panel: Input
        egui::TopBottomPanel::bottom("input_panel").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let input_response = ui.add_sized(
                    [ui.available_width() - 80.0, 32.0],
                    egui::TextEdit::singleline(&mut self.input_text)
                        .hint_text(match self.mode {
                            AppMode::Conversation => "Напиши сообщение...",
                            AppMode::Training => "Добавь пример для обучения...",
                        })
                        .font(egui::FontId::proportional(14.0))
                );
                
                if input_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.send_message();
                    input_response.request_focus();
                }
                
                let send_button = ui.add_sized(
                    [70.0, 32.0],
                    egui::Button::new(
                        egui::RichText::new(match self.mode {
                            AppMode::Conversation => "Отправить",
                            AppMode::Training => "Добавить",
                        })
                        .size(13.0)
                    )
                );
                
                if send_button.clicked() {
                    self.send_message();
                    input_response.request_focus();
                }
            });
            ui.add_space(8.0);
        });
    }
}
