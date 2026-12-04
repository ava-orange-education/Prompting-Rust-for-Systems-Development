trait HttpClient {
    fn execute(&self, request: Request) -> Response;

    fn get(&self, url: &str) -> Response {
        self.execute(Request::get(url))
    }

    fn post(&self, url: &str, body: String) -> Response {
        self.execute(Request::post(url, body))
    }
}

struct SyncHttpClient { /* ... */ }
struct AsyncHttpClient { /* ... */ }

impl HttpClient for SyncHttpClient {
    fn execute(&self, request: Request) -> Response {
        // Synchronous implementation
    }
}
