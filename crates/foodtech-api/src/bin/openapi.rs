//! Validates the committed `openapi/openapi.json` dump.

use std::process::ExitCode;

use foodtech_api::openapi_document;

fn main() -> ExitCode {
    let doc = openapi_document();
    if doc["openapi"].as_str() != Some("3.0.3") {
        eprintln!("openapi version missing or unexpected");
        return ExitCode::FAILURE;
    }
    for path in [
        "/v1/equipment",
        "/v1/i18n/{locale}",
        "/v1/i18n/locale",
        "/v1/me/equipment",
        "/v1/me/manufacturer",
        "/v1/me/contact-requests",
        "/v1/me/equipment/{id}/images/upload",
        "/v1/admin/industries",
    ] {
        if doc["paths"][path].is_null() {
            eprintln!("missing {path} path");
            return ExitCode::FAILURE;
        }
    }
    println!("openapi/openapi.json ok");
    ExitCode::SUCCESS
}
