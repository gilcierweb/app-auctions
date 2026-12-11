/// Bridges a domain repository trait to the generic `IRepository` methods.
///
/// Usage:
/// `impl_repository_for_trait!(IAuctionRepository, Auction, NewAuction);`
#[macro_export]
macro_rules! impl_repository_for_trait {
    ($trait_name:ident, $model:ty, $new_model:ty) => {
        #[async_trait::async_trait]
        impl<T> $crate::repositories::traits::domain_trait::IRepository<$model, $new_model> for T
        where
            T: $trait_name + ?Sized,
        {
            async fn all(&self) -> diesel::QueryResult<Vec<$model>> {
                <T as $trait_name>::all(self).await
            }

            async fn find(&self, id: &uuid::Uuid) -> diesel::QueryResult<$model> {
                <T as $trait_name>::find(self, id).await
            }

            async fn create(&self, item: &$new_model) -> diesel::QueryResult<$model> {
                <T as $trait_name>::create(self, item).await
            }

            async fn update(
                &self,
                id: &uuid::Uuid,
                item: &$new_model,
            ) -> diesel::QueryResult<$model> {
                <T as $trait_name>::update(self, id, item).await
            }

            async fn destroy(&self, id: &uuid::Uuid) -> diesel::QueryResult<usize> {
                <T as $trait_name>::destroy(self, id).await
            }
        }
    };
}
