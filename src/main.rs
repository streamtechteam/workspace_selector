use colored::*;
use std::error::Error;
use std::fmt;
use std::io::{ self, Write };
use std::process::Command;
use std::thread;
use std::time::Duration;
// A custom error type for more specific and user-friendly error handling.
#[derive(Debug)]
enum AppError {
    Io(std::io::Error),
    InvalidInput(String),
}

// Implement display for our custom error to provide nice error messages.
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "I/O Error: {}", e),
            AppError::InvalidInput(msg) => write!(f, "Invalid Input: {}", msg),
        }
    }
}

// This allows our AppError to be used as a standard Error trait object.
impl Error for AppError {}

// This "magic" allows us to use the `?` operator on functions that return `io::Result`,
// automatically converting `std::io::Error` into our `AppError::Io`.
impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        AppError::Io(error)
    }
}

// A struct to represent a workspace, making the code more type-safe and readable.
struct Workspace {
    name: &'static str,
    command: &'static str,
}

/// Defines the available workspaces and their associated commands.
fn define_workspaces() -> Vec<Workspace> {
    vec![
        Workspace {
            name: "1. Gaming",
            command: "",
        },
        Workspace {
            name: "2. Programming",
            command: "hyprctl dispatch exec [workspace 1] code && hyprctl dispatch exec [workspace 2] vivaldi && hyprctl dispatch exec [workspace 3] youtube-music && hyprctl dispatch exec [workspace 3] v2rayn",
        },
        Workspace {
            name: "3. Browsing Internet",
            command: "hyprctl dispatch exec [workspace 2] vivaldi && hyprctl dispatch exec [workspace 3] youtube-music && hyprctl dispatch exec [workspace 3] v2rayn",
        },
        Workspace {
            name: "4. Nothing",
            command: "echo Goodbye !",
        }
    ]
}

fn print_welcome_message() {
    match std::env::var("USER") {
        Ok(username) => println!("{} {}!", "Welcome".cyan().bold(), username.cyan()),
        Err(_) => println!("{}", "Welcome!".cyan().bold()),
    }
}

/// Prints the interactive menu of workspaces.
fn print_menu(workspaces: &[Workspace]) {
    let menu_text = workspaces
        .iter()
        .map(|w| format!("\n {}", w.name))
        .collect::<String>();
    println!("{}", menu_text.bright_blue().bold());
}

/// Reads and validates the user's choice from standard input.
fn get_user_selection(max_choice: usize) -> Result<usize, AppError> {
    let mut input = String::new();
    println!();
    print!("{}", "Enter your choice: ".blue());
    io::stdout().flush()?; // Ensure the prompt is displayed before waiting for input
    io::stdin().read_line(&mut input)?;

    let trimmed = input.trim();
    match trimmed.parse::<usize>() {
        Ok(num) if num > 0 && num <= max_choice => Ok(num),
        Ok(_) =>
            Err(
                AppError::InvalidInput(
                    format!("Please enter a number between 1 and {}.", max_choice)
                )
            ),
        Err(_) => Err(AppError::InvalidInput("That is not a valid number.".to_string())),
    }
}

/// Executes a shell command and returns its standard output.
fn execute_shell_command(command: &str) -> Result<String, AppError> {
    let output = Command::new("sh").arg("-c").arg(command).output()?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(
            AppError::Io(
                std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("Command failed with error: {}", stderr)
                )
            )
        )
    }
}

/// Checks if the Hyprland process is currently running.
fn is_hyprland_running() -> bool {
    Command::new("pgrep")
        .arg("-x") // Exact match
        .arg("Hyprland")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false) // If pgrep fails, assume Hyprland is not running
}

/// The main application logic.
fn run() -> Result<(), AppError> {
    // Ensure Hyprland is running before proceeding.
    let workspaces = define_workspaces();
    print_welcome_message();
    print_menu(&workspaces);

    let selection = get_user_selection(workspaces.len())?;
    let workspace = &workspaces[selection - 1];
    if !is_hyprland_running() {
        println!("Hyprland is not running. Attempting to start it...");
        match Command::new("Hyprland").spawn() {
            Ok(child) => {
                println!("Hyprland started with PID: {}", child.id());
                // Give Hyprland a moment to initialize.
                thread::sleep(Duration::from_secs(2));
            }
            Err(e) => eprintln!("Warning: Failed to start Hyprland: {}", e),
        }
    }

    if !workspace.command.is_empty() {
        println!("Executing command for '{}'", workspace.name);
        let output = execute_shell_command(workspace.command)?;
        println!("Command output:\n{}", output);
    } else {
        println!("No command associated with '{}'.", workspace.name);
    }

    Ok(())
}

/// Entry point of the application.
fn main() {
    // Run the main application logic and handle any top-level errors gracefully.
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
