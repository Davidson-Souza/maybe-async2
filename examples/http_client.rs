use maybe_async::maybe_async;

// Define a trait with the `maybe_async` attribute
#[maybe_async]
trait HttpClient {
    fn fetch(&self, url: String) -> Result<String, String>;
    fn post(&self, url: String, data: String) -> Result<(), String>;
}

// Implementation for synchronous mode (when 'async' feature is off)
#[cfg(not(feature = "async"))]
struct SyncClient;

#[cfg(not(feature = "async"))]
impl HttpClient for SyncClient {
    fn fetch(&self, url: String) -> Result<String, String> {
        println!("Synchronously fetching from {}", url);
        // In a real implementation, this would use a blocking HTTP client
        Ok(format!("Response from {}", url))
    }

    fn post(&self, url: String, data: String) -> Result<(), String> {
        println!("Synchronously posting to {} with data: {}", url, data);
        // In a real implementation, this would use a blocking HTTP client
        Ok(())
    }
}

// Implementation for asynchronous mode (when 'async' feature is on)
#[cfg(feature = "async")]
struct AsyncClient;

#[cfg(feature = "async")]
impl HttpClient for AsyncClient {
    fn fetch(&self, url: String) -> impl std::future::Future<Output = Result<String, String>> {
        async move {
            println!("Asynchronously fetching from {}", url);
            // In a real implementation, this would use an async HTTP client
            Ok(format!("Response from {}", url))
        }
    }

    fn post(&self, url: String, data: String) -> impl std::future::Future<Output = Result<(), String>> {
        async move {
            println!("Asynchronously posting to {} with data: {}", url, data);
            // In a real implementation, this would use an async HTTP client
            Ok(())
        }
    }
}

// Main function differs based on feature flag
#[cfg(not(feature = "async"))]
fn main() {
    let client = SyncClient;
    
    // Synchronous usage
    let result = client.fetch("https://example.com".to_string());
    println!("Result: {:?}", result);
    
    let post_result = client.post("https://example.com/api".to_string(), "Hello, world!".to_string());
    println!("Post result: {:?}", post_result);
}

#[cfg(feature = "async")]
#[tokio::main]
async fn main() {
    let client = AsyncClient;
    
    // Asynchronous usage
    let result = client.fetch("https://example.com".to_string()).await;
    println!("Result: {:?}", result);
    
    let post_result = client.post("https://example.com/api".to_string(), "Hello, world!".to_string()).await;
    println!("Post result: {:?}", post_result);
}
