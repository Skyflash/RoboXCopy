//! On/off gadgets remembered between sessions in `%APPDATA%\RoboXCopy\settings.txt` (`name=0|1` lines).

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Keep the PC awake while robocopy runs.
    pub killsys: bool,
    /// Play a sound when robocopy ends.
    pub ding: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { killsys: false, ding: true }
    }
}

fn file() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| Path::new(&d).join("RoboXCopy").join("settings.txt"))
}

impl Settings {
    /// Unknown names and values are ignored, so a damaged file just means the defaults.
    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for (name, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let on = match value.trim() {
                "1" => true,
                "0" => false,
                _ => continue,
            };
            match name.trim() {
                "killsys" => s.killsys = on,
                "ding" => s.ding = on,
                _ => {}
            }
        }
        s
    }

    fn to_text(self) -> String {
        format!("killsys={}\nding={}\n", self.killsys as u8, self.ding as u8)
    }

    pub fn load() -> Self {
        file().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Self::parse(&t)).unwrap_or_default()
    }

    pub fn save(self) {
        if let Some(p) = file() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(p, self.to_text());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Settings;

    #[test]
    fn round_trip() {
        for (killsys, ding) in [(false, false), (false, true), (true, false), (true, true)] {
            let s = Settings { killsys, ding };
            assert_eq!(Settings::parse(&s.to_text()), s);
        }
    }

    #[test]
    fn bad_input_gives_defaults() {
        assert_eq!(Settings::parse("garbage\nding=maybe\nother=1"), Settings::default());
    }
}
