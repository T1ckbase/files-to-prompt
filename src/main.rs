use std::fs;
use std::io::{self, BufRead};
use std::path::Path;

/// Processes a single file path, reading its content and formatting it as a Markdown code block.
///
/// # Arguments
/// * `path_str` - A string slice representing the path to the file.
///
/// # Returns
/// A `Result` containing the formatted Markdown string or an error.
fn process_file(path_str: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = Path::new(path_str);

    let metadata = path
        .metadata()
        .map_err(|e| format!("Cannot access '{}': {}", path.display(), e))?;
    if !metadata.is_file() {
        return Err(format!("Path is not a file: {}", path.display()).into());
    }

    // 1. Get the filename for the `filename="..."` part of the code block.
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("Invalid file path: {}", path.display()))?;

    // 2. Determine the language for syntax highlighting directly from the file extension.
    let language = get_language_from_path(path);

    // 3. Read the file's content into a string.
    let content = fs::read_to_string(path)?;

    // 4. Format the final Markdown code block.
    //    We trim trailing whitespace from the file content to avoid an extra
    //    blank line before the closing ```.
    let markdown_block = format!(
        "```{} filename=\"{}\"\n{}\n```",
        language,
        filename,
        content.trim_end()
    );

    Ok(markdown_block)
}

/// Determines the language identifier for a Markdown code block directly from a file's extension.
///
/// # Arguments
/// * `path` - A `Path` reference to the file.
///
/// # Returns
/// The file extension as a string slice, or an empty string if no extension is found.
fn get_language_from_path(path: &Path) -> &str {
    path.extension()
        .and_then(|ext| ext.to_str()) // Get the extension as a &str
        .unwrap_or("") // If no extension or not valid UTF-8, return ""
}

fn main() {
    // Get a handle to standard input and lock it for efficient reading.
    let stdin = io::stdin();
    let mut is_first_block = true;

    // Iterate over each line from stdin.
    for line in stdin.lock().lines() {
        // Each line should be a file path.
        let path_str = match line {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Error reading from stdin: {}", e);
                continue;
            }
        };

        let trimmed_path = path_str.trim();
        if trimmed_path.is_empty() {
            continue;
        }

        // Add a newline to separate code blocks, but not before the first one.
        if !is_first_block {
            println!();
        }
        is_first_block = false;

        // Process the file. If successful, print the Markdown block to stdout.
        // If an error occurs (e.g., file not found), print the error to stderr
        // and continue to the next line.
        match process_file(trimmed_path) {
            Ok(output) => println!("{}", output),
            Err(e) => eprintln!("Error processing '{}': {}", trimmed_path, e),
        }
    }
}
