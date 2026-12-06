# Benchmarking

TMO separates mirror availability checks from download-throughput tests. They answer different questions and should not impose the same load on mirror operators.

## Availability check

The availability command checks the repository's `dists/stable/Release` endpoint:

1. Send an HTTP `HEAD` request.
2. Follow a limited number of redirects.
3. If the server explicitly does not support `HEAD` (`405` or `501`), retry with a `GET` request carrying a one-byte range.
4. Record the response status and elapsed time.
5. Run a bounded number of mirror checks concurrently.

The default concurrency is 10 requests and can be changed with `--jobs` (between 1 and 32). The command does not download package indexes or package files. A successful response means that the Release endpoint responded with a successful HTTP status; it does not prove that every package or repository component is available.

The default timeout is four seconds per request. It can be changed with `--timeout` on `tmo-mirrors check`.

Interactive terminals show a compact progress indicator rather than printing each result. The final summary highlights the five fastest responding mirrors; `--all` shows every result. Redirected or piped output skips the live progress display.

## Throughput tests

A future throughput mode will be separate and opt-in. It will use a bounded transfer size, a small number of candidates, and limited concurrency. It will not download complete package archives by default.

## Server load

TMO should be a considerate client of community-operated mirrors:

- Do not run continuous or background checks.
- Keep availability requests small and concurrency bounded.
- Do not retry failed requests in a tight loop.
- Use a descriptive User-Agent.
- Respect rate-limit responses and retry guidance when retry support is added.
- Make larger transfer tests explicit and bounded.

## Interpreting results

Availability and response time are not download speed. Results depend on the device, network, routing, server load and time of day. A mirror that responds quickly may still have low sustained throughput.
