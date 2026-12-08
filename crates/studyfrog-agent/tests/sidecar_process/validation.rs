//! Tests of the loopback host check and of sidecar configuration validation.

use studyfrog_agent::sidecar_types::{
    SidecarError, default_sidecar_config, is_loopback_host, sidecar_config_with_api_key,
    sidecar_config_with_port, validate_sidecar_config,
};

#[test]
fn test_loopback_host_validation() {
    assert!(is_loopback_host("127.0.0.1"));
    assert!(is_loopback_host("localhost"));
    assert!(is_loopback_host("::1"));
    assert!(!is_loopback_host("0.0.0.0"));
    assert!(!is_loopback_host("192.168.1.100"));
}

#[test]
fn test_sidecar_config_and_validation() {
    let mut cfg = default_sidecar_config();
    assert_eq!(cfg.binary_path, "llama-server");
    assert_eq!(cfg.host, "127.0.0.1");
    assert!(validate_sidecar_config(&cfg).is_ok());

    cfg = sidecar_config_with_port(cfg, 18050);
    assert_eq!(cfg.port, 18050);

    cfg = sidecar_config_with_api_key(cfg, "secret_key".to_string());
    assert_eq!(cfg.api_key.as_deref(), Some("secret_key"));

    let mut invalid = cfg.clone();
    invalid.binary_path = "".to_string();
    assert!(matches!(
        validate_sidecar_config(&invalid),
        Err(SidecarError::InvalidConfig(_))
    ));

    invalid = cfg.clone();
    invalid.host = "192.168.0.1".to_string();
    assert!(matches!(
        validate_sidecar_config(&invalid),
        Err(SidecarError::InvalidConfig(_))
    ));

    invalid = cfg.clone();
    invalid.context_size = 0;
    assert!(matches!(
        validate_sidecar_config(&invalid),
        Err(SidecarError::InvalidConfig(_))
    ));
}
