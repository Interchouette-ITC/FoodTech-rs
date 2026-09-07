//! Validates the committed `openapi/openapi.json` dump.

use std::process::ExitCode;

use foodtech_api::openapi_document;

fn main() -> ExitCode {
    let doc = openapi_document();
    if doc["openapi"].as_str() != Some("3.0.3") {
        eprintln!("openapi version missing or unexpected");
        return ExitCode::FAILURE;
    }
    if doc["paths"]["/v1/equipment"].is_null() {
        eprintln!("missing /v1/equipment path");
        return ExitCode::FAILURE;
    }
    println!("openapi/openapi.json ok");
    ExitCode::SUCCESS
}
