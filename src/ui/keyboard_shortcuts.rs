// src/ui/keyboard_shortcuts.rs

use std::collections::HashMap;

/// Defines a key binding to an action.
#[derive(Debug, Clone)]
pub struct KeyBinding {
    pub key_code: String, // e.g., "Ctrl+S"
    pub action_name: String, // e.g., "SaveFile", "TransposeUp"
}

/// Manages the registration and dispatching of global keyboard shortcuts.
pub struct KeyboardManager {
    bindings: HashMap<String, KeyBinding>,
    // In a real Dioxus app, this would hold the event listener handle.
}

impl KeyboardManager {
    pub fn new() -> Self {
        KeyboardManager {
            bindings: HashMap::new(),
        }
    }

    /// Registers a new shortcut binding.
    pub fn register(&mut self, key_code: &str, action_name: &str) {
        self.bindings.insert(key_code.to_string(), KeyBinding {
            key_code: key_code.to_string(),
            action_name: action_name.to_string(),
        });
        println!("[KeyboardManager]: Registered shortcut: {} -> {}", key_code, action_name);
    }

    /// Simulates the event handler when a key combination is pressed.
    pub fn handle_key_press(&self, key_code: &str) {
        if let Some(binding) = self.bindings.get(key_code) {
            println!("[KeyboardManager]: Executing action: {}", binding.action_name);
            // In a real Dioxus app, this would dispatch an event to the main application state.
        } else {
            println!("[KeyboardManager]: Unregistered key press: {}", key_code);
        }
    }

    pub fn list_bindings(&self) {
        println!("\n--- Registered Keyboard Shortcuts ---");
        if self.bindings.is_empty() {
            println!("No shortcuts registered yet.");
        } else {
            for (key, binding) in &self.bindings {
                println!("Hotkey: {:<15} -> Action: {}", key, binding.action_name);
            }
        }
        println!("----------------------------------\n");
    }
}