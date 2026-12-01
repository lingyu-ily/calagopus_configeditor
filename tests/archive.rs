#[test]
#[ignore = "Set CONFIGEDITOR_ARCHIVE to a freshly packaged .c7s.zip"]
fn archive_passes_calagopus_122_validation() {
    let path = std::env::var("CONFIGEDITOR_ARCHIVE").expect("CONFIGEDITOR_ARCHIVE");
    let mut archive = shared::extensions::distr::ExtensionDistrFile::parse_from_reader(
        std::fs::File::open(path).unwrap(),
    )
    .unwrap();
    archive.validate().unwrap();
    archive.metadata_toml.check_panel_version(false).unwrap();
    assert_eq!(archive.metadata_toml.package_name, "ily.gfs.configeditor");
    assert_eq!(archive.metadata_toml.panel_version.to_string(), ">=1.2.2");
    let migrations = archive.get_migrations().unwrap();
    assert_eq!(migrations.len(), 1);
    for game in ["minecraft", "ark", "rust", "fivem"] {
        assert!(migrations[0].sql.contains(&format!("('{game}',")));
    }
    assert!(
        migrations[0]
            .sql_down
            .contains("DROP TABLE IF EXISTS ily_gfs_configeditor_games")
    );
    let backend = tempfile::tempdir().unwrap();
    let frontend = tempfile::tempdir().unwrap();
    archive.extract_backend(backend.path()).unwrap();
    archive.extract_frontend(frontend.path()).unwrap();
    assert!(backend.path().join("src/lib.rs").is_file());
    assert!(frontend.path().join("src/index.tsx").is_file());
}
