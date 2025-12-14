mod audio;
mod input;

use anyhow::{Context, Result, bail};
use audio::SoundProfile;
use std::io::{self, Write};

fn print_permission_help() {
    eprintln!();
    eprintln!("=== Permission Required ===");
    eprintln!();
    eprintln!("ksnd needs permission to read keyboard input devices.");
    eprintln!("This is similar to macOS Accessibility permissions.");
    eprintln!();
    eprintln!("Option 1: Grant capability to the binary (recommended)");
    eprintln!(
        "  sudo setcap 'cap_dac_read_search=ep' {}",
        std::env::current_exe().unwrap_or_default().display()
    );
    eprintln!();
    eprintln!("Option 2: Add your user to the input group");
    eprintln!("  sudo usermod -aG input $USER");
    eprintln!("  (then log out and back in)");
    eprintln!();
}

fn select_keyboard() -> Result<std::path::PathBuf> {
    let keyboards = input::find_keyboards()?;

    if keyboards.is_empty() {
        print_permission_help();
        bail!("No keyboards found. See permission instructions above.");
    }

    if keyboards.len() == 1 {
        println!("Found keyboard: {}", keyboards[0].name);
        return Ok(keyboards[0].path.clone());
    }

    // Multiple keyboards - let user choose
    println!("Multiple keyboards detected:\n");
    for (i, kb) in keyboards.iter().enumerate() {
        println!("  [{}] {} ({})", i + 1, kb.name, kb.path.display());
    }
    println!();

    loop {
        print!("Select keyboard [1-{}]: ", keyboards.len());
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        if let Ok(choice) = input.trim().parse::<usize>() {
            if choice >= 1 && choice <= keyboards.len() {
                return Ok(keyboards[choice - 1].path.clone());
            }
        }
        println!("Invalid choice, try again.");
    }
}

fn select_sound() -> Result<SoundProfile> {
    let profiles = SoundProfile::all();

    println!("Available sound profiles:\n");
    for (i, profile) in profiles.iter().enumerate() {
        println!("  [{}] {}", i + 1, profile.name());
    }
    println!();

    loop {
        print!("Select sound [1-{}]: ", profiles.len());
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        if let Ok(choice) = input.trim().parse::<usize>() {
            if choice >= 1 && choice <= profiles.len() {
                return Ok(profiles[choice - 1]);
            }
        }
        println!("Invalid choice, try again.");
    }
}

fn run() -> Result<()> {
    println!("ksnd - keyboard sound daemon\n");

    // Select sound profile
    let profile = select_sound()?;
    println!("\nUsing sound: {}\n", profile.name());

    // Initialize audio with selected profile
    let audio = audio::AudioEngine::new(profile).context("Failed to initialize audio")?;
    println!("Audio engine initialized (low-latency mode)");

    // Find and select keyboard
    let keyboard_path = select_keyboard()?;

    // Open keyboard listener
    let mut listener =
        input::KeyboardListener::open(&keyboard_path).context("Failed to open keyboard")?;

    println!("\nListening for keypresses... (Ctrl+C to stop)\n");

    // Main loop
    loop {
        match listener.wait_for_keypress() {
            Ok(Some(_key)) => {
                audio.play();
            }
            Ok(None) => {
                // Key release or repeat, ignore
            }
            Err(e) => {
                eprintln!("Error reading keyboard: {}", e);
                break;
            }
        }
    }

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {:#}", e);
        std::process::exit(1);
    }
}
