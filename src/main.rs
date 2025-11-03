use serde::Deserialize;
use std::env;


#[derive(Debug, Deserialize)]
struct CertEntry {
    issuer_ca_id: i32, 
    issuer_name: Option<String>, 
    common_name: Option<String>,
    name_value: Option<String>,
    id: i64, 
    entry_timestamp: Option<String>,
    not_before: Option<String>, 
    not_after: Option<String>,
    serial_number: Option<String>, 
    result_count: i32

}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        println!("Usage: <domain.com> ");
        return Ok(());
    }

    let url = &args[1];

    println!("[*] Searching {:}...\n", url);

    let subdomains = request_to_certsh(&url).await?;
    let nsubdomains = subdomains.len();
    
    println!("[*] Number of subdomain: {:?}\n", nsubdomains);
    for subdomain in subdomains{
        println!("[*]{:?}", subdomain);
    }
    




    Ok(())
}


async fn request_to_certsh(url: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let resp = reqwest::get(format!("https://crt.sh/?q=%25.{}&output=json", url))
        .await?
        .json::<Vec<CertEntry>>()
        .await?;

    let mut subdomains: Vec<String> = resp
        .iter()
        .filter_map(|entry| entry.name_value.clone())
        .filter(|s| !s.contains("\n"))
        .collect();

    subdomains.sort();
    subdomains.dedup();

    Ok(subdomains)
}

