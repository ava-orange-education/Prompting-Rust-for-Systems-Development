abstract class HttpClient {
    abstract Response execute(Request request);

    Response get(String url) {
        return execute(new GetRequest(url));
    }

    Response post(String url, String body) {
        return execute(new PostRequest(url, body));
    }
}

class SyncHttpClient extends HttpClient {
    Response execute(Request request) {
        // Synchronous implementation
    }
}

class AsyncHttpClient extends HttpClient {
    Response execute(Request request) {
        // Asynchronous implementation
    }
}
