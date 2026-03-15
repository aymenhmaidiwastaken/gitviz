use crate::analyze::AnalysisResult;
use anyhow::Result;
use std::path::Path;

pub fn generate(result: &AnalysisResult, output: &Path) -> Result<()> {
    let json = serde_json::to_string_pretty(result)?;
    std::fs::write(output, json)?;
    Ok(())
}
