pub fn get_quote() -> Result<String, Box<dyn std::error::Error>> {
    let response = reqwest::blocking::get("https://api.kanye.rest/")?;
    let json: serde_json::Value = response.json()?;
    Ok(json["quote"].as_str().unwrap_or("").to_string())
}