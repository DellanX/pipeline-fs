use async_graphql::Object;

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn reload(&self) -> bool {
        true
    }
}