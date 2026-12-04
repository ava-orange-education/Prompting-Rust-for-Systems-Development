fn handle_api_call(result: Result<Response, ApiError>) {
    match result {
        Ok(response) => process_response(response),
        Err(ApiError::Timeout { url, .. }) => {
            log::warn!("Timeout calling {}, retrying", url);
            retry_request();
        }
        Err(ApiError::HttpError { status: 503, .. }) => {
            log::info!("Service unavailable, will retry later");
            schedule_retry();
        }
        Err(e) => {
            log::error!("API error: {}", e);
        }
    }
}
