use crate::mirror::Mirror;
use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use reqwest::header::RANGE;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct ProbeResult {
    pub mirror: Mirror,
    pub available: bool,
    pub elapsed: Duration,
    pub status: Option<u16>,
    pub method: &'static str,
    pub error_category: Option<&'static str>,
    pub error: Option<String>,
}

pub fn check_mirrors<F>(
    mirrors: Vec<Mirror>,
    timeout: Duration,
    concurrency: usize,
    mut on_progress: F,
) -> Vec<ProbeResult>
where
    F: FnMut(usize, usize),
{
    let total = mirrors.len();
    if total == 0 {
        return Vec::new();
    }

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
            let message = error.to_string();
            let category = classify_error(&error);
            let results = mirrors
                .into_iter()
                .map(|mirror| ProbeResult {
                    mirror,
                    available: false,
                    elapsed: Duration::ZERO,
                    status: None,
                    method: "HEAD",
                    error_category: Some(category),
                    error: Some(message.clone()),
                })
                .collect();
            on_progress(total, total);
            return results;
        }
    };

    let mirrors = Arc::new(mirrors);
    let next = Arc::new(AtomicUsize::new(0));
    let workers = concurrency.max(1).min(total);
    let (sender, receiver) = mpsc::channel();
    let mut results = Vec::with_capacity(total);
    let mut completed = 0;

    thread::scope(|scope| {
        for _ in 0..workers {
            let client = client.clone();
            let mirrors = Arc::clone(&mirrors);
            let next = Arc::clone(&next);
            let sender = sender.clone();

            scope.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(mirror) = mirrors.get(index) else {
                        break;
                    };
                    if sender.send(check_one(&client, mirror.clone())).is_err() {
                        break;
                    }
                }
            });
        }
        drop(sender);

        while completed < total {
            match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(result) => {
                    results.push(result);
                    completed += 1;
                    on_progress(completed, total);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => on_progress(completed, total),
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    results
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
                client.get(&url).header(RANGE, "bytes=0-0").send(),
                mirror,
                started,
                "GET",
            )
        }
        Ok(response) => result_from_response(response, mirror, started, "HEAD"),
        Err(error) => failure(mirror, started, "HEAD", error),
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
        Err(error) => failure(mirror, started, method, error),
    }
}

fn failure(
    mirror: Mirror,
    started: Instant,
    method: &'static str,
    error: reqwest::Error,
) -> ProbeResult {
    let category = classify_error(&error);
    ProbeResult {
        mirror,
        available: false,
        elapsed: started.elapsed(),
        status: error.status().map(|status| status.as_u16()),
        method,
        error_category: Some(category),
        error: Some(error.to_string()),
    }
}

fn classify_error(error: &reqwest::Error) -> &'static str {
    classify_error_parts(
        error.is_timeout(),
        error.is_redirect(),
        error.is_connect(),
        &error.to_string(),
    )
}

fn classify_error_parts(
    is_timeout: bool,
    is_redirect: bool,
    is_connect: bool,
    message: &str,
) -> &'static str {
    if is_timeout {
        return "TIMEOUT";
    }
    if is_redirect {
        return "REDIRECT";
    }
    let message = message.to_ascii_lowercase();
    if message.contains("certificate")
        || message.contains("tls")
        || message.contains("invalid peer")
    {
        return "TLS";
    }
    if message.contains("dns")
        || message.contains("name or service not known")
        || message.contains("failed to lookup")
        || message.contains("no such host")
    {
        return "DNS";
    }
    if is_connect {
        return "CONNECTION";
    }
    "REQUEST"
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
        error_category: if available { None } else { Some("HTTP") },
        error: if available {
            None
        } else {
            Some(format!("HTTP status {}", status.as_u16()))
        },
    }
}

#[cfg(test)]
mod tests {
    use super::classify_error_parts;

    #[test]
    fn classifies_timeout_errors() {
        assert_eq!(
            classify_error_parts(true, false, false, "request timed out"),
            "TIMEOUT"
        );
    }

    #[test]
    fn classifies_redirect_errors() {
        assert_eq!(
            classify_error_parts(false, true, false, "too many redirects"),
            "REDIRECT"
        );
    }

    #[test]
    fn classifies_tls_errors() {
        assert_eq!(
            classify_error_parts(false, false, true, "certificate verification failed"),
            "TLS"
        );
    }

    #[test]
    fn classifies_dns_errors() {
        assert_eq!(
            classify_error_parts(false, false, true, "failed to lookup address"),
            "DNS"
        );
    }

    #[test]
    fn classifies_connection_errors() {
        assert_eq!(
            classify_error_parts(false, false, true, "connection refused"),
            "CONNECTION"
        );
    }

    #[test]
    fn classifies_other_request_errors() {
        assert_eq!(
            classify_error_parts(false, false, false, "unexpected request failure"),
            "REQUEST"
        );
    }
}
