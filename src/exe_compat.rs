use std::process::Command;
pub struct ExeCompat;
impl ExeCompat {
    pub fn run_with_wine(path: &str) -> Result<String, String> {
        let out = Command::new("wine").arg(path)
            .env("WINEPREFIX", "museos_disk/system/wine")
            .env("WINEARCH", "win64")
            .output().map_err(|e| format!("Instala o Wine: {}", e))?;
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }
    pub fn run_exe(path: &str) -> Result<String, String> {
        let buf = std::fs::read(path).map_err(|e| e.to_string())?;
        match goblin::Object::parse(&buf) {
            Ok(goblin::Object::PE(pe)) => Ok(format!("PE OK! Entry: 0x{:x} | DLLs: {:?}", pe.header.coff_header.entry_point(), pe.libraries)),
            _ => Err("Não é .exe válido".into()),
        }
    }
}
