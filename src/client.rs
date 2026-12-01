use axum::{Json, extract::Path, http::StatusCode};
use serde::{Deserialize, Serialize};
use shared::{
    GetState, State,
    models::{
        server::{GetServer, GetServerActivityLogger},
        user::{GetPermissionManager, GetUser},
    },
    response::{ApiResponse, ApiResponseResult},
};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{
    files::{WingsFiles, fingerprint},
    models::{self, ConfigFile, Game},
};

#[derive(Serialize, ToSchema)]
struct Detection {
    game: Option<Game>,
    files: Vec<ConfigFile>,
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Path)]
struct FilePath {
    server: String,
    id: i64,
}

#[derive(Serialize, ToSchema)]
struct FileContent {
    file: ConfigFile,
    content: String,
    revision: String,
}

#[derive(Deserialize, ToSchema)]
struct SaveInput {
    content: String,
    expected_revision: String,
}

#[derive(Serialize, ToSchema)]
struct SaveResult {
    revision: String,
}

fn error(message: &'static str, status: StatusCode) -> ApiResponseResult {
    ApiResponse::error(message).with_status(status).ok()
}

fn authorize_files(
    mut check: impl FnMut(&'static str) -> Result<(), ApiResponse>,
    write: bool,
) -> Result<(), ApiResponse> {
    check("files.read")?;
    check("files.read-content")?;
    if write {
        check("files.create")?;
    }
    Ok(())
}

async fn defined_file(state: &State, id: i64) -> Result<ConfigFile, ApiResponse> {
    let file: Option<ConfigFile> = sqlx::query_as(
        "SELECT id,game_id,path,name,file_type,description FROM ily_gfs_configeditor_files WHERE id=$1"
    ).bind(id).fetch_optional(state.database.read()).await?;
    file.ok_or_else(|| {
        ApiResponse::error("Config file not found").with_status(StatusCode::NOT_FOUND)
    })
}

#[utoipa::path(get, path="/detect", responses((status=OK, body=Detection)))]
async fn detect(
    state: GetState,
    server: GetServer,
    user: GetUser,
    permissions: GetPermissionManager,
) -> ApiResponseResult {
    authorize_files(
        |permission| permissions.has_server_permission(permission),
        false,
    )?;
    let games = models::load_games(&state).await?;
    let mut access = WingsFiles::new(&state, server.0, user.uuid).await?;
    let mut selected = Detection {
        game: None,
        files: Vec::new(),
    };
    for candidate in games {
        let mut found = Vec::new();
        for file in candidate.files {
            match access.guard(&file.path).await {
                Ok(true) => found.push(file),
                Ok(false) => (),
                Err(err)
                    if err.status == StatusCode::BAD_REQUEST
                        || err.status == StatusCode::NOT_FOUND =>
                {
                    ()
                }
                Err(err) => return Err(err),
            }
        }
        if found.len() > selected.files.len() {
            selected = Detection {
                game: Some(candidate.game),
                files: found,
            };
        }
    }
    ApiResponse::new_serialized(selected).ok()
}

#[utoipa::path(get, path="/files/{id}", params(FilePath), responses((status=OK, body=FileContent)))]
async fn read_file(
    state: GetState,
    server: GetServer,
    user: GetUser,
    permissions: GetPermissionManager,
    logger: GetServerActivityLogger,
    Path(path): Path<FilePath>,
) -> ApiResponseResult {
    let _ = path.server;
    authorize_files(
        |permission| permissions.has_server_permission(permission),
        false,
    )?;
    let file = defined_file(&state, path.id).await?;
    let mut access = WingsFiles::new(&state, server.0, user.uuid).await?;
    let content = access.read(&file.path).await?;
    logger
        .log(
            "server:configeditor.read",
            serde_json::json!({"file":file.path}),
        )
        .await;
    ApiResponse::new_serialized(FileContent {
        file,
        revision: fingerprint(&content),
        content,
    })
    .ok()
}

#[utoipa::path(put, path="/files/{id}", params(FilePath), request_body=SaveInput, responses((status=OK, body=SaveResult)))]
async fn write_file(
    state: GetState,
    server: GetServer,
    user: GetUser,
    permissions: GetPermissionManager,
    logger: GetServerActivityLogger,
    Path(path): Path<FilePath>,
    Json(input): Json<SaveInput>,
) -> ApiResponseResult {
    let _ = path.server;
    authorize_files(
        |permission| permissions.has_server_permission(permission),
        true,
    )?;
    if input.expected_revision.len() != 64
        || !input
            .expected_revision
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return error("Invalid revision", StatusCode::BAD_REQUEST);
    }
    let file = defined_file(&state, path.id).await?;
    let mut access = WingsFiles::new(&state, server.0, user.uuid).await?;
    let current = access.read(&file.path).await?;
    if fingerprint(&current) != input.expected_revision {
        return error(
            "File changed since it was opened; reload before saving",
            StatusCode::CONFLICT,
        );
    }
    access.write(&file.path, &input.content).await?;
    logger
        .log(
            "server:configeditor.write",
            serde_json::json!({"file":file.path}),
        )
        .await;
    ApiResponse::new_serialized(SaveResult {
        revision: fingerprint(&input.content),
    })
    .ok()
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(detect))
        .routes(routes!(read_file, write_file))
        .layer(axum::extract::DefaultBodyLimit::max(1024 * 1024 + 4096))
        .with_state(state.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn allowed(grants: &[&str], write: bool) -> bool {
        authorize_files(
            |permission| {
                if grants.contains(&permission) {
                    Ok(())
                } else {
                    Err(ApiResponse::error("forbidden"))
                }
            },
            write,
        )
        .is_ok()
    }
    #[test]
    fn read_and_write_permissions_are_distinct() {
        assert!(!allowed(&["files.read"], false));
        assert!(allowed(&["files.read", "files.read-content"], false));
        assert!(!allowed(&["files.read", "files.read-content"], true));
        assert!(allowed(
            &["files.read", "files.read-content", "files.create"],
            true
        ));
    }
}
