mod training;
mod chat_app;

// Legacy modules (optional)
#[allow(dead_code)]
mod archguard;
#[allow(dead_code)]
mod ecs;
#[allow(dead_code)]
mod evolution;
#[allow(dead_code)]
mod lighting;
#[allow(dead_code)]
mod voxel;

fn main() -> Result<(), eframe::Error> {
    use eframe::egui;
    use chat_app::ChatApp;
    
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("CrimeAI Assistant - Neural Network Training & Chat"),
        ..Default::default()
    };

    eframe::run_native(
        "CrimeAI Assistant",
        options,
        Box::new(|_cc| {
            Box::new(ChatApp::new())
        }),
    )
}
