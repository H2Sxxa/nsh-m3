//! Print the default NSH theme for static class checks and TSX token types.
use std::collections::BTreeMap;

use nsh_core::Color;
use nsh_m3::theme::M3;

fn hex(colors: BTreeMap<String, Color>) -> BTreeMap<String, String> {
    colors
        .into_iter()
        .map(|(name, color)| (name, format!("#{:08x}", color.0)))
        .collect()
}

fn main() -> Result<(), serde_json::Error> {
    let vars = M3::theme(None).css_vars;
    let theme = serde_json::json!({
        "cssVars": { "light": hex(vars.light), "dark": hex(vars.dark) }
    });
    println!("{}", serde_json::to_string_pretty(&theme)?);
    Ok(())
}
