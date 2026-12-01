CREATE TABLE ily_gfs_configeditor_games (
    id BIGSERIAL PRIMARY KEY,
    game_type VARCHAR(255) NOT NULL UNIQUE,
    game_name VARCHAR(255) NOT NULL
);

CREATE TABLE ily_gfs_configeditor_files (
    id BIGSERIAL PRIMARY KEY,
    game_id BIGINT NOT NULL REFERENCES ily_gfs_configeditor_games(id) ON DELETE CASCADE,
    path VARCHAR(1024) NOT NULL,
    name VARCHAR(255) NOT NULL,
    file_type VARCHAR(50) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    UNIQUE (game_id, path)
);

INSERT INTO ily_gfs_configeditor_games (game_type, game_name) VALUES
    ('minecraft', 'Minecraft'),
    ('ark', 'ARK: Survival Evolved'),
    ('rust', 'Rust'),
    ('fivem', 'FiveM');

INSERT INTO ily_gfs_configeditor_files (game_id, path, name, file_type)
SELECT g.id, v.path, v.name, v.file_type
FROM (VALUES
    ('minecraft', 'server.properties', 'Server Properties', 'properties'),
    ('minecraft', 'bukkit.yml', 'Bukkit Config', 'yaml'),
    ('minecraft', 'spigot.yml', 'Spigot Config', 'yaml'),
    ('minecraft', 'paper.yml', 'Paper Config', 'yaml'),
    ('minecraft', 'config/paper-global.yml', 'Paper Global Config', 'yaml'),
    ('minecraft', 'config/paper-world-defaults.yml', 'Paper World Defaults', 'yaml'),
    ('minecraft', 'velocity.toml', 'Velocity Config', 'toml'),
    ('ark', 'ShooterGame/Saved/Config/LinuxServer/GameUserSettings.ini', 'Game User Settings', 'ini'),
    ('ark', 'ShooterGame/Saved/Config/LinuxServer/Game.ini', 'Game Config', 'ini'),
    ('rust', 'server/rust/cfg/server.cfg', 'Server Config', 'cfg'),
    ('rust', 'server/rust/cfg/users.cfg', 'Users Config', 'cfg'),
    ('rust', 'server/rust/cfg/bans.cfg', 'Bans Config', 'cfg'),
    ('rust', 'server/rust/cfg/serverauto.cfg', 'Server Auto Config', 'cfg'),
    ('fivem', 'server.cfg', 'Server Config', 'cfg')
) AS v(game_type, path, name, file_type)
JOIN ily_gfs_configeditor_games g ON g.game_type = v.game_type;
