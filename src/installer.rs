use serde::{Serialize, Deserialize};
use std::fs::File;
use std::io::Read;

#[derive(Serialize, Deserialize)]
pub struct MuseManifest { pub name: String, pub version: String, pub author: String, pub main_exe: Option<String>, pub description: String }

pub struct Installer;
impl Installer {
    pub fn install(muse_path: &str, fs_root: &str) -> Result<String, String> {
        let file = File::open(muse_path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
        // Lê manifest
        let mut manifest_file = zip.by_name("manifest.json").map_err(|_| "manifest.json não encontrado".to_string())?;
        let mut manifest_str = String::new();
        manifest_file.read_to_string(&mut manifest_str).map_err(|e| e.to_string())?;
        let manifest: MuseManifest = serde_json::from_str(&manifest_str).map_err(|e| e.to_string())?;
        // Extrai para /apps/Nome
        let dest = format!("{}/apps/{}", fs_root, manifest.name);
        std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        // Re-abre para extrair tudo
        let file2 = File::open(muse_path).map_err(|e| e.to_string())?;
        let mut zip2 = zip::ZipArchive::new(file2).map_err(|e| e.to_string())?;
        zip2.extract(&dest).map_err(|e| e.to_string())?;
        Ok(format!("✅ {} v{} instalado!", manifest.name, manifest.version))
    }
}

// Exemplo de manifest.json dentro do .muse:
// { "name": "SpotifyClone", "version": "1.0", "author": "Tu", "main_exe": "app.exe", "description": "Minha app" }
