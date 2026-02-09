use serde_yaml::Value;

fn load_openapi() -> Value {
    let spec = std::fs::read_to_string("openapi.yaml").expect("read openapi.yaml");
    serde_yaml::from_str(&spec).expect("parse openapi.yaml")
}

#[test]
fn openapi_contains_required_paths() {
    let spec = load_openapi();
    let paths = spec
        .get("paths")
        .and_then(Value::as_mapping)
        .expect("paths mapping");

    let required = [
        "/health",
        "/metrics",
        "/v1/auth/register",
        "/v1/auth/login",
        "/v1/keys",
        "/v1/files",
        "/v1/files/{id}",
        "/v1/files/{id}/meta",
        "/public/{id}",
    ];

    for path in required {
        assert!(paths.contains_key(&Value::from(path)), "missing path {path}");
    }
}

#[test]
fn openapi_defines_api_key_security() {
    let spec = load_openapi();
    let schemes = spec
        .get("components")
        .and_then(|c| c.get("securitySchemes"))
        .and_then(Value::as_mapping)
        .expect("securitySchemes mapping");

    let api_key = schemes
        .get(&Value::from("ApiKeyAuth"))
        .and_then(Value::as_mapping)
        .expect("ApiKeyAuth scheme");

    let scheme_type = api_key
        .get(&Value::from("type"))
        .and_then(Value::as_str)
        .expect("type");

    assert_eq!(scheme_type, "apiKey");
}
