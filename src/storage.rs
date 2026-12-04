
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;

const STORAGE_KEY: &str = "ruang-untukmu-state";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppState {
    pub date: String,
    pub mood: String,
    pub gratitude: String,
    pub hugged: bool,
}

impl AppState {
    pub fn today() -> String {
        let date = js_sys::Date::new_0();

        format!(
            "{:04}-{:02}-{:02}",
            date.get_full_year(),
            date.get_month() + 1,
            date.get_date()
        )
    }

    pub fn default_today() -> Self {
        Self {
            date: Self::today(),
            mood: String::new(),
            gratitude: String::new(),
            hugged: false,
        }
    }

    pub fn progress(&self) -> u8 {
        let mut completed = 0;

        if !self.mood.is_empty() {
            completed += 1;
        }

        if !self.gratitude.trim().is_empty() {
            completed += 1;
        }

        if self.hugged {
            completed += 1;
        }

        completed
    }
}

pub fn load_state() -> AppState {
    let default = AppState::default_today();

    let Some(window) = web_sys::window() else {
        return default;
    };

    let Ok(Some(storage)) = window.local_storage() else {
        return default;
    };

    let Ok(Some(saved)) = storage.get_item(STORAGE_KEY) else {
        return default;
    };

    match serde_json::from_str::<AppState>(&saved) {
        Ok(state) if state.date == AppState::today() => state,
        _ => default,
    }
}

pub fn save_state(state: &AppState) -> Result<(), JsValue> {
    let window = web_sys::window()
        .ok_or_else(|| JsValue::from_str("Window tidak tersedia"))?;

    let storage = window
        .local_storage()?
        .ok_or_else(|| JsValue::from_str("LocalStorage tidak tersedia"))?;

    let json = serde_json::to_string(state)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;

    storage.set_item(STORAGE_KEY, &json)
}

pub fn persist(state: &AppState) {
    if let Err(error) = save_state(state) {
        web_sys::console::warn_1(&error);
    }
}
