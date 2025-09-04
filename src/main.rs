use reqwest::{header::{HeaderMap, USER_AGENT}, Client, StatusCode};


#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let client = Client::builder().default_headers({
        let mut headers = HeaderMap::new();
        headers.append(USER_AGENT, "Mozilla/5.0 (X11; Linux x86_64; rv:142.0) Gecko/20100101 Firefox/142.0".parse()?);
        headers
    }).build()?;
    for i in 1u32..200 {
        let i = i + 12_000;
        let res = client.get(format!("https://forums.mangadex.org/posts/{i}")).send().await?;
        match res.status() {
            StatusCode::OK => {
                println!("{i} exists")
            },
            StatusCode::NOT_FOUND => {
                println!("{i} not exists")
            },
            StatusCode::FORBIDDEN => {
                println!("{i} exists but private")
            }
            other => {
                println!("{i} [{other}]")
            }
        } 
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    Ok(())
}
