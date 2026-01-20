use spin_sdk::http::{IntoResponse, Params, Request, ResponseBuilder, Router};
use spin_sdk::http_component;
use anyhow::Result;

#[http_component]
fn handle_prime_numbers(req: Request) -> anyhow::Result<impl IntoResponse> {
    let mut router = Router::default();
    router.get("/above/:num", get_next_prime_number);
    router.get("/below/:num", get_previous_prime_number);
    Ok(router.handle(req))
}

fn get_next_prime_number(_req: Request, p: Params) -> Result<impl IntoResponse> {
    let num: u64 = p.get("num").unwrap_or("42").parse()?;
    let mut candidate = num + 1;
    while !is_prime(candidate) {
        candidate += 1;
    }
    Ok(ResponseBuilder::new(200)
        .body(format!("Next prime number above {} is {}", num, candidate))
        .build())
}

fn get_previous_prime_number(_eq: Request, p: Params) -> Result<impl IntoResponse> {
    let num: u64 = p.get("num").unwrap_or("42").parse()?;
    if num <= 2 {
        return Ok(ResponseBuilder::new(200)
            .body(format!("There is no prime number below {}", num))
            .build());
    }
    let mut candidate = num - 1;
    while candidate > 1 && !is_prime(candidate) {
        candidate -= 1;
    }
    Ok(ResponseBuilder::new(200)
        .body(format!("Previous prime number below {} is {}", num, candidate))
        .build())
}

fn is_prime(n: u64) -> bool {
    if n <= 1 {
        return false;
    }
    for i in 2..=((n as f64).sqrt() as u64) {
        if n % i == 0 {
            return false;
        }
    }
    true
}
