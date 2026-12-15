use std::fs; use std::path::PathBuf;
pub struct FileSystem { pub root: PathBuf }
impl FileSystem {
    pub fn new(root: &str) -> Self {
        let root = PathBuf::from(root);
        for d in ["home", "home/admin", "home/admin/Documents", "home/admin/Downloads", "apps", "system", "tmp"] {
            let _ = fs::create_dir_all(root.join(d));
        }
        Self { root }
    }
    fn resolve(&self, path: &str) -> PathBuf { self.root.join(path.trim_start_matches('/').replace("..", "")) }
    pub fn list(&self, path: &str) -> Vec<String> {
        fs::read_dir(self.resolve(path)).map(|e| e.filter_map(|x| x.ok().map(|x| x.file_name().to_string_lossy().to_string())).collect()).unwrap_or_default()
    }
    pub fn write_file(&self, path: &str, c: &[u8]) -> std::io::Result<()> { let f = self.resolve(path); if let Some(p) = f.parent() { fs::create_dir_all(p)?; } fs::write(f, c) }
    pub fn read_file(&self, path: &str) -> std::io::Result<Vec<u8>> { fs::read(self.resolve(path)) }
    pub fn delete(&self, path: &str) -> std::io::Result<()> { let p = self.resolve(path); if p.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) } }
    pub fn is_dir(&self, path: &str) -> bool { self.resolve(path).is_dir() }
}
