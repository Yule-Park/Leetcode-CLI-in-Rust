use clap::{Parser, Subcommand};
use std::error::Error;
use std::io;
use std::path::PathBuf;
mod validator;

#[derive(Parser)]
#[command(version, about, disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Submit {
        problem_id: u32,
        file: PathBuf,
    },
    Identity,
    Status {
        submission_id: u64,
        slug: Option<String>,
    },
    Help,
}

pub fn submit(problem_id: u32, file: PathBuf) -> Result<(), Box<dyn Error>> {
    println!("Problem ID: {}", problem_id);
    println!("File: {}", file.display());

    let language = match validator::language_exists(&file) {
        Ok(language) => language,
        Err(error) => return Err(Box::new(error)),
    };

    let file_str = match std::fs::read_to_string(&file) {
        Ok(contents) => contents,
        Err(error) => return Err(Box::new(error)),
    };

    let slug = find_problem_slug(problem_id)?.ok_or("Problem ID not found.")?;
    let problem_url = format!("https://leetcode.com/problems/{slug}/");
    let internal_id = get_internal_question_id(problem_id)?;

    let lang = match language {
        validator::Language::Cpp => "cpp",
        validator::Language::Python => "python3",
        validator::Language::Java => "java",
        validator::Language::Rust => "rust",
    };

    let session = std::env::var("LEETCODE_SESSION")
        .map_err(|_| "Set LEETCODE_SESSION in this terminal first.")?;
    let csrf = std::env::var("LEETCODE_CSRFTOKEN")
        .map_err(|_| "Set LEETCODE_CSRFTOKEN in this terminal first.")?;

    let response = Client::new()
        .post(format!("{problem_url}submit/"))
        .header(
            "Cookie",
            format!("LEETCODE_SESSION={session}; csrftoken={csrf}"),
        )
        .header("X-CSRFToken", csrf)
        .header("Referer", &problem_url)
        .json(&json!({
            "lang": lang,
            "question_id": internal_id,
            "typed_code": file_str,
        }))
        .send()?;

    let status = response.status();
    if !status.is_success() {
        let body = response.text()?;
        if body.trim().is_empty() {
            return Err(format!("Submission failed ({status}): empty response body").into());
        }
        return Err(format!("Submission failed ({status}): {}", body.trim()).into());
    }

    let response: Value = response.json()?;

    let submission_id = response["submission_id"]
        .as_u64()
        .ok_or("LeetCode did not return a submission ID.")?;

    println!("Submission ID: {submission_id}");
    wait_for_verdict(submission_id, Some(&slug))
}

use reqwest::blocking::Client;
use serde_json::{Value, json};

fn find_problem_slug(public_id: u32) -> Result<Option<String>, Box<dyn Error>> {
    let query = r#"
        query problemsetQuestionList(
            $categorySlug: String,
            $limit: Int,
            $skip: Int,
            $filters: QuestionListFilterInput
        ) {
            questionList(
                categorySlug: $categorySlug,
                limit: $limit,
                skip: $skip,
                filters: $filters
            ) {
                data {
                    questionFrontendId
                    titleSlug
                }
            }
        }
    "#;

    let _client = Client::new();
    let limit = 100;
    let mut skip = 0;

    loop {
        let response = Client::new()
            .post("https://leetcode.com/graphql")
            .json(&json!({
                "query": query,
                "variables": {
                    "categorySlug": "",
                    "limit": limit,
                    "skip": skip,
                    "filters": {}
                }
            }))
            .send()?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text()?;
            let detail = if body.trim().is_empty() {
                "LeetCode returned an empty response body."
            } else {
                body.trim()
            };
            return Err(format!("Submission failed ({status}): {detail}").into());
        }

        let response: Value = response.json()?;

        let questions = response
            .pointer("/data/questionList/data")
            .and_then(Value::as_array)
            .ok_or("GraphQL response did not contain the question list")?;

        if questions.is_empty() {
            return Ok(None);
        }

        for question in questions {
            let id = question
                .get("questionFrontendId")
                .and_then(Value::as_str)
                .and_then(|id| id.parse::<u32>().ok());

            if id == Some(public_id) {
                return Ok(question
                    .get("titleSlug")
                    .and_then(Value::as_str)
                    .map(str::to_owned));
            }
        }

        skip += limit;
    }
}

fn get_internal_question_id(public_id: u32) -> Result<String, Box<dyn Error>> {
    let Some(slug) = find_problem_slug(public_id)? else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("LeetCode problem {public_id} was not found"),
        )
        .into());
    };
    let query = r#"
        query questionData($titleSlug: String!) {
            question(titleSlug: $titleSlug) {
                questionId
            }
        }
    "#;

    let response: Value = Client::new()
        .post("https://leetcode.com/graphql")
        .json(&json!({
            "query": query,
            "variables": { "titleSlug": slug }
        }))
        .send()?
        .error_for_status()?
        .json()?;

    if let Some(errors) = response.get("errors") {
        return Err(
            io::Error::new(io::ErrorKind::Other, format!("GraphQL error: {errors}")).into(),
        );
    }

    let id = response
        .pointer("/data/question/questionId")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "GraphQL response did not contain a question ID",
            )
        })?;

    Ok(id.to_owned())
}

fn identity() -> Result<(), Box<dyn Error>> {
    let session = std::env::var("LEETCODE_SESSION")
        .map_err(|_| "Set LEETCODE_SESSION in this terminal first.")?;
    let csrf = std::env::var("LEETCODE_CSRFTOKEN")
        .map_err(|_| "Set LEETCODE_CSRFTOKEN in this terminal first.")?;

    let response: Value = Client::new()
        .post("https://leetcode.com/graphql/")
        .header(
            "Cookie",
            format!("LEETCODE_SESSION={session}; csrftoken={csrf}"),
        )
        .header("X-CSRFToken", csrf)
        .header("Referer", "https://leetcode.com/")
        .json(&json!({
            "query": "{ userStatus { isSignedIn username } }"
        }))
        .send()?
        .error_for_status()?
        .json()?;

    let signed_in = response
        .pointer("/data/userStatus/isSignedIn")
        .and_then(Value::as_bool)
        .ok_or("LeetCode did not return a sign-in status.")?;

    if !signed_in {
        return Err("LeetCode did not recognize this session.".into());
    }

    let username = response
        .pointer("/data/userStatus/username")
        .and_then(Value::as_str)
        .ok_or("LeetCode did not return a username.")?;

    println!("Signed in as {username}");
    Ok(())
}

fn wait_for_verdict(submission_id: u64, slug: Option<&str>) -> Result<(), Box<dyn Error>> {
    let session = std::env::var("LEETCODE_SESSION")
        .map_err(|_| "Set LEETCODE_SESSION in this terminal first.")?;
    let csrf = std::env::var("LEETCODE_CSRFTOKEN")
        .map_err(|_| "Set LEETCODE_CSRFTOKEN in this terminal first.")?;
    let cookie = format!("LEETCODE_SESSION={session}; csrftoken={csrf}");

    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;
    let url = format!("https://leetcode.com/submissions/detail/{submission_id}/check/");

    for attempt in 0..15 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_secs(2));
        }

        let result: Value = client
            .get(&url)
            .header("Cookie", &cookie)
            .header("Referer", "https://leetcode.com/")
            .send()?
            .error_for_status()?
            .json()?;

        match result["state"].as_str() {
            Some("SUCCESS") => {
                let verdict = result["status_msg"]
                    .as_str()
                    .ok_or("LeetCode returned a completed submission without a verdict.")?;
                println!("Verdict: {verdict}");
                return Ok(());
            }
            Some("PENDING") | Some("STARTED") => {
                if attempt == 0 {
                    println!("Waiting for LeetCode to finish judging...");
                }
            }
            _ => return Err("LeetCode returned an unexpected judging state.".into()),
        }
    }
    let Some(slug) = slug else {
        return Err(format!(
        "Live polling timed out. Check saved history with: cargo run -- status {submission_id} <problem-slug>"
    ).into());
    };

    let history: Value = client
        .post("https://leetcode.com/graphql/")
        .header("Cookie", &cookie)
        .header("X-CSRFToken", &csrf)
        .header("Referer", format!("https://leetcode.com/problems/{slug}/"))
        .json(&json!({
            "query": "query($slug: String!) {
            questionSubmissionList(offset: 0, limit: 20, questionSlug: $slug) {
                submissions { id statusDisplay }
            }
        }",
            "variables": { "slug": slug }
        }))
        .send()?
        .error_for_status()?
        .json()?;

    let entries = history
        .pointer("/data/questionSubmissionList/submissions")
        .and_then(Value::as_array)
        .ok_or("LeetCode did not return submission history.")?;

    for entry in entries {
        let id = &entry["id"];
        let id = id.as_u64().or_else(|| id.as_str()?.parse::<u64>().ok());

        if id == Some(submission_id) {
            let status = entry["statusDisplay"]
                .as_str()
                .ok_or("LeetCode returned the submission without a status.")?;
            println!("Saved status: {status}");
            return Ok(());
        }
    }

    Err(format!(
        "Submission {submission_id} was absent from the 20 most recent submissions for {slug}."
    )
    .into())
}

pub fn help() {
    println!("identity - Show the signed-in LeetCode username");
    println!("submit <problem_id> <file> - Submit a solution and display its verdict");
    println!("status <submission_id> [slug] - Check a submission's verdict");
    println!("help - Show the available commands");
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Submit { problem_id, file } => match submit(problem_id, file) {
            Ok(()) => (),
            Err(error) => return Err(error),
        },
        Commands::Help => {
            help();
        }
        Commands::Identity => identity()?,
        Commands::Status {
            submission_id,
            slug,
        } => {
            wait_for_verdict(submission_id, slug.as_deref())?;
        }
    }

    Ok(())
}
