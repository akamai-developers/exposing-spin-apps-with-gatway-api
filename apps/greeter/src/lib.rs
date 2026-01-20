use anyhow::Result;
use spin_sdk::http::{IntoResponse, Params, Request, ResponseBuilder, Router};
use spin_sdk::http_component;

#[http_component]
fn handle_greeter(req: Request) -> anyhow::Result<impl IntoResponse> {
    let mut router = Router::default();
    router.get("/hello", hello);
    router.get("/hello/:name", hello_name);
    Ok(router.handle(req))
}

fn hello(_req: Request, _: Params) -> Result<impl IntoResponse> {
    Ok(ResponseBuilder::new(200)
        .header("content-type", "text/plain")
        .body("Hello, from Spin!")
        .build())
}

fn hello_name(_req: Request, p: Params) -> Result<impl IntoResponse> {
    let mut name = String::from(p.get("name").unwrap_or("Akamai Developers"));
    name = match urlencoding::decode(name.as_ref()){
        Ok(n) => n.into_owned(),
        Err(_) => String::from("Akamai Developers"),
    };
    let body = format!("Hello, {}!", name);
    Ok(ResponseBuilder::new(200)
        .header("content-type", "text/plain")
        .body(body)
        .build())
}
