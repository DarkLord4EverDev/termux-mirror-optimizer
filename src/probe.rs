use crate::mirror::Mirror;
use reqwest::blocking::{Client, Response};
use reqwest::header::RANGE;
use reqwest::StatusCode;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct ProbeResult {
    pub mirror: Mirror,
    pub available: bool,
    pub elapsed: Duration,
    pub status: Option<u16>,
    pub method: &'static str,
    pub error: Option<String>,
}

pub fn check_mirrors(mirrors: Vec<Mirror>, timeout: Duration) -> Vec<ProbeResult> {
    let client = match Client::builder()
        .connect_timeout(timeout)
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::limited(5))
        .user_agent(concat!(
            "tmo-mirrors/",
            env!("CARGO_PKG_VERSION"),
            " (Termux mirror availability check; ",
            env!("CARGO_PKG_REPOSITORY"),
            ")"
        ))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            return mirrors
                .into_iter()
                .map(|mirror| ProbeResult {
                    mirror,
                    available: false,
                    elapsed: Duration::ZERO,
                    status: None,
                    method: "HEAD",
                    error: Some(format!("could not create HTTP client: {error}")),
                })
                .collect();
        }
    };

    // Keep these requests sequential. A normal run should not create a burst
    // of traffic against community-operated mirror servers.
    mirrors
        .into_iter()
        .map(|mirror| check_one(&client, mirror))
        .collect()
}

fn check_one(client: &Client, mirror: Mirror) -> ProbeResult {
    let url = format!("{}/dists/stable/Release", mirror.main_url);
    let started = Instant::now();

    match client.head(&url).send() {
        Ok(response)
            if response.status() == StatusCode::METHOD_NOT_ALLOWED
                || response.status() == StatusCode::NOT_IMPLEMENTED =>
        {
            finish_response(
                client
                    .get(&url)
                    .header(RANGE, "bytes=0-0")
                    .send(),
                mirror,
                started,
                "GET",
            )
        }
        Ok(response) => result_from_response(response, mirror, started, "HEAD"),
        Err(error) => ProbeResult {
            mirror,
            available: false,
            elapsed: started.elapsed(),
            status: None,
            method: "HEAD",
            error: Some(error.to_string()),
        },
    }
}

fn finish_response(
    response: Result<Response, reqwest::Error>,
    mirror: Mirror,
    started: Instant,
    method: &'static str,
) -> ProbeResult {
    match response {
        Ok(response) => result_from_response(response, mirror, started, method),
        Err(error) => ProbeResult {
            mirror,
            available: false,
            elapsed: started.elapsed(),
            status: None,
            method,
            error: Some(error.to_string()),
        },
    }
}

fn result_from_response(
    response: Response,
    mirror: Mirror,
    started: Instant,
    method: &'static str,
) -> ProbeResult {
    let status = response.status();
    let available = status.is_success();

    ProbeResult {
        mirror,
        available,
        elapsed: started.elapsed(),
        status: Some(status.as_u16()),
        method,
        error: if available {
            None
        } else {
            Some(format!("HTTP {status}"))
        },
    }
}

#[cfg(test)]
mod tests {
    use reqwest::StatusCode;

    #[test]
    fn only_success_status_codes_count_as_available() {
        assert!(StatusCode::OK.is_success());
        assert!(StatusCode::NO_CONTENT.is_success());
        assert!(!StatusCode::NOT_FOUND.is_success());
        assert!(!StatusCode::SERVICE_UNAVAILABLE.is_success());
    }
}
