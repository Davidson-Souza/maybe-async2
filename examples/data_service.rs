use maybe_async::maybe_async;

#[cfg(feature = "async")]
use maybe_async::to_future;

// Define a trait with the `maybe_async` attribute
#[maybe_async]
trait DataService {
    fn get_data(&self, id: u32) -> Result<String, String>;
    fn save_data(&self, id: u32, data: String) -> Result<(), String>;
    fn list_all(&self) -> Result<Vec<String>, String>;
}

// Implementation using the sync/async pattern based on the feature flag
struct MyDataService;

// Sync implementation (when async feature is disabled)
#[cfg(not(feature = "async"))]
impl DataService for MyDataService {
    fn get_data(&self, id: u32) -> Result<String, String> {
        println!("Synchronously getting data for ID: {}", id);
        Ok(format!("Data for ID {}", id))
    }

    fn save_data(&self, id: u32, data: String) -> Result<(), String> {
        println!("Synchronously saving data for ID {}: {}", id, data);
        Ok(())
    }

    fn list_all(&self) -> Result<Vec<String>, String> {
        println!("Synchronously listing all data");
        Ok(vec![
            "Data 1".to_string(),
            "Data 2".to_string(),
            "Data 3".to_string(),
        ])
    }
}

// Async implementation using the to_future macro (when async feature is enabled)
#[cfg(feature = "async")]
impl DataService for MyDataService {
    #[to_future]
    async fn get_data(&self, id: u32) -> Result<String, String> {
        println!("Asynchronously getting data for ID: {}", id);
        // Simulate some async operation
        Ok(format!("Data for ID {}", id))
    }

    #[to_future]
    async fn save_data(&self, id: u32, data: String) -> Result<(), String> {
        println!("Asynchronously saving data for ID {}: {}", id, data);
        // Simulate some async operation
        Ok(())
    }

    #[to_future]
    async fn list_all(&self) -> Result<Vec<String>, String> {
        println!("Asynchronously listing all data");
        // Simulate some async operation
        Ok(vec![
            "Data 1".to_string(), 
            "Data 2".to_string(), 
            "Data 3".to_string(),
        ])
    }
}

#[cfg(not(feature = "async"))]
fn main() {
    let service = MyDataService;

    // Synchronous usage
    match service.get_data(1) {
        Ok(data) => println!("Got data: {}", data),
        Err(e) => println!("Error: {}", e),
    }

    match service.save_data(2, "Hello, world!".to_string()) {
        Ok(()) => println!("Data saved successfully"),
        Err(e) => println!("Error: {}", e),
    }

    match service.list_all() {
        Ok(items) => {
            println!("All items:");
            for item in items {
                println!("- {}", item);
            }
        },
        Err(e) => println!("Error: {}", e),
    }
}

#[cfg(feature = "async")]
#[tokio::main]
async fn main() {
    let service = MyDataService;

    // Asynchronous usage
    match service.get_data(1).await {
        Ok(data) => println!("Got data: {}", data),
        Err(e) => println!("Error: {}", e),
    }

    match service.save_data(2, "Hello, world!".to_string()).await {
        Ok(()) => println!("Data saved successfully"),
        Err(e) => println!("Error: {}", e),
    }

    match service.list_all().await {
        Ok(items) => {
            println!("All items:");
            for item in items {
                println!("- {}", item);
            }
        },
        Err(e) => println!("Error: {}", e),
    }
}
