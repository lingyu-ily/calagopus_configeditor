use axum::{Json, extract::Path, http::StatusCode};
use serde::Serialize;
use shared::{
    GetState, State,
    models::{admin_activity::GetAdminActivityLogger, user::GetPermissionManager},
    response::{ApiResponse, ApiResponseResult},
};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::models::{self, ConfigFile, FileInput, Game, GameInput, GameWithFiles};

#[derive(Serialize, ToSchema)]
struct GamesResponse {
    games: Vec<GameWithFiles>,
}

fn bad(message: &'static str, status: StatusCode) -> ApiResponseResult {
    ApiResponse::error(message).with_status(status).ok()
}

fn unique(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

#[utoipa::path(get, path="/games", responses((status=OK, body=GamesResponse)))]
async fn games(state: GetState, permissions: GetPermissionManager) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    ApiResponse::new_serialized(GamesResponse {
        games: models::load_games(&state).await?,
    })
    .ok()
}

#[utoipa::path(post, path="/games", request_body=GameInput, responses((status=OK, body=Game)))]
async fn create_game(
    state: GetState,
    permissions: GetPermissionManager,
    logger: GetAdminActivityLogger,
    Json(input): Json<GameInput>,
) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    if let Err(message) = models::validate_game(&input) {
        return bad(message, StatusCode::BAD_REQUEST);
    }
    let result: Result<Game, _> = sqlx::query_as(
        "INSERT INTO ily_gfs_configeditor_games (game_type, game_name) VALUES ($1, $2) RETURNING id, game_type, game_name"
    ).bind(&input.game_type).bind(input.game_name.trim()).fetch_one(state.database.write()).await;
    let game = match result {
        Ok(game) => game,
        Err(err) if unique(&err) => {
            return bad("Game identifier already exists", StatusCode::CONFLICT);
        }
        Err(err) => return Err(err.into()),
    };
    logger
        .log(
            "settings:extensions.configeditor.game-create",
            serde_json::json!({"id":game.id}),
        )
        .await;
    ApiResponse::new_serialized(game).ok()
}

#[utoipa::path(put, path="/games/{id}", request_body=GameInput, responses((status=OK, body=Game)))]
async fn update_game(
    state: GetState,
    permissions: GetPermissionManager,
    logger: GetAdminActivityLogger,
    Path(id): Path<i64>,
    Json(input): Json<GameInput>,
) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    if let Err(message) = models::validate_game(&input) {
        return bad(message, StatusCode::BAD_REQUEST);
    }
    let result: Result<Option<Game>, _> = sqlx::query_as(
        "UPDATE ily_gfs_configeditor_games SET game_type=$2, game_name=$3 WHERE id=$1 RETURNING id, game_type, game_name"
    ).bind(id).bind(&input.game_type).bind(input.game_name.trim()).fetch_optional(state.database.write()).await;
    let game = match result {
        Ok(Some(game)) => game,
        Ok(None) => return bad("Game not found", StatusCode::NOT_FOUND),
        Err(err) if unique(&err) => {
            return bad("Game identifier already exists", StatusCode::CONFLICT);
        }
        Err(err) => return Err(err.into()),
    };
    logger
        .log(
            "settings:extensions.configeditor.game-update",
            serde_json::json!({"id":id}),
        )
        .await;
    ApiResponse::new_serialized(game).ok()
}

#[utoipa::path(delete, path="/games/{id}", responses((status=OK)))]
async fn delete_game(
    state: GetState,
    permissions: GetPermissionManager,
    logger: GetAdminActivityLogger,
    Path(id): Path<i64>,
) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    let result = sqlx::query("DELETE FROM ily_gfs_configeditor_games WHERE id=$1")
        .bind(id)
        .execute(state.database.write())
        .await?;
    if result.rows_affected() == 0 {
        return bad("Game not found", StatusCode::NOT_FOUND);
    }
    logger
        .log(
            "settings:extensions.configeditor.game-delete",
            serde_json::json!({"id":id}),
        )
        .await;
    ApiResponse::new_serialized(serde_json::json!({"success":true})).ok()
}

#[utoipa::path(post, path="/games/{game_id}/files", request_body=FileInput, responses((status=OK, body=ConfigFile)))]
async fn create_file(
    state: GetState,
    permissions: GetPermissionManager,
    logger: GetAdminActivityLogger,
    Path(game_id): Path<i64>,
    Json(input): Json<FileInput>,
) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    if let Err(message) = models::validate_file(&input) {
        return bad(message, StatusCode::BAD_REQUEST);
    }
    let result: Result<ConfigFile, _> = sqlx::query_as(
        "INSERT INTO ily_gfs_configeditor_files (game_id,path,name,file_type,description) VALUES ($1,$2,$3,$4,$5) RETURNING id,game_id,path,name,file_type,description"
    ).bind(game_id).bind(&input.path).bind(input.name.trim()).bind(&input.file_type).bind(&input.description)
        .fetch_one(state.database.write()).await;
    let file = match result {
        Ok(file) => file,
        Err(err) if unique(&err) => {
            return bad(
                "Config file path already exists for this game",
                StatusCode::CONFLICT,
            );
        }
        Err(sqlx::Error::Database(ref db)) if db.code().as_deref() == Some("23503") => {
            return bad("Game not found", StatusCode::NOT_FOUND);
        }
        Err(err) => return Err(err.into()),
    };
    logger
        .log(
            "settings:extensions.configeditor.file-create",
            serde_json::json!({"id":file.id,"game_id":game_id}),
        )
        .await;
    ApiResponse::new_serialized(file).ok()
}

#[utoipa::path(put, path="/files/{id}", request_body=FileInput, responses((status=OK, body=ConfigFile)))]
async fn update_file(
    state: GetState,
    permissions: GetPermissionManager,
    logger: GetAdminActivityLogger,
    Path(id): Path<i64>,
    Json(input): Json<FileInput>,
) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    if let Err(message) = models::validate_file(&input) {
        return bad(message, StatusCode::BAD_REQUEST);
    }
    let result: Result<Option<ConfigFile>, _> = sqlx::query_as(
        "UPDATE ily_gfs_configeditor_files SET path=$2,name=$3,file_type=$4,description=$5 WHERE id=$1 RETURNING id,game_id,path,name,file_type,description"
    ).bind(id).bind(&input.path).bind(input.name.trim()).bind(&input.file_type).bind(&input.description)
        .fetch_optional(state.database.write()).await;
    let file = match result {
        Ok(Some(file)) => file,
        Ok(None) => return bad("Config file not found", StatusCode::NOT_FOUND),
        Err(err) if unique(&err) => {
            return bad(
                "Config file path already exists for this game",
                StatusCode::CONFLICT,
            );
        }
        Err(err) => return Err(err.into()),
    };
    logger
        .log(
            "settings:extensions.configeditor.file-update",
            serde_json::json!({"id":id}),
        )
        .await;
    ApiResponse::new_serialized(file).ok()
}

#[utoipa::path(delete, path="/files/{id}", responses((status=OK)))]
async fn delete_file(
    state: GetState,
    permissions: GetPermissionManager,
    logger: GetAdminActivityLogger,
    Path(id): Path<i64>,
) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    let result = sqlx::query("DELETE FROM ily_gfs_configeditor_files WHERE id=$1")
        .bind(id)
        .execute(state.database.write())
        .await?;
    if result.rows_affected() == 0 {
        return bad("Config file not found", StatusCode::NOT_FOUND);
    }
    logger
        .log(
            "settings:extensions.configeditor.file-delete",
            serde_json::json!({"id":id}),
        )
        .await;
    ApiResponse::new_serialized(serde_json::json!({"success":true})).ok()
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(games, create_game))
        .routes(routes!(update_game, delete_game))
        .routes(routes!(create_file))
        .routes(routes!(update_file, delete_file))
        .layer(axum::extract::DefaultBodyLimit::max(16 * 1024))
        .with_state(state.clone())
}
