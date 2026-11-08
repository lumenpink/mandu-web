use mandu_web::package_name;

#[test]
fn test_package_identity() {
    assert_eq!(package_name(), "mandu-web");
    assert_eq!(env!("CARGO_PKG_NAME"), "mandu-web");
}
