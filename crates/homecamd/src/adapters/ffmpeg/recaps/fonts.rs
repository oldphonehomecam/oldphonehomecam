//! The fonts on a recap.

use std::fs;
use std::path::Path;
#[cfg(not(windows))]
use std::process::{Command, Stdio};

/// Bold and regular fonts as drawtext options: copied into `work` (simple names avoid
/// filtergraph escaping), or left to ffmpeg's fontconfig if none is found.
pub(crate) struct Fonts {
    pub(crate) bold: String,
    pub(crate) regular: String,
}

/// Windows has no fontconfig to ask: its own font, else the one all have.
#[cfg(windows)]
pub(crate) fn fonts(work: &Path) -> Fonts {
    let dir = Path::new(&std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join("Fonts");
    let take =
        |files: [&str; 2], name: &str| match files.iter().find_map(|f| fs::copy(dir.join(f), work.join(name)).ok()) {
            Some(_) => format!("fontfile={name}"),
            None => "font=sans".into(),
        };
    Fonts {
        bold: take(["segoeuib.ttf", "arialbd.ttf"], "bold.ttf"),
        regular: take(["segoeui.ttf", "arial.ttf"], "regular.ttf"),
    }
}

#[cfg(not(windows))]
pub(crate) fn fonts(work: &Path) -> Fonts {
    let find = |pattern: &str, name: &str| -> String {
        #[allow(clippy::literal_string_with_formatting_args, reason = "fc-match's own format")]
        let file = Command::new("fc-match")
            .args(["-f", "%{file}", pattern])
            .stderr(Stdio::null())
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
        match file
            .filter(|f| !f.is_empty())
            .and_then(|f| fs::copy(&f, work.join(name)).ok())
        {
            Some(_) => format!("fontfile={name}"),
            None => "font=sans".into(),
        }
    };
    Fonts {
        bold: find("sans:bold", "bold.ttf"),
        regular: find("sans", "regular.ttf"),
    }
}
