use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Caption { pub start: f32, pub end: f32, pub text: String }
pub fn load(path: &Path) -> Result<Vec<Caption>> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let mut captions: Vec<Caption> = serde_json::from_slice(&bytes)?;
    captions.sort_by(|a,b| a.start.total_cmp(&b.start));
    for c in &captions { anyhow::ensure!(c.start.is_finite() && c.end.is_finite() && c.start >= 0.0 && c.end > c.start && !c.text.trim().is_empty(), "invalid caption interval or empty text"); }
    Ok(captions)
}
pub fn active(captions: &[Caption], time: f32) -> Option<&Caption> {
    captions.iter().find(|c| time >= c.start && time < c.end)
}
