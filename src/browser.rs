pub struct Browser { pub history: Vec<String>, pub current_html: String }
impl Browser {
    pub fn new() -> Self { Self { history: vec![], current_html: String::new() } }
    pub async fn navigate(&mut self, url: &str) -> Result<String, String> {
        self.history.push(url.to_string());
        let body = reqwest::get(url).await.map_err(|e| e.to_string())?.text().await.map_err(|e| e.to_string())?;
        self.current_html = body.clone();
        Ok(body)
    }
    // Parser HTML simples -> texto formatado para egui
    pub fn render_to_text(html: &str) -> String {
        let mut out = String::new();
        let mut in_tag = false;
        let mut tag = String::new();
        for c in html.chars() {
            if c == '<' { in_tag = true; tag.clear(); continue; }
            if c == '>' { in_tag = false; if tag.starts_with("h1") { out.push_str("\n# "); } if tag.starts_with("p") || tag == "br" { out.push('\n'); } continue; }
            if in_tag { tag.push(c); } else { out.push(c); }
        }
        out
    }
}
