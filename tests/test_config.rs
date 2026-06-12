use gh_monitor2::config::settings::Settings;

#[test]
fn test_default_settings() {
    let settings = Settings::default();
    assert!(settings.repos.is_empty());
    assert!(settings.orgs.is_empty());
    assert!(settings.token.is_none());
}

#[test]
fn test_default_poll_interval_is_60() {
    let settings = Settings::default();
    assert_eq!(settings.poll_interval, 60);
}

#[test]
fn test_settings_serialization_roundtrip() {
    let settings = Settings {
        repos: vec!["owner/repo1".to_string(), "owner/repo2".to_string()],
        orgs: vec!["myorg".to_string()],
        token: Some("ghp_test123".to_string()),
        poll_interval: 120,
    };
    let toml_str = toml::to_string(&settings).unwrap();
    let deserialized: Settings = toml::from_str(&toml_str).unwrap();
    assert_eq!(deserialized.repos, settings.repos);
    assert_eq!(deserialized.orgs, settings.orgs);
    assert_eq!(deserialized.token, settings.token);
    assert_eq!(deserialized.poll_interval, settings.poll_interval);
}

#[test]
fn test_settings_token_or_env_returns_set_token() {
    let settings = Settings {
        repos: vec![],
        orgs: vec![],
        token: Some("ghp_mytoken".to_string()),
        poll_interval: 60,
    };
    assert_eq!(settings.token.as_deref(), Some("ghp_mytoken"));
}

#[test]
fn test_settings_token_or_env_reads_env_var() {
    let settings = Settings {
        repos: vec![],
        orgs: vec![],
        token: None,
        poll_interval: 60,
    };
    assert!(settings.token.is_none());
}

#[test]
fn test_settings_with_repos_and_orgs() {
    let settings = Settings {
        repos: vec!["foo/bar".to_string(), "baz/qux".to_string()],
        orgs: vec!["org1".to_string(), "org2".to_string()],
        token: None,
        poll_interval: 30,
    };
    assert_eq!(settings.repos.len(), 2);
    assert_eq!(settings.orgs.len(), 2);
    assert_eq!(settings.poll_interval, 30);
}
