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
}
