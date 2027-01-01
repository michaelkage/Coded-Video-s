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

/// Produce deterministic approximate word timings when remote alignment is unavailable.
pub fn write_fallback(text:&str,duration:f32,path:&Path)->Result<()> {
    let words:Vec<&str>=text.split_whitespace().filter(|w|!w.is_empty()).collect();
    if words.is_empty(){return Ok(());}
    let usable=duration.max(0.1)*0.92;
    let total:usize=words.iter().map(|w|w.chars().count().max(1)).sum();
    let mut cursor=duration*0.04;
    let mut out=Vec::with_capacity(words.len());
    for word in words {
        let span=(usable*word.chars().count().max(1) as f32/total as f32).max(0.035);
        let start=cursor.min((duration-0.01).max(0.0));
        out.push(Caption{start,end:(cursor+span).min(duration).max(start+0.01),text:word.to_string()});
        cursor+=span;
    }
    if let Some(parent)=path.parent(){fs::create_dir_all(parent)?;}
    fs::write(path,serde_json::to_vec_pretty(&out)?)?;
    Ok(())
}

#[cfg(test)]
mod fallback_tests {
    use super::*;
    #[test]
    fn fallback_captions_are_valid_and_time_bounded() {
        let path=std::env::temp_dir().join(format!("coded-video-fallback-{}.json",std::process::id()));
        write_fallback("A local fallback keeps rendering alive.",3.0,&path).unwrap();
        let words=load(&path).unwrap();
        assert_eq!(words.len(),6);
        assert!(words.iter().all(|c|c.start>=0.0&&c.end<=3.0&&c.end>c.start));
        let _=fs::remove_file(path);
    }
}
