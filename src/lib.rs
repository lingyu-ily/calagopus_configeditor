use shared::{
    State,
    extensions::{Extension, ExtensionRouteBuilder},
};

mod admin;
mod client;
mod files;
mod models;

pub const PACKAGE_NAME: &str = "ily.gfs.configeditor";

#[derive(Default)]
pub struct ExtensionStruct;

#[async_trait::async_trait]
impl Extension for ExtensionStruct {
    async fn initialize_router(
        &mut self,
        state: State,
        builder: ExtensionRouteBuilder,
    ) -> ExtensionRouteBuilder {
        builder
            .add_admin_api_router(|router| {
                router.nest("/extensions/ily.gfs.configeditor", admin::router(&state))
            })
            .add_client_server_api_router(|router| {
                router.nest("/extensions/ily.gfs.configeditor", client::router(&state))
            })
    }
}
