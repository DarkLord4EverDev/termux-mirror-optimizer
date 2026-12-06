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
            let results = mirrors
                .into_iter()
                .map(|mirror| ProbeResult {
                    mirror,
                    available: false,
                    elapsed: Duration::ZERO,
                    status: None,
                    error: Some(format!("could not create HTTP client: {error}")),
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
            )
        }
        Ok(response) => result_from_response(response, mirror, started),
        Err(error) => ProbeResult {
            mirror,
            available: false,
            elapsed: started.elapsed(),
            status: None,
            error: Some(error.to_string()),
        },
    }
}

fn finish_response(
    response: Result<Response, reqwest::Error>,
    mirror: Mirror,
    started: Instant,
) -> ProbeResult {
    match response {
        Ok(response) => result_from_response(response, mirror, started),
        Err(error) => ProbeResult {
            mirror,
            available: false,
            elapsed: started.elapsed(),
            status: None,
            error: Some(error.to_string()),
        },
    }
}

fn result_from_response(response: Response, mirror: Mirror, started: Instant) -> ProbeResult {
    let status = response.status();
    let available = status.is_success();

    ProbeResult {
        mirror,
        available,
        elapsed: started.elapsed(),
        status: Some(status.as_u16()),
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
