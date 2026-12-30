//! `~/.nat20/server.json` (design §5.4): where `nat20 serve` says its port and admin token, readable
//! only by the user. `NAT20_HOME` names another folder than `~/.nat20`, for tests.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use nat20_seat_contract::ServerFile;

/// The folder: `$NAT20_HOME`, else `~/.nat20`.
pub fn dir() -> io::Result<PathBuf> {
    if let Some(dir) = std::env::var_os("NAT20_HOME") {
        return Ok(PathBuf::from(dir));
    }
    std::env::home_dir()
        .map(|home| home.join(".nat20"))
        .ok_or_else(|| io::Error::other("no home folder"))
}

/// The server file's path.
pub fn server_file() -> io::Result<PathBuf> {
    Ok(dir()?.join("server.json"))
}

/// Writes the server file with mode 0600, its folder 0700.
pub fn write(file: &ServerFile) -> io::Result<PathBuf> {
    let path = server_file()?;
    let text = serde_json::to_string_pretty(file).expect("the server file serializes");
    write_private(&path, text.as_bytes())?;
    Ok(path)
}

/// Writes a file only this user reads: mode 0600, its folder made with 0700.
pub fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("no folder to write in"))?;
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::{
            io::Write,
            os::unix::fs::{OpenOptionsExt, PermissionsExt},
        };
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        // Removed first, so a file left with wider bits is never written into.
        let _ = fs::remove_file(path);
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)?;
        out.write_all(bytes)?;
    }
    #[cfg(not(unix))]
    fs::write(path, bytes)?;
    Ok(())
}

/// Where the last port is kept, and it stays when the server stops: a table's link names it.
fn port_file() -> io::Result<PathBuf> {
    Ok(dir()?.join("port"))
}

/// The port the last server of this user listened on.
pub fn last_port() -> Option<u16> {
    fs::read_to_string(port_file().ok()?)
        .ok()?
        .trim()
        .parse()
        .ok()
}

/// Keeps `port` for the next server.
pub fn keep_port(port: u16) -> io::Result<()> {
    write_private(&port_file()?, port.to_string().as_bytes())
}

/// Reads the server file; `None` when there is none.
pub fn read() -> io::Result<Option<ServerFile>> {
    match fs::read_to_string(server_file()?) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(io::Error::other),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Removes the server file if it is still this process's.
pub fn remove_own() {
    if let (Ok(Some(file)), Ok(path)) = (read(), server_file())
        && file.pid == std::process::id()
    {
        let _ = fs::remove_file(path);
    }
}
