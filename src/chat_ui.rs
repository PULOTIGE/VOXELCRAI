use crate::ai::{AIModel, ModelStats};
use eframe::egui;
use std::path::PathBuf;

#[derive(Clone)]
pub struct ChatMessage {
    pub text: String,
    pub is_user: bool,
    pub timestamp: String,
}

#[derive(PartialEq, Clone)]
pub enum AppMode {
    Chat,
    Training,
}

pub struct ChatUI {
    /// AI Model
    pub model: AIModel,
    
    /// Chat history
    pub messages: Vec<ChatMessage>,
    
    /// Current input text
    pub input_text: String,
    
    /// Current mode (Chat/Training)
    pub mode: AppMode,
    
    /// Training text input
    pub training_input: String,
    
    /// Loaded files
    pub loaded_files: Vec<PathBuf>,
    
    /// Training status
    pub is_training: bool,
    pub training_progress: f32,
    
    /// Model stats
    pub stats: ModelStats,
    
    /// File dialog state
    pub show_file_dialog: bool,
}

impl ChatUI {
    pub fn new() -> Self {
        let model = AIModel::new(256); // Larger hidden size for better quality
        let stats = model.get_stats();
        
        Self {
            model,
            messages: vec![
                ChatMessage {
                    text: "Привет! Я готов к обучению и общению. Загрузите файлы для обучения или начните диалог.".to_string(),
                    is_user: false,
                    timestamp: Self::get_timestamp(),
                }
            ],
            input_text: String::new(),
            mode: AppMode::Chat,
            training_input: String::new(),
            loaded_files: Vec::new(),
            is_training: false,
            training_progress: 0.0,
            stats,
            show_file_dialog: false,
        }
    }

    fn get_timestamp() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let duration = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap();
        let secs = duration.as_secs();
        let hours = (secs / 3600) % 24;
        let minutes = (secs / 60) % 60;
        format!("{:02}:{:02}", hours, minutes)
    }

    pub fn send_message(&mut self, text: String) {
        if text.trim().is_empty() {
            return;
        }

        // Add user message
        self.messages.push(ChatMessage {
            text: text.clone(),
            is_user: true,
            timestamp: Self::get_timestamp(),
        });

        // Generate response
        let response = self.model.generate_response(&text);
        
        // Add bot response
        self.messages.push(ChatMessage {
            text: response,
            is_user: false,
            timestamp: Self::get_timestamp(),
        });

        self.input_text.clear();
    }

    pub fn add_training_data(&mut self, text: String) {
        if text.trim().is_empty() {
            return;
        }

        self.model.add_training_text(text.clone());
        self.stats = self.model.get_stats();
        
        self.messages.push(ChatMessage {
            text: format!("✓ Добавлено {} символов для обучения. Всего примеров: {}", 
                text.len(), self.stats.training_examples),
            is_user: false,
            timestamp: Self::get_timestamp(),
        });
    }

    pub fn train_model(&mut self, epochs: usize) {
        self.is_training = true;
        
        for i in 0..epochs {
            self.model.train_epoch();
            self.training_progress = (i + 1) as f32 / epochs as f32;
        }
        
        self.stats = self.model.get_stats();
        self.is_training = false;
        self.training_progress = 0.0;
        
        self.messages.push(ChatMessage {
            text: format!("✓ Обучение завершено! Эпох: {}, Средняя потеря: {:.4}", 
                epochs, self.stats.average_loss),
            is_user: false,
            timestamp: Self::get_timestamp(),
        });
    }

    pub fn load_file(&mut self, path: PathBuf) {
        match self.model.load_from_file(&path) {
            Ok(()) => {
                self.loaded_files.push(path.clone());
                self.stats = self.model.get_stats();
                self.messages.push(ChatMessage {
                    text: format!("✓ Файл загружен: {:?}", path.file_name().unwrap_or_default()),
                    is_user: false,
                    timestamp: Self::get_timestamp(),
                });
            }
            Err(e) => {
                self.messages.push(ChatMessage {
                    text: format!("✗ Ошибка загрузки файла: {}", e),
                    is_user: false,
                    timestamp: Self::get_timestamp(),
                });
            }
        }
    }
}

impl eframe::App for ChatUI {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Set white theme
        let mut visuals = egui::Visuals::light();
        visuals.window_fill = egui::Color32::WHITE;
        visuals.panel_fill = egui::Color32::WHITE;
        visuals.faint_bg_color = egui::Color32::from_gray(250);
        visuals.extreme_bg_color = egui::Color32::from_gray(245);
        ctx.set_visuals(visuals);

        // Top panel with mode selector
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                
                // App title
                ui.heading(egui::RichText::new("AI Chat & Training")
                    .size(24.0)
                    .color(egui::Color32::from_gray(40)));
                
                ui.add_space(20.0);
                
                // Mode selector
                ui.selectable_value(&mut self.mode, AppMode::Chat, 
                    egui::RichText::new("💬 Разговор").size(16.0));
                ui.selectable_value(&mut self.mode, AppMode::Training, 
                    egui::RichText::new("🎓 Обучение").size(16.0));
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(16.0);
                    
                    // Stats display
                    ui.label(egui::RichText::new(
                        format!("📚 Примеров: {} | 📖 Слов: {} | 🧠 Эпох: {}", 
                            self.stats.training_examples,
                            self.stats.vocab_size,
                            self.stats.epochs_trained))
                        .size(12.0)
                        .color(egui::Color32::from_gray(100)));
                });
            });
            ui.add_space(8.0);
        });

        // Central panel with chat or training interface
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::WHITE))
            .show(ctx, |ui| {
                match self.mode {
                    AppMode::Chat => self.render_chat_mode(ui),
                    AppMode::Training => self.render_training_mode(ui),
                }
            });

        // Bottom panel with input
        egui::TopBottomPanel::bottom("bottom_panel")
            .min_height(80.0)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                self.render_input_panel(ui);
                ui.add_space(12.0);
            });
    }
}

impl ChatUI {
    fn render_chat_mode(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.add_space(16.0);
                
                for msg in &self.messages {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        
                        if msg.is_user {
                            // Right-aligned user message
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                                ui.add_space(16.0);
                                
                                let frame = egui::Frame::default()
                                    .fill(egui::Color32::from_rgb(230, 240, 255))
                                    .rounding(12.0)
                                    .inner_margin(egui::Margin::same(12.0));
                                
                                frame.show(ui, |ui| {
                                    ui.set_max_width(600.0);
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(&msg.text)
                                            .size(14.0)
                                            .color(egui::Color32::from_gray(20)));
                                        ui.label(egui::RichText::new(&msg.timestamp)
                                            .size(10.0)
                                            .color(egui::Color32::from_gray(120)));
                                    });
                                });
                            });
                        } else {
                            // Left-aligned bot message
                            let frame = egui::Frame::default()
                                .fill(egui::Color32::from_gray(248))
                                .rounding(12.0)
                                .inner_margin(egui::Margin::same(12.0));
                            
                            frame.show(ui, |ui| {
                                ui.set_max_width(600.0);
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(&msg.text)
                                        .size(14.0)
                                        .color(egui::Color32::from_gray(20)));
                                    ui.label(egui::RichText::new(&msg.timestamp)
                                        .size(10.0)
                                        .color(egui::Color32::from_gray(120)));
                                });
                            });
                        }
                    });
                    
                    ui.add_space(12.0);
                }
                
                ui.add_space(16.0);
            });
    }

    fn render_training_mode(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.add_space(24.0);
                
                // Training section
                egui::Frame::default()
                    .fill(egui::Color32::from_gray(248))
                    .rounding(8.0)
                    .inner_margin(egui::Margin::same(20.0))
                    .show(ui, |ui| {
                        ui.heading(egui::RichText::new("Обучение модели")
                            .size(20.0)
                            .color(egui::Color32::from_gray(40)));
                        
                        ui.add_space(16.0);
                        
                        // File loading section
                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("📁 Загрузить файл").size(14.0)).clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Text files", &["txt", "md", "json", "csv"])
                                    .pick_file() 
                                {
                                    self.load_file(path);
                                }
                            }
                            
                            ui.label(egui::RichText::new(
                                format!("Загружено файлов: {}", self.loaded_files.len()))
                                .size(12.0)
                                .color(egui::Color32::from_gray(100)));
                        });
                        
                        ui.add_space(16.0);
                        
                        // Text input for training
                        ui.label(egui::RichText::new("Или введите текст для обучения:")
                            .size(14.0)
                            .color(egui::Color32::from_gray(60)));
                        
                        ui.add_space(8.0);
                        
                        let text_edit = egui::TextEdit::multiline(&mut self.training_input)
                            .desired_width(f32::INFINITY)
                            .desired_rows(10)
                            .hint_text("Введите текст для обучения модели...");
                        ui.add(text_edit);
                        
                        ui.add_space(12.0);
                        
                        ui.horizontal(|ui| {
                            if ui.button(egui::RichText::new("➕ Добавить текст").size(14.0)).clicked() {
                                let text = self.training_input.clone();
                                self.add_training_data(text);
                                self.training_input.clear();
                            }
                            
                            if ui.button(egui::RichText::new("🚀 Начать обучение").size(14.0)).clicked() {
                                self.train_model(10); // Train for 10 epochs
                            }
                        });
                        
                        // Training progress
                        if self.is_training {
                            ui.add_space(12.0);
                            ui.add(egui::ProgressBar::new(self.training_progress)
                                .text(format!("Обучение... {:.0}%", self.training_progress * 100.0)));
                        }
                    });
                
                ui.add_space(24.0);
                
                // Model statistics
                egui::Frame::default()
                    .fill(egui::Color32::from_gray(248))
                    .rounding(8.0)
                    .inner_margin(egui::Margin::same(20.0))
                    .show(ui, |ui| {
                        ui.heading(egui::RichText::new("Статистика модели")
                            .size(20.0)
                            .color(egui::Color32::from_gray(40)));
                        
                        ui.add_space(16.0);
                        
                        ui.label(format!("📚 Обучающих примеров: {}", self.stats.training_examples));
                        ui.label(format!("📖 Размер словаря: {}", self.stats.vocab_size));
                        ui.label(format!("🧠 Размер скрытого слоя: {}", self.stats.hidden_size));
                        ui.label(format!("📈 Скорость обучения: {:.4}", self.stats.learning_rate));
                        ui.label(format!("🔄 Эпох обучения: {}", self.stats.epochs_trained));
                        ui.label(format!("📉 Средняя потеря: {:.6}", self.stats.average_loss));
                    });
                
                ui.add_space(24.0);
            });
    }

    fn render_input_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            
            // Input field
            let text_edit = egui::TextEdit::singleline(&mut self.input_text)
                .desired_width(ui.available_width() - 120.0)
                .hint_text(match self.mode {
                    AppMode::Chat => "Напишите сообщение...",
                    AppMode::Training => "Быстрое добавление текста для обучения...",
                })
                .frame(true);
            
            let response = ui.add(text_edit);
            
            // Send button
            let send_button = ui.button(
                egui::RichText::new(match self.mode {
                    AppMode::Chat => "📤 Отправить",
                    AppMode::Training => "➕ Добавить",
                }).size(14.0)
            );
            
            // Handle enter key or button click
            if (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) 
                || send_button.clicked() 
            {
                let text = self.input_text.clone();
                match self.mode {
                    AppMode::Chat => self.send_message(text),
                    AppMode::Training => {
                        self.add_training_data(text);
                        self.input_text.clear();
                    }
                }
            }
            
            ui.add_space(16.0);
        });
    }
}

impl Default for ChatUI {
    fn default() -> Self {
        Self::new()
    }
}
