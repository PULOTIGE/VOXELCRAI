mod archguard;
mod ecs;
mod evolution;
mod lighting;
mod neural;
mod chat_ui;
mod ui;
mod voxel;

#[cfg(feature = "renderer")]
mod renderer;

fn main() -> Result<(), eframe::Error> {
    use eframe::egui;
    use chat_ui::ChatUI;
    
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_title("CrimeaAI Chat - Минималистичный интерфейс"),
        ..Default::default()
    };

    eframe::run_native(
        "CrimeaAI Chat",
        options,
        Box::new(|_cc| Box::new(ChatUI::new())),
    )
}
