//! Case Studio: design a storage case, see it in 3D, and save the parts.
#![windows_subsystem = "windows"]
use case_studio::{app::{icon, App}, settings};
use eframe::egui;

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Case Studio").with_inner_size([1440.0, 920.0]).with_min_inner_size([1000.0, 600.0]).with_icon(icon()),
        centered: true,
        ..Default::default()
    };
    if let Err(e) = eframe::run_native("Case Studio", options, Box::new(|cc| Ok(Box::new(App::new(cc, Some(settings::folder())))))) {
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Case Studio")
            .set_description(format!("Case Studio could not start its window.\n\n{e}\n\nUpdating this PC's graphics driver usually fixes this.")).show();
    }
}
