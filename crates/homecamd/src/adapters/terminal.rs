//! A password typed on the command line.

use shared::command_line::die;

/// A new password from stdin, at least 10 characters.
pub fn read_password() -> String {
    let mut pw = String::new();
    std::io::stdin()
        .read_line(&mut pw)
        .unwrap_or_else(|e| die(&e.to_string()));
    let pw = pw.trim_end_matches(['\n', '\r']).to_string();
    if pw.len() < 10 {
        die("use at least 10 characters");
    }
    pw
}
