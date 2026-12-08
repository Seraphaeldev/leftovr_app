use crate::models::fridge_item::{decode_items, encode_items, FridgeItem};
use std::fs;
use std::path::{Path, PathBuf};

pub const DIR_NAME: &str = ".leftovr";
pub const FILE_NAME: &str = "inventory.json";

#[must_use]
pub fn data_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("LEFTOVR_DATA_DIR") {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(DIR_NAME))
}

#[must_use]
pub fn inventory_path() -> Option<PathBuf> {
    data_dir().map(|d| d.join(FILE_NAME))
}

pub fn load_items(path: &Path) -> Result<Vec<FridgeItem>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    Ok(decode_items(&raw))
}

pub fn save_items(path: &Path, items: &[FridgeItem]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let raw = encode_items(items).map_err(|e| format!("encode inventory: {e}"))?;
    fs::write(path, raw).map_err(|e| format!("write {}: {e}", path.display()))
}
