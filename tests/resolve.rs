use orbit::dns::Resolver;

#[tokio::test]
async fn follows_root_referral_to_tld_server() {
    let resolver = Resolver::new();
    let result = resolver.resolve("example.com").await.unwrap();

    assert!(
        result
            .lines()
            .any(|line| line.starts_with("example.com. ") && line.contains(" IN NS ")),
        "{result}"
    );
}

#[tokio::test]
async fn queries_tld_server_for_url_hostname() {
    let resolver = Resolver::new();
    let result = resolver.resolve("https://example.com/docs").await.unwrap();

    assert!(result.contains(";; example.com. IN A"), "{result}");
}
