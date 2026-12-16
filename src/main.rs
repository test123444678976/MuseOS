mod users; mod filesystem; mod browser; mod exe_compat; mod installer; mod gui;
use gui::MuseOSApp;
fn main() -> eframe::Result<()> {
    eframe::run_native("MuseOS", eframe::NativeOptions::default(), Box::new(|_| Box::new(MuseOSApp::default())))
}
