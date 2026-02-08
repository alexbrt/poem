use std::collections::HashMap;
use poem::{http::Method, endpoint::DynEndpoint, Response};
use poem_openapi::{registry::{Registry, MetaApi}, OpenApi, OpenApiService, Object, payload::PlainText, types::Type};

#[derive(Object)]
struct UnusedType {
    a: i32,
}

struct Api;

#[OpenApi]
impl Api {
    #[oai(path = "/hello", method = "get")]
    async fn index(&self) -> PlainText<String> {
        PlainText("hello".to_string())
    }
}

struct PrunedApiWrapper;
impl OpenApi for PrunedApiWrapper {
    fn meta() -> Vec<MetaApi> {
        Api::meta()
    }

    fn register(registry: &mut Registry) {
        Api::register(registry);
        UnusedType::register(registry);
    }

    fn add_routes(self, route_table: &mut HashMap<String, HashMap<Method, Box<dyn DynEndpoint<Output = Response>>>>) {
        Api.add_routes(route_table);
    }
}

struct KeptApiWrapper;
impl OpenApi for KeptApiWrapper {
    fn meta() -> Vec<MetaApi> {
        Api::meta()
    }

    fn register(registry: &mut Registry) {
        Api::register(registry);
        UnusedType::register(registry);
        registry.add_keep_type::<UnusedType>();
    }

    fn add_routes(self, route_table: &mut HashMap<String, HashMap<Method, Box<dyn DynEndpoint<Output = Response>>>>) {
        Api.add_routes(route_table);
    }
}

#[tokio::test]
async fn test_pruned() {
    let api_service = OpenApiService::new(PrunedApiWrapper, "demo", "1.0");
    let spec = api_service.spec();
    assert!(!spec.contains("UnusedType"));
}

#[tokio::test]
async fn test_kept() {
    let api_service = OpenApiService::new(KeptApiWrapper, "demo", "1.0");
    let spec = api_service.spec();
    assert!(spec.contains("UnusedType"));
}
