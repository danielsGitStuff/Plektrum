pub mod edit;
pub mod io;
pub mod model;

pub use io::gp::{read as read_gp, ReadError};
pub use edit::{flag_level, Cursor, FlagLevel, Snapshot, TrackSpec, PALETTE_FLAGS};
pub use model::*;

/// Read a .gp3/.gp4/.gp5 file from disk.
pub fn load(path: impl AsRef<std::path::Path>) -> Result<Song, LoadError> {
    let data = std::fs::read(path)?;
    Ok(read_gp(&data)?)
}

/// Save as Guitar Pro 5 (.gp5). Writes to a temporary file first, then renames,
/// so a failed save never destroys the original.
pub fn save_gp5(song: &Song, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
    let path = path.as_ref();
    let tmp = path.with_extension("gp5.part");
    std::fs::write(&tmp, io::gp5_write::write(song))?;
    std::fs::rename(&tmp, path)
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Read(#[from] ReadError),
}
