use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct IpApiResponse {
    city: Option<String>,
}
 
pub async fn get_current_city() -> Result<String, Box<dyn std::error::Error>> {
    let url = "https://ipapi.co/json/";

    let client = reqwest::Client::builder()
        .user_agent("tui-validator-student-app")
        .build()?;

    let resp = client.get(url).send().await?.json::<IpApiResponse>().await?;

    Ok(resp.city.unwrap_or_else(|| "Unknown".to_string()))
}
