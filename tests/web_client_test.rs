use mandu_web::{package_name, package_version};

#[test]
fn test_package_identity() {
    assert_eq!(package_name(), "mandu-web");
    assert_eq!(env!("CARGO_PKG_NAME"), "mandu-web");
}

#[test]
fn test_package_version_and_metadata() {
    assert!(!package_version().is_empty());
    assert_eq!(package_version(), env!("CARGO_PKG_VERSION"));
}
