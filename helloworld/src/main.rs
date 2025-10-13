use tokio::time::Instant;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    println!("Starting HTTP GET request to https://example.com");
    let start = Instant::now();
    match reqwest::get("https://example.com").await {
        Ok(resp) => {
            println!("Request successful.");
            println!("Status: {}", resp.status());
        }
        Err(e) => {
            println!("Request failed: {}", e);
        }
    }
    println!("Elapsed: {:?}", start.elapsed());


    println!("Starting HTTP GET request to https://example.com Alt");
    let start = Instant::now();
    reqwest::get("https://example.com").await
        .map(|resp| {
            println!("Request successful.");
            println!("Status: {}", resp.status());
        })
        .unwrap_or_else(|e| {
            println!("Request failed: {}", e);
        });
    println!("Elapsed: {:?}", start.elapsed());

    println!("Starting HTTP GET request to https://example.com Combinators");
    let start = Instant::now();
    // Using combinators to handle the Result from reqwest::get
    reqwest::get("https://example.com").await
        // map: transforms the Ok value
        .map(|resp| {
            println!("Request successful (map).");
            println!("Status: {}", resp.status());
            resp
        })
        // and_then: chains another operation if Ok
        .and_then(|resp| {
            println!("Chained with and_then: Status is {}", resp.status());
            Ok(resp)
        })
        // inspect: lets you peek at the value without changing it
        .inspect(|resp| {
            println!("Inspect: Status is {}", resp.status());
        })
        // or_else: handles the Err case
        .or_else(|e| {
            println!("Request failed (or_else): {}", e);
            Err(e)
        })
        // unwrap_or_else: handles the Err case
        .unwrap_or_else(|e| {
            println!("Request failed (unwrap_or_else): {}", e);
            // Could not get a response, return a default Response or handle accordingly
            // For demonstration, panic to satisfy the type requirement
            panic!("Could not get a response: {}", e);
        });
    println!("Elapsed: {:?}", start.elapsed());
}
