use crate::models::fridge_item::Date;
use crate::models::{FridgeItem, PlannedMeal};
use crate::services::markdown_export::{self, StockItem};
use crate::services::{expiry, quick_entry, recipe_matcher};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

fn cstr_to_str<'a>(ptr: *const c_char) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err("null pointer".to_string());
    }
    // SAFETY: caller passes a valid, NUL-terminated C string pointer.
    let c = unsafe { CStr::from_ptr(ptr) };
    c.to_str().map_err(|e| format!("invalid utf-8: {e}"))
}

fn to_c_string(value: String) -> *mut c_char {
    CString::new(value).unwrap_or_else(|_| CString::new("").unwrap()).into_raw()
}

#[unsafe(no_mangle)]
pub extern "C" fn leftovr_free_string(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: ptr was returned by CString::into_raw in this library.
    unsafe {
        drop(CString::from_raw(ptr));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn leftovr_core_version() -> *mut c_char {
    to_c_string(env!("CARGO_PKG_VERSION").to_string())
}

#[unsafe(no_mangle)]
pub extern "C" fn leftovr_parse_quick_entry(
    input: *const c_char,
    today: *const c_char,
) -> *mut c_char {
    let result = (|| -> Result<String, String> {
        let input = cstr_to_str(input)?;
        let today = cstr_to_str(today)?;
        let today = Date::parse(today).ok_or_else(|| "invalid today date".to_string())?;
        let Some(entry) = quick_entry::parse(input, today) else {
            return Ok("null".to_string());
        };
        let json = serde_json::json!({
            "name": entry.name,
            "quantity": entry.quantity,
            "unit": entry.unit,
            "category": format!("{:?}", entry.category).to_lowercase(),
            "expiry": entry.expiry.to_string(),
            "summary": entry.summary(today),
        });
        serde_json::to_string(&json).map_err(|e| e.to_string())
    })();
    match result {
        Ok(v) => to_c_string(v),
        Err(_) => to_c_string("null".to_string()),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn leftovr_match_recipes(
    items_json: *const c_char,
    query: *const c_char,
    ready_only: bool,
) -> *mut c_char {
    let result = (|| -> Result<String, String> {
        let items_json = cstr_to_str(items_json)?;
        let query = cstr_to_str(query)?;
        let items: Vec<FridgeItem> = serde_json::from_str(items_json).map_err(|e| e.to_string())?;
        let matches = recipe_matcher::match_recipes(&items, query, ready_only);
        let out: Vec<serde_json::Value> = matches
            .into_iter()
            .map(|m| {
                serde_json::json!({
                    "id": m.recipe.id,
                    "title": m.recipe.title,
                    "minutes": m.recipe.minutes,
                    "servings": m.recipe.servings,
                    "coverage": m.coverage(),
                    "coverageLabel": m.coverage_label(),
                    "ready": m.ready(),
                    "have": m.have.iter().map(|i| serde_json::json!({"name": i.name, "quantity": i.quantity, "unit": i.unit})).collect::<Vec<_>>(),
                    "missing": m.missing.iter().map(|i| serde_json::json!({"name": i.name, "quantity": i.quantity, "unit": i.unit})).collect::<Vec<_>>(),
                })
            })
            .collect();
        serde_json::to_string(&out).map_err(|e| e.to_string())
    })();
    match result {
        Ok(v) => to_c_string(v),
        Err(_) => to_c_string("[]".to_string()),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn leftovr_shopping_markdown(
    plan_json: *const c_char,
    stock_json: *const c_char,
    today: *const c_char,
) -> *mut c_char {
    let result = (|| -> Result<String, String> {
        let plan_json = cstr_to_str(plan_json)?;
        let stock_json = cstr_to_str(stock_json)?;
        let today = cstr_to_str(today)?;
        let plan: Vec<PlannedMeal> = serde_json::from_str(plan_json).map_err(|e| e.to_string())?;
        let stock: Vec<StockItem> = serde_json::from_str(stock_json).map_err(|e| e.to_string())?;
        let today = Date::parse(today).ok_or_else(|| "invalid date".to_string())?;
        let shopping = markdown_export::shopping_list(&plan, &stock);
        Ok(markdown_export::render(&plan, &shopping, today))
    })();
    match result {
        Ok(v) => to_c_string(v),
        Err(e) => to_c_string(format!("error: {e}")),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn leftovr_expiry_report(items_json: *const c_char, today: *const c_char) -> *mut c_char {
    let result = (|| -> Result<String, String> {
        let items_json = cstr_to_str(items_json)?;
        let today = cstr_to_str(today)?;
        let items: Vec<FridgeItem> = serde_json::from_str(items_json).map_err(|e| e.to_string())?;
        let today = Date::parse(today).ok_or_else(|| "invalid date".to_string())?;
        let entries: Vec<expiry::ExpiryEntry> = items
            .into_iter()
            .filter_map(|i| {
                let expiry = i.expiry_date()?;
                Some(expiry::ExpiryEntry { id: i.id, name: i.name, expiry })
            })
            .collect();
        Ok(expiry::report(&entries, today))
    })();
    match result {
        Ok(v) => to_c_string(v),
        Err(e) => to_c_string(format!("error: {e}")),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn leftovr_shopping_list(
    plan_json: *const c_char,
    stock_json: *const c_char,
) -> *mut c_char {
    let result = (|| -> Result<String, String> {
        let plan_json = cstr_to_str(plan_json)?;
        let stock_json = cstr_to_str(stock_json)?;
        let plan: Vec<PlannedMeal> = serde_json::from_str(plan_json).map_err(|e| e.to_string())?;
        let stock: Vec<StockItem> = serde_json::from_str(stock_json).map_err(|e| e.to_string())?;
        let items = markdown_export::shopping_list(&plan, &stock);
        let out: Vec<serde_json::Value> = items
            .into_iter()
            .map(|i| serde_json::json!({"name": i.name, "quantity": i.quantity, "unit": i.unit}))
            .collect();
        serde_json::to_string(&out).map_err(|e| e.to_string())
    })();
    match result {
        Ok(v) => to_c_string(v),
        Err(_) => to_c_string("[]".to_string()),
    }
}
