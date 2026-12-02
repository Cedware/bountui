use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("An error occurred while executing the command: {0}")]
    Io(#[from] std::io::Error),
    #[error("Boundary CLI 'boundary' not found in PATH. Install it or add it to PATH.")]
    CliNotFound,
    #[error(
        "boundary cli returned an error status code: {}{}",
        .0.map_or_else(|| "unknown".to_string(), |code| code.to_string()),
        if .1.is_empty() { String::new() } else { format!(": {}", .1) }
    )]
    CliError(Option<i32>, String),
    #[error("{0}: {1}")]
    ApiError(u16, String),
    #[error("An error occurred while parsing JSON: {0}")]
    JsonError(#[from] serde_json::Error),
    #[error("Failed to parse Boundary version: {0}")]
    VersionParseError(String),
    #[error("Boundary failed to connect in time")]
    ConnectTimeoutError,
    #[error("Port {0} is not available")]
    PortNotAvailable(u16),
}
