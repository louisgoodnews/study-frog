//! Test of the assistant backend lifecycle, through a mock backend.

use studyfrog_agent::assistant_backend::{
    AssistantBackend, BackendConfig, BackendError, BackendStatus, new_backend_config,
};

struct MockBackend {
    status: BackendStatus,
}

impl AssistantBackend for MockBackend {
    fn status(&self) -> BackendStatus {
        self.status.clone()
    }
    fn start(&mut self, _config: &BackendConfig) -> Result<(), BackendError> {
        self.status = BackendStatus::Ready;
        Ok(())
    }
    fn stop(&mut self) -> Result<(), BackendError> {
        self.status = BackendStatus::Stopped;
        Ok(())
    }
    fn is_ready(&self) -> bool {
        self.status == BackendStatus::Ready
    }
}

#[test]
fn test_assistant_backend_lifecycle() {
    let mut backend = MockBackend {
        status: BackendStatus::Stopped,
    };
    assert_eq!(backend.status(), BackendStatus::Stopped);
    assert!(!backend.is_ready());

    let cfg = new_backend_config(
        std::path::PathBuf::from("/bin/true"),
        std::path::PathBuf::from("model.gguf"),
        "127.0.0.1".to_string(),
        18080,
    );

    backend.start(&cfg).unwrap();
    assert_eq!(backend.status(), BackendStatus::Ready);
    assert!(backend.is_ready());

    backend.stop().unwrap();
    assert_eq!(backend.status(), BackendStatus::Stopped);
    assert!(!backend.is_ready());
}
