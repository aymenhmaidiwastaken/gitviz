use crate::analyze::AnalysisResult;
use anyhow::Result;
use std::path::Path;

pub fn generate(result: &AnalysisResult, output: &Path) -> Result<()> {
    let data_json = serde_json::to_string(result)?;
    let html = TEMPLATE.replace("/*__DATA__*/", &format!("const DATA = {};", data_json));
    std::fs::write(output, html)?;
    Ok(())
}

const TEMPLATE: &str = include_str!("../../template.html");
