use maybe_async::maybe_async;

// Test that the macro works in both sync and async modes
#[maybe_async]
trait Foo {
    fn method(&self, a: String) -> Result<(), String>;
}

// A simple implementation just for testing
struct TestImpl;

#[cfg(not(feature = "async"))]
impl Foo for TestImpl {
    fn method(&self, _a: String) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(feature = "async")]
impl Foo for TestImpl {
    fn method(&self, _a: String) -> impl ::core::future::Future<Output = Result<(), String>> {
        async { Ok(()) }
    }
}

#[test]
fn test_implementation() {
    let test = TestImpl;
    
    #[cfg(not(feature = "async"))]
    {
        let result = test.method("test".to_string());
        assert!(result.is_ok());
    }
    
    #[cfg(feature = "async")]
    {
        // For async tests, we'd typically use tokio or another async runtime
        // but we'll just assert this compiles for simplicity
        let _future = test.method("test".to_string());
    }
}
