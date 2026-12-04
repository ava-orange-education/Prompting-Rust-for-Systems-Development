use octocrab::Octocrab;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
struct ReviewConfig {
    rules: Vec<ReviewRule>,
    ignore_patterns: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ReviewRule {
    name: String,
    prompt_template: String,
    severity: Severity,
    file_patterns: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
enum Severity {
    Error,
    Warning,
    Info,
}

async fn review_pull_request(
    pr_number: u64,
    repo_owner: &str,
    repo_name: &str,
    config: &ReviewConfig,
) -> Result<Vec<ReviewComment>, Box<dyn std::error::Error>> {
    let octocrab = Octocrab::builder()
        .personal_token(std::env::var("GITHUB_TOKEN")?)
        .build()?;

    let pr = octocrab
        .pulls(repo_owner, repo_name)
        .get(pr_number)
        .await?;

    let files = octocrab
        .pulls(repo_owner, repo_name)
        .list_files(pr_number)
        .await?;

    let mut comments = Vec::new();

    for file in files {
        if should_ignore_file(&file.filename, &config.ignore_patterns) {
            continue;
        }

        let rules = find_applicable_rules(&file.filename, &config.rules);

        for rule in rules {
            let review = perform_review(&file, rule).await?;
            if let Some(comment) = review {
                comments.push(comment);
            }
        }
    }

    Ok(comments)
}

#[derive(Debug)]
struct ReviewComment {
    path: String,
    line: Option<u64>,
    body: String,
    severity: Severity,
}

async fn perform_review(
    file: &octocrab::models::pulls::FileDiff,
    rule: &ReviewRule,
) -> Result<Option<ReviewComment>, Box<dyn std::error::Error>> {
    let diff = file.patch.as_ref().ok_or("No patch available")?;

    let prompt = format!(
        "{}\n\nFile: {}\n\nChanges:\n```diff\n{}\n```",
        rule.prompt_template,
        file.filename,
        diff
    );

    let response = query_claude(&prompt).await?;

    if response.contains("No issues found") {
        return Ok(None);
    }

    Ok(Some(ReviewComment {
        path: file.filename.clone(),
        line: extract_line_number(&response),
        body: response,
        severity: rule.severity.clone(),
    }))
}
