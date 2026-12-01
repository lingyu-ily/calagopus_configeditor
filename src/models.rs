use serde::{Deserialize, Serialize};
use shared::State;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct Game {
    pub id: i64,
    pub game_type: String,
    pub game_name: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow, ToSchema)]
pub struct ConfigFile {
    pub id: i64,
    pub game_id: i64,
    pub path: String,
    pub name: String,
    pub file_type: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct GameWithFiles {
    #[serde(flatten)]
    pub game: Game,
    pub files: Vec<ConfigFile>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GameInput {
    pub game_type: String,
    pub game_name: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FileInput {
    pub path: String,
    pub name: String,
    pub file_type: String,
    #[serde(default)]
    pub description: String,
}

pub const FILE_TYPES: &[&str] = &[
    "properties",
    "yaml",
    "yml",
    "ini",
    "toml",
    "cfg",
    "conf",
    "config",
    "json",
    "xml",
    "txt",
    "text",
    "env",
    "sh",
    "bash",
    "sql",
];

pub fn valid_relative_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 1024
        && !path.contains(['\\', ':'])
        && !path.chars().any(char::is_control)
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

pub fn validate_game(input: &GameInput) -> Result<(), &'static str> {
    if input.game_type.is_empty()
        || input.game_type.len() > 255
        || !input
            .game_type
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        || input.game_name.trim().is_empty()
        || input.game_name.len() > 255
    {
        return Err("Invalid game identifier or name");
    }
    Ok(())
}

pub fn validate_file(input: &FileInput) -> Result<(), &'static str> {
    if !valid_relative_path(&input.path)
        || input.name.trim().is_empty()
        || input.name.len() > 255
        || input.description.len() > 4096
        || !FILE_TYPES.contains(&input.file_type.as_str())
    {
        return Err("Invalid config file path, name, description, or type");
    }
    Ok(())
}

pub async fn load_games(state: &State) -> Result<Vec<GameWithFiles>, sqlx::Error> {
    let games: Vec<Game> = sqlx::query_as(
        "SELECT id, game_type, game_name FROM ily_gfs_configeditor_games ORDER BY game_name, id",
    )
    .fetch_all(state.database.read())
    .await?;
    let files: Vec<ConfigFile> = sqlx::query_as(
        "SELECT id, game_id, path, name, file_type, description FROM ily_gfs_configeditor_files ORDER BY id"
    ).fetch_all(state.database.read()).await?;
    Ok(games
        .into_iter()
        .map(|game| GameWithFiles {
            files: files
                .iter()
                .filter(|file| file.game_id == game.id)
                .cloned()
                .collect(),
            game,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_server_relative() {
        for path in [
            "",
            "/server.cfg",
            "../server.cfg",
            "a/../b",
            "a//b",
            "a\\b",
            "C:/a",
            "a/./b",
        ] {
            assert!(!valid_relative_path(path), "{path}");
        }
        assert!(valid_relative_path("ShooterGame/Saved/Config/Game.ini"));
    }

    #[test]
    fn admin_inputs_reject_invalid_identifiers_and_files() {
        assert!(
            validate_game(&GameInput {
                game_type: "minecraft".into(),
                game_name: "Minecraft".into()
            })
            .is_ok()
        );
        assert!(
            validate_game(&GameInput {
                game_type: "../other".into(),
                game_name: "Other".into()
            })
            .is_err()
        );
        assert!(
            validate_file(&FileInput {
                path: "server.properties".into(),
                name: "Server".into(),
                file_type: "properties".into(),
                description: "".into()
            })
            .is_ok()
        );
        assert!(
            validate_file(&FileInput {
                path: "../secret".into(),
                name: "Secret".into(),
                file_type: "properties".into(),
                description: "".into()
            })
            .is_err()
        );
        assert!(
            validate_file(&FileInput {
                path: "server.cfg".into(),
                name: "Server".into(),
                file_type: "exe".into(),
                description: "".into()
            })
            .is_err()
        );
    }
}
