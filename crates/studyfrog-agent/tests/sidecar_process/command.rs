//! Test of the command line built for a sidecar process.

use studyfrog_agent::sidecar_process::build_sidecar_command;
use studyfrog_agent::sidecar_types::new_sidecar_config;

#[test]
fn test_build_sidecar_command() {
    let mut cfg = new_sidecar_config("test-server", "model.gguf");
    cfg.api_key = Some("test-token".to_string());
    cfg.threads = Some(4);
    cfg.extra_args = vec!["--verbose".to_string()];

    let cmd = build_sidecar_command(&cfg, 18080);
    let prog = cmd.get_program().to_string_lossy();
    assert_eq!(prog, "test-server");

    let args: Vec<String> = cmd
        .get_args()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert!(args.contains(&"--host".to_string()));
    assert!(args.contains(&"127.0.0.1".to_string()));
    assert!(args.contains(&"--port".to_string()));
    assert!(args.contains(&"18080".to_string()));
    assert!(args.contains(&"-m".to_string()));
    assert!(args.contains(&"model.gguf".to_string()));
    assert!(args.contains(&"-t".to_string()));
    assert!(args.contains(&"4".to_string()));
    assert!(args.contains(&"--verbose".to_string()));

    let envs: Vec<_> = cmd.get_envs().collect();
    let has_key = envs.iter().any(|(k, v)| {
        *k == "LLAMA_API_KEY"
            && v.map(|s| s.to_string_lossy() == "test-token")
                .unwrap_or(false)
    });
    assert!(has_key);
}
