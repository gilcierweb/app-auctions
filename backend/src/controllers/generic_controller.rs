//! The generic CRUD handlers.
//!
//! A domain repository that offers the five CRUD methods is usable here
//! without a second interface: the controller speaks `IRepository<M, N>` and
//! the repository answers.

use actix_web::{HttpResponse, web};
use std::sync::Arc;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::repositories::traits::domain_trait::IRepository;

/// Lists every record of the repository.
pub async fn get_all<M, N, R>(repo: &Arc<R>) -> AppResult<HttpResponse>
where
    M: serde::Serialize + 'static,
    N: 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result(repo.all().await)
}

/// Reads one record by its id.
pub async fn get_by_id<M, N, R>(repo: &Arc<R>, id: web::Path<Uuid>) -> AppResult<HttpResponse>
where
    M: serde::Serialize + 'static,
    N: 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result(repo.find(&id).await)
}

/// Creates one record.
pub async fn create<M, N, R>(repo: &Arc<R>, item: web::Json<N>) -> AppResult<HttpResponse>
where
    M: serde::Serialize + 'static,
    N: Clone + 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result_created(repo.create(&item).await)
}

/// Updates one record.
pub async fn update<M, N, R>(
    repo: &Arc<R>,
    id: web::Path<Uuid>,
    item: web::Json<N>,
) -> AppResult<HttpResponse>
where
    M: serde::Serialize + 'static,
    N: Clone + 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result(repo.update(&id, &item).await)
}

/// Deletes one record.
pub async fn delete<M, N, R>(repo: &Arc<R>, id: web::Path<Uuid>) -> AppResult<HttpResponse>
where
    M: serde::Serialize + 'static,
    N: 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result_no_content(repo.destroy(&id).await)
}
