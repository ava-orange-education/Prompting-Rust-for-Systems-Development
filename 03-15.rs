use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Write};
use std::process::Command;

#[derive(Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: Option<serde_json::Value>,
    method: String,
    params: Option<serde_json::Value>,
}

#[derive(Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Serialize)]
struct JsonRpcError {
    code: i32,
    message: String,
}

fn handle_request(request: JsonRpcRequest) -> JsonRpcResponse {
    match request.method.as_str() {
        "get_dependencies" => {
            // Run cargo metadata to get dependency information
            let output = Command::new("cargo")
                .args(&["metadata", "--format-version=1", "--no-deps"])
                .output();

            match output {
                Ok(output) if output.status.success() => {
                    let metadata: serde_json::Value =
                        serde_json::from_slice(&output.stdout).unwrap_or(serde_json::json!({}));

                    JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id: request.id,
                        result: Some(metadata),
                        error: None,
                    }
                }
                Ok(output) => JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32603,
                        message: String::from_utf8_lossy(&output.stderr).to_string(),
                    }),
                },
                Err(e) => JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32603,
                        message: format!("Failed to run cargo: {}", e),
                    }),
                },
            }
        }
        "list_features" => {
            // Extract workspace members and their features
            let output = Command::new("cargo")
                .args(&["metadata", "--format-version=1"])
                .output();

            match output {
                Ok(output) if output.status.success() => {
                    let metadata: serde_json::Value =
                        serde_json::from_slice(&output.stdout).unwrap_or(serde_json::json!({}));

                    // Extract package features
                    let packages = metadata["packages"].as_array();
                    let features: Vec<_> = packages
                        .map(|pkgs| {
                            pkgs.iter()
                                .map(|pkg| {
                                    serde_json::json!({
                                        "name": pkg["name"],
                                        "features": pkg["features"]
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();

                    JsonRpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id: request.id,
                        result: Some(serde_json::json!({ "features": features })),
                        error: None,
                    }
                }
                Ok(output) => JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32603,
                        message: String::from_utf8_lossy(&output.stderr).to_string(),
                    }),
                },
                Err(e) => JsonRpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: None,
                    error: Some(JsonRpcError {
                        code: -32603,
                        message: format!("Failed to run cargo: {}", e),
                    }),
                },
            }
        }
        _ => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: None,
            error: Some(JsonRpcError {
                code: -32601,
                message: format!("Method not found: {}", request.method),
            }),
        },
    }
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let request: JsonRpcRequest = match serde_json::from_str(&line) {
            Ok(req) => req,
            Err(e) => {
                eprintln!("Failed to parse request: {}", e);
                continue;
            }
        };

        let response = handle_request(request);
        let response_json = serde_json::to_string(&response)?;

        writeln!(stdout, "{}", response_json)?;
        stdout.flush()?;
    }

    Ok(())
}
