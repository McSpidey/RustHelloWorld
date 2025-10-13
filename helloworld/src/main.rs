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
}



