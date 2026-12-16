use eframe::egui;
use crate::users::UserManager;
use crate::filesystem::FileSystem;
use crate::browser::Browser;
use crate::exe_compat::ExeCompat;
use crate::installer::Installer;

pub struct MuseOSApp {
    users: UserManager, fs: FileSystem,
    logged_in: bool, login_user: String, login_pass: String, login_error: String,
    new_user: String, new_pass: String,
    tab: usize, browser_url: String, browser_text: String,
    file_path: String, file_content: String,
    install_msg: String, exe_msg: String,
}

impl Default for MuseOSApp {
    fn default() -> Self {
        Self { users: UserManager::load(), fs: FileSystem::new("museos_disk"), logged_in: false,
            login_user: String::new(), login_pass: String::new(), login_error: String::new(),
            new_user: String::new(), new_pass: String::new(), tab: 0,
            browser_url: "https://example.com".into(), browser_text: String::new(),
            file_path: "/".into(), file_content: String::new(), install_msg: String::new(), exe_msg: String::new() }
    }
}

impl eframe::App for MuseOSApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.logged_in { self.show_login(ctx); return; }
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("✦ MuseOS v0.3");
                ui.label(format!("👤 {}", self.users.current.clone().unwrap_or_default()));
                for (i, name) in ["🌐 Browser", "📁 Ficheiros", "🪟 Apps .exe", "📦 Instalador .muse", "👥 Users"].iter().enumerate() {
                    if ui.button(*name).clicked() { self.tab = i; }
                }
                if ui.button("🚪 Logout").clicked() { self.logged_in = false; }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            0 => self.show_browser(ui),
            1 => self.show_files(ui),
            2 => self.show_exe(ui),
            3 => self.show_installer(ui),
            _ => self.show_users(ui),
        });
    }
}

impl MuseOSApp {
    fn show_login(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.heading("✦ MuseOS");
                ui.label("Bem-vindo ao futuro");
                ui.add_space(20.0);
                ui.text_edit_singleline(&mut self.login_user);
                ui.add(egui::TextEdit::singleline(&mut self.login_pass).password(true));
                if ui.button("Entrar").clicked() {
                    if self.users.login(&self.login_user.clone(), &self.login_pass.clone()) { self.logged_in = true; } else { self.login_error = "Password errada! Tenta admin / muse123".into(); }
                }
                ui.colored_label(egui::Color32::RED, &self.login_error);
                ui.label("Default: admin / muse123");
            });
        });
    }
    fn show_browser(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| { ui.text_edit_singleline(&mut self.browser_url); if ui.button("Ir").clicked() { self.browser_text = "A carregar... (usa reqwest async na versão real)".into(); } });
        ui.label("Exemplo de render HTML:");
        ui.label(Browser::render_to_text("<h1>Ola MuseOS</h1><p>Este é o browser do MuseOS</p>"));
        ui.text_edit_multiline(&mut self.browser_text);
    }
    fn show_files(&mut self, ui: &mut egui::Ui) {
        ui.heading(format!("📁 {}", self.file_path));
        for f in self.fs.list(&self.file_path.clone()) { if ui.button(format!("📄 {}", f)).clicked() { self.file_content = String::from_utf8_lossy(&self.fs.read_file(&format!("{}/{}", self.file_path, f)).unwrap_or_default()).to_string(); } }
        ui.text_edit_multiline(&mut self.file_content);
        if ui.button("Guardar teste.txt").clicked() { let _ = self.fs.write_file("/home/admin/Documents/teste.txt", self.file_content.as_bytes()); }
    }
    fn show_exe(&mut self, ui: &mut egui::Ui) {
        ui.heading("Compatibilidade .exe");
        if ui.button("▶ Correr app.exe via Wine").clicked() { self.exe_msg = ExeCompat::run_with_wine("app.exe").unwrap_or_else(|e| e); }
        if ui.button("▶ Analisar PE (sem Wine)").clicked() { self.exe_msg = ExeCompat::run_exe("app.exe").unwrap_or_else(|e| e); }
        ui.label(&self.exe_msg);
    }
    fn show_installer(&mut self, ui: &mut egui::Ui) {
        ui.heading("Instalador .muse");
        ui.label("Um ficheiro .muse é um ZIP com manifest.json + app.exe");
        if ui.button("Instalar exemplo.muse").clicked() { self.install_msg = Installer::install("exemplo.muse", "museos_disk").unwrap_or_else(|e| e); }
        ui.label(&self.install_msg);
    }
    fn show_users(&mut self, ui: &mut egui::Ui) {
        ui.heading("Gestão de Users");
        ui.text_edit_singleline(&mut self.new_user);
        ui.text_edit_singleline(&mut self.new_pass);
        if ui.button("Criar User").clicked() { self.users.create_user(&self.new_user.clone(), &self.new_pass.clone(), false); }
        for (name, u) in &self.users.users { ui.label(format!("{} - Admin: {}", name, u.is_admin)); }
    }
}
