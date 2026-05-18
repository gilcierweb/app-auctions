use actix_web::{HttpMessage, HttpRequest};

use crate::errors::ApiError;

/// Extract and clone a typed request extension with a consistent error path.
pub fn extract_extension<T>(req: &HttpRequest, missing_error: ApiError) -> Result<T, ApiError>
where
    T: Clone + 'static,
{
    req.extensions().get::<T>().cloned().ok_or(missing_error)
}
