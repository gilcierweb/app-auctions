use actix_web::{HttpResponse, web};
use std::sync::Arc;
use uuid::Uuid;

use crate::repositories::traits::IRepository;

pub async fn get_all<M, N, R>(repo: &Arc<R>) -> HttpResponse
where
    M: serde::Serialize + 'static,
    N: 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result(repo.all().await)
}

pub async fn get_by_id<M, N, R>(repo: &Arc<R>, id: web::Path<Uuid>) -> HttpResponse
where
    M: serde::Serialize + 'static,
    N: 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result(repo.find(&id).await)
}

pub async fn create<M, N, R>(repo: &Arc<R>, item: web::Json<N>) -> HttpResponse
where
    M: serde::Serialize + 'static,
    N: Clone + 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result_created(repo.create(&item).await)
}

pub async fn update<M, N, R>(repo: &Arc<R>, id: web::Path<Uuid>, item: web::Json<N>) -> HttpResponse
where
    M: serde::Serialize + 'static,
    N: Clone + 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result(repo.update(&id, &item).await)
}

pub async fn delete<M, N, R>(repo: &Arc<R>, id: web::Path<Uuid>) -> HttpResponse
where
    M: serde::Serialize + 'static,
    N: 'static,
    R: IRepository<M, N> + ?Sized,
{
    super::handle_result_no_content(repo.destroy(&id).await)
}
