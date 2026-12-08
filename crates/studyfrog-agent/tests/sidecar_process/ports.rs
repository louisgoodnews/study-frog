//! Tests of port ranges and of ephemeral and available port allocation.

use studyfrog_agent::sidecar_process::{
    allocate_ephemeral_port, find_available_loopback_port, is_port_available,
};
use studyfrog_agent::sidecar_types::{
    PortError, default_port_range, new_port_range, port_range_contains,
};

use super::support::port_probe_guard;

#[test]
fn test_port_range_and_allocation() {
    let _guard = port_probe_guard();
    let r = new_port_range(18000, 18010).unwrap();
    assert!(port_range_contains(&r, 18000));
    assert!(port_range_contains(&r, 18005));
    assert!(!port_range_contains(&r, 17999));
    assert!(!port_range_contains(&r, 18011));

    assert!(matches!(
        new_port_range(0, 100),
        Err(PortError::InvalidRange(0, 100))
    ));
    assert!(matches!(
        new_port_range(100, 50),
        Err(PortError::InvalidRange(100, 50))
    ));

    let port = allocate_ephemeral_port().unwrap();
    assert!(port > 0);

    let def_range = default_port_range();
    let found = find_available_loopback_port(&def_range).unwrap();
    assert!(port_range_contains(&def_range, found));
    assert!(is_port_available("127.0.0.1", found));
}
