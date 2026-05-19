#![allow(dead_code)]

use actix_web::{
    Error, HttpMessage,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures::future::{LocalBoxFuture, Ready, ready};
use std::rc::Rc;

use crate::{errors::ApiError, middleware::request_extensions::extract_extension};

/// Request-level security metadata shared through request extensions.
#[derive(Debug, Clone, Default)]
pub struct SecurityContext {
    pub risk_level: u8,
    pub is_trusted_origin: bool,
}

pub struct SecurityContextMiddleware {
    context: Rc<SecurityContext>,
}

impl SecurityContextMiddleware {
    pub fn new(context: SecurityContext) -> Self {
        Self {
            context: Rc::new(context),
        }
    }
}

impl Default for SecurityContextMiddleware {
    fn default() -> Self {
        Self::new(SecurityContext::default())
    }
}

impl<S, B> Transform<S, ServiceRequest> for SecurityContextMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = SecurityMiddlewareService<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(SecurityMiddlewareService {
            service: Rc::new(service),
            context: self.context.clone(),
        }))
    }
}

pub struct SecurityMiddlewareService<S> {
    service: Rc<S>,
    context: Rc<SecurityContext>,
}

impl<S, B> Service<ServiceRequest> for SecurityMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();
        let context = self.context.clone();

        Box::pin(async move {
            req.extensions_mut().insert(context.as_ref().clone());
            svc.call(req).await
        })
    }
}

/// Extract security context from request extensions.
pub fn extract_security_context(req: &actix_web::HttpRequest) -> Result<SecurityContext, ApiError> {
    extract_extension(
        req,
        ApiError::Unauthorized(t!("errors.not_authenticated").into_owned()),
    )
}
