use axum::http::StatusCode;
use sha2::{Digest, Sha256};
use shared::{State, models::server::Server, response::ApiResponse};
use tokio::io::AsyncReadExt;

use crate::models::valid_relative_path;

pub const MAX_EDIT_BYTES: usize = 1024 * 1024;

pub fn fingerprint(content: &str) -> String {
    hex::encode(Sha256::digest(content.as_bytes()))
}

fn entry_matches_type(
    symlink: bool,
    virtual_entry: bool,
    file: bool,
    directory: bool,
    last: bool,
) -> bool {
    !symlink && !virtual_entry && if last { file } else { directory }
}

fn within_limit(bytes: usize, limit: usize) -> bool {
    bytes <= limit
}

fn error(message: &'static str, status: StatusCode) -> ApiResponse {
    ApiResponse::error(message).with_status(status)
}

pub struct WingsFiles {
    server: Server,
    client: wings_api::client::WingsClient,
    user: uuid::Uuid,
    max_bytes: usize,
}

impl WingsFiles {
    pub async fn new(state: &State, server: Server, user: uuid::Uuid) -> Result<Self, ApiResponse> {
        let client = server
            .node
            .fetch_cached(&state.database)
            .await
            .map_err(|_| error("Node unavailable", StatusCode::SERVICE_UNAVAILABLE))?
            .api_client(&state.database)
            .await
            .map_err(|_| error("Node unavailable", StatusCode::SERVICE_UNAVAILABLE))?;
        let limit = state
            .settings
            .get_as(|s| s.server.max_file_manager_view_size)
            .await
            .map_err(|_| error("File limit unavailable", StatusCode::SERVICE_UNAVAILABLE))?;
        Ok(Self {
            server,
            client,
            user,
            max_bytes: MAX_EDIT_BYTES.min(limit as usize),
        })
    }

    async fn list(&self, directory: &str) -> Result<Vec<wings_api::DirectoryEntry>, ApiResponse> {
        let mut output = Vec::new();
        for page in 1..=100 {
            let result = tokio::time::timeout(
                std::time::Duration::from_secs(10),
                self.client.get_servers_server_files_list(
                    self.server.uuid,
                    &wings_api::servers_server_files_list::get::Query {
                        directory: Some(directory.into()),
                        ignored: self.server.subuser_ignored_files.clone(),
                        page: Some(page),
                        per_page: Some(100),
                        ..Default::default()
                    },
                ),
            )
            .await
            .map_err(|_| error("File lookup timed out", StatusCode::SERVICE_UNAVAILABLE))?
            .map_err(|err| match err {
                wings_api::client::ApiHttpError::Http(StatusCode::NOT_FOUND, _) => {
                    error("File not found", StatusCode::NOT_FOUND)
                }
                _ => error("File lookup failed", StatusCode::SERVICE_UNAVAILABLE),
            })?;
            let count = result.entries.len();
            output.extend(result.entries);
            if page * 100 >= result.total || count == 0 {
                return Ok(output);
            }
        }
        Err(error(
            "Directory has too many entries",
            StatusCode::BAD_REQUEST,
        ))
    }

    /// Check every ancestor; this avoids passing a path through a symlink or an ignored directory.
    pub async fn guard(&mut self, path: &str) -> Result<bool, ApiResponse> {
        if !valid_relative_path(path) {
            return Err(error("Invalid relative file path", StatusCode::BAD_REQUEST));
        }
        let parts: Vec<_> = path.split('/').collect();
        let mut parent = String::new();
        for (index, part) in parts.iter().enumerate() {
            let last = index + 1 == parts.len();
            let current = if parent.is_empty() {
                part.to_string()
            } else {
                format!("{parent}/{part}")
            };
            if self.server.is_ignored(&current, !last)
                || self.server.is_ignored(format!("/{current}"), !last)
            {
                return Err(error("File not found", StatusCode::NOT_FOUND));
            }
            let entries = match self
                .list(if parent.is_empty() { "/" } else { &parent })
                .await
            {
                Ok(entries) => entries,
                Err(err) if err.status == StatusCode::NOT_FOUND => return Ok(false),
                Err(err) => return Err(err),
            };
            let Some(entry) = entries.iter().find(|entry| entry.name == *part) else {
                return Ok(false);
            };
            if entry.symlink || entry.r#virtual {
                return Err(error(
                    "Symbolic links cannot be edited",
                    StatusCode::BAD_REQUEST,
                ));
            }
            if !entry_matches_type(
                entry.symlink,
                entry.r#virtual,
                entry.file,
                entry.directory,
                last,
            ) {
                return Ok(false);
            }
            parent = current;
        }
        Ok(true)
    }

    pub async fn read(&mut self, path: &str) -> Result<String, ApiResponse> {
        if !self.guard(path).await? {
            return Err(error("File not found", StatusCode::NOT_FOUND));
        }
        let stream = tokio::time::timeout(
            std::time::Duration::from_secs(15),
            self.client.get_servers_server_files_contents(
                self.server.uuid,
                &wings_api::servers_server_files_contents::get::Query {
                    file: Some(path.into()),
                    max_size: Some(self.max_bytes as u64),
                    ignored: self.server.subuser_ignored_files.clone(),
                    ..Default::default()
                },
            ),
        )
        .await
        .map_err(|_| error("File read timed out", StatusCode::SERVICE_UNAVAILABLE))?
        .map_err(|err| match err {
            wings_api::client::ApiHttpError::Http(StatusCode::NOT_FOUND, _) => {
                error("File not found", StatusCode::NOT_FOUND)
            }
            wings_api::client::ApiHttpError::Http(StatusCode::PAYLOAD_TOO_LARGE, _) => error(
                "File exceeds editing size limit",
                StatusCode::PAYLOAD_TOO_LARGE,
            ),
            _ => error("File read failed", StatusCode::SERVICE_UNAVAILABLE),
        })?;
        let mut bytes = Vec::new();
        stream
            .take(self.max_bytes as u64 + 1)
            .read_to_end(&mut bytes)
            .await
            .map_err(|_| error("File read failed", StatusCode::SERVICE_UNAVAILABLE))?;
        if !within_limit(bytes.len(), self.max_bytes) {
            return Err(error(
                "File exceeds editing size limit",
                StatusCode::PAYLOAD_TOO_LARGE,
            ));
        }
        String::from_utf8(bytes)
            .map_err(|_| error("File is not UTF-8", StatusCode::UNPROCESSABLE_ENTITY))
    }

    pub async fn write(&mut self, path: &str, content: &str) -> Result<(), ApiResponse> {
        if !within_limit(content.len(), self.max_bytes) {
            return Err(error(
                "File exceeds editing size limit",
                StatusCode::PAYLOAD_TOO_LARGE,
            ));
        }
        if !self.guard(path).await? {
            return Err(error("File not found", StatusCode::NOT_FOUND));
        }
        tokio::time::timeout(
            std::time::Duration::from_secs(15),
            self.client.post_servers_server_files_write(
                self.server.uuid,
                wings_api::client::AsyncRequestReader::new(std::io::Cursor::new(
                    content.as_bytes().to_vec(),
                )),
                &wings_api::servers_server_files_write::post::Query {
                    file: Some(path.into()),
                    user: Some(self.user),
                    ignored: self.server.subuser_ignored_files.clone(),
                    ..Default::default()
                },
            ),
        )
        .await
        .map_err(|_| error("File write timed out", StatusCode::SERVICE_UNAVAILABLE))?
        .map_err(|_| error("File write failed", StatusCode::SERVICE_UNAVAILABLE))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fingerprint_changes_with_content() {
        assert_ne!(fingerprint("a"), fingerprint("b"));
        assert_eq!(fingerprint("a"), fingerprint("a"));
    }

    #[test]
    fn links_and_virtual_entries_are_rejected() {
        assert!(!entry_matches_type(true, false, true, false, true));
        assert!(!entry_matches_type(false, true, true, false, true));
        assert!(!entry_matches_type(false, false, false, true, true));
        assert!(entry_matches_type(false, false, true, false, true));
        assert!(entry_matches_type(false, false, false, true, false));
    }

    #[test]
    fn size_limit_is_inclusive() {
        assert!(within_limit(MAX_EDIT_BYTES, MAX_EDIT_BYTES));
        assert!(!within_limit(MAX_EDIT_BYTES + 1, MAX_EDIT_BYTES));
    }
}
