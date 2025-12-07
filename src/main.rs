mod ai;
mod chat_ui;

fn main() -> Result<(), eframe::Error> {
    use eframe::egui;
    use chat_ui::ChatUI;
    
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("AI Chat & Training - Adaptive Entity Engine")
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "AI Chat & Training",
        options,
        Box::new(|_cc| {
            Ok(Box::new(ChatUI::new()))
        }),
    )
}
