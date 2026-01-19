use maybe_async::maybe_async;

#[cfg(feature = "async")]
use maybe_async::to_future;

// Define a trait with the `maybe_async` attribute
#[maybe_async]
trait HttpClient {
    fn fetch(&self, url: String) -> Result<String, String>;
}

// Async implementation using the `to_future` macro
struct AsyncHttpClient;

#[cfg(feature = "async")]
impl HttpClient for AsyncHttpClient {
    #[to_future]
    async fn fetch(&self, url: String) -> Result<String, String> {
        // Simulate an async operation
        println!("Asynchronously fetching from {}", url);
        Ok(format!("Response from {}", url))
    }
}

#[cfg(not(feature = "async"))]
impl HttpClient for AsyncHttpClient {
    fn fetch(&self, url: String) -> Result<String, String> {
        println!("Synchronously fetching from {}", url);
        Ok(format!("Response from {}", url))
    }
}

// Test function
#[test]
fn test_to_future_macro() {
    let client = AsyncHttpClient;
    
    #[cfg(feature = "async")]
    {
        // Just ensure the future can be created
        let _future = client.fetch("https://example.com".to_string());
        
        // In a real test, we'd run this in an async runtime
        // let result = futures::executor::block_on(future);
        // assert!(result.is_ok());
    }
    
    #[cfg(not(feature = "async"))]
    {
        // In sync mode, it should return the result directly
        let result = client.fetch("https://example.com".to_string());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Response from https://example.com");
    }
}
