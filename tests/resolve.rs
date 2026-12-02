use orbit::dns::Resolver;

#[tokio::test]
async fn queries_root_server() {
    let resolver = Resolver::new();
    let result = resolver.resolve("example.com").await.unwrap();

    assert!(result.contains("using server 198.41.0.4"));
    assert!(result.contains("received"));
}

#[tokio::test]
async fn resolves_url_through_root_server() {
    let resolver = Resolver::new();
    let result = resolver.resolve("https://example.com/docs").await.unwrap();

    assert!(result.contains("Built a 29-byte DNS query for example.com"));
    assert!(result.contains("received"));
}
