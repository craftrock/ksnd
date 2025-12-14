use anyhow::{Context, Result};
use evdev::{Device, EventType, InputEventKind, Key};
use std::fs;
use std::path::PathBuf;

/// Information about a detected keyboard device
#[derive(Debug)]
pub struct KeyboardInfo {
    pub path: PathBuf,
    pub name: String,
}

/// Find all keyboard devices in /dev/input/
pub fn find_keyboards() -> Result<Vec<KeyboardInfo>> {
    let mut keyboards = Vec::new();

    let input_dir = fs::read_dir("/dev/input")
        .context("Failed to read /dev/input - do you have permission?")?;

    for entry in input_dir.flatten() {
        let path = entry.path();

        // Only look at event* devices
        if !path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with("event"))
            .unwrap_or(false)
        {
            continue;
        }

        // Try to open the device
        if let Ok(device) = Device::open(&path) {
            // Check if it supports key events and has typical keyboard keys
            if device.supported_events().contains(EventType::KEY) {
                if let Some(keys) = device.supported_keys() {
                    // Check for typical keyboard keys (letters, not just media keys)
                    let has_keyboard_keys = keys.contains(Key::KEY_A)
                        && keys.contains(Key::KEY_Z)
                        && keys.contains(Key::KEY_SPACE);

                    if has_keyboard_keys {
                        keyboards.push(KeyboardInfo {
                            path: path.clone(),
                            name: device.name().unwrap_or("Unknown").to_string(),
                        });
                    }
                }
            }
        }
    }

    Ok(keyboards)
}

/// Keyboard event listener
pub struct KeyboardListener {
    device: Device,
}

impl KeyboardListener {
    /// Open a keyboard device for listening
    pub fn open(path: &PathBuf) -> Result<Self> {
        let device =
            Device::open(path).with_context(|| format!("Failed to open device: {:?}", path))?;

        Ok(Self { device })
    }

    /// Block and wait for the next key press event
    /// Returns Some(key) on key press, None on key release/repeat
    pub fn wait_for_keypress(&mut self) -> Result<Option<Key>> {
        loop {
            for event in self.device.fetch_events()? {
                if let InputEventKind::Key(key) = event.kind() {
                    // value: 0 = release, 1 = press, 2 = repeat
                    if event.value() == 1 {
                        return Ok(Some(key));
                    }
                }
            }
        }
    }
}
