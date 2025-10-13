use tokio::time::Instant;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    let start = Instant::now();
    println!("Starting HTTP GET request to https://example.com");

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



