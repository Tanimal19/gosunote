use std::{fs, io, ops::RangeInclusive, path::Path};

const FILE_NAME: &str = "opacity";
const DEFAULT: u8 = 50;
const STEP: u8 = 10;
// Never fully see-through: macOS passes clicks on clear pixels to the window behind.
const RANGE: RangeInclusive<u8> = 10..=100;

/// How opaque the background is in transparent mode, in percent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opacity(u8);

impl Opacity {
    /// The saved opacity, or the default if there is none or it is invalid.
    pub fn load(directory: &Path) -> Self {
        let saved = fs::read_to_string(directory.join(FILE_NAME))
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .filter(|percent| RANGE.contains(percent));
        Self(saved.unwrap_or(DEFAULT))
    }

    pub fn save(self, directory: &Path) -> io::Result<()> {
        fs::create_dir_all(directory)?;
        fs::write(directory.join(FILE_NAME), self.0.to_string())
    }

    pub fn increased(self) -> Self {
        Self((self.0 + STEP).min(*RANGE.end()))
    }

    pub fn decreased(self) -> Self {
        Self((self.0 - STEP).max(*RANGE.start()))
    }

    pub fn alpha(self) -> f32 {
        f32::from(self.0) / 100.
    }
}

#[cfg(test)]
mod tests;
