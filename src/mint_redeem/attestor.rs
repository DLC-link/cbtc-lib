use crate::mint_redeem::models::{AccountContractRuleSet, TokenStandardContracts};
use serde::Deserialize;

/// The one field of the bitcoin-address response that
/// [`get_bitcoin_address`] reads. The API's attestor vote counters are
/// ignored, so the call keeps working when the API drops them.
#[derive(Deserialize)]
struct BitcoinAddressOnly {
    bitcoin_address: String,
}

/// Get the Bitcoin address for a deposit or withdraw account
///
/// # Arguments
/// * `api_url` - Base URL of the Bitsafe API (e.g., "https://api.mainnet.bitsafe.finance")
/// * `account_id` - The account ID (UUID when present, otherwise contract ID) of the deposit/withdraw account
///
/// # Returns
/// The Bitcoin address associated with this account
///
/// # Example
/// ```ignore
/// let bitcoin_address = get_bitcoin_address(
///     "https://api.mainnet.bitsafe.finance",
///     "00febb6b97f5d214bb..."
/// ).await?;
/// println!("BTC address: {}", bitcoin_address);
/// ```
pub async fn get_bitcoin_address(api_url: &str, account_id: &str) -> Result<String, String> {
    let url = format!("{}/cbtc/v1/bitcoin-address/{}", api_url, account_id);

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to send request to Bitsafe API: {}", e))?;

    if !response.status().is_success() {
        return Err(format!(
            "Bitsafe API returned error status: {}",
            response.status()
        ));
    }

    let bitcoin_address_response: BitcoinAddressOnly = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    if bitcoin_address_response.bitcoin_address.trim().is_empty() {
        return Err("Bitsafe API returned an empty bitcoin_address".to_string());
    }

    Ok(bitcoin_address_response.bitcoin_address)
}

/// Get the account contract rules from the Bitsafe API
///
/// # Arguments
/// * `api_url` - Base URL of the Bitsafe API
///
/// # Returns
/// Account contract rule set containing DepositAccountRules and WithdrawAccountRules
///
/// # Example
/// ```ignore
/// let rules = get_account_contract_rules(
///     "https://api.mainnet.bitsafe.finance"
/// ).await?;
/// ```
pub async fn get_account_contract_rules(api_url: &str) -> Result<AccountContractRuleSet, String> {
    let url = format!("{}/cbtc/v1/account-contract-rules", api_url);

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to send request to Bitsafe API: {}", e))?;

    if !response.status().is_success() {
        return Err(format!(
            "Bitsafe API returned error status: {}",
            response.status()
        ));
    }

    let rules: AccountContractRuleSet = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    Ok(rules)
}

/// Get the token standard contracts from the Bitsafe API
///
/// # Arguments
/// * `api_url` - Base URL of the Bitsafe API
///
/// # Returns
/// Token standard contracts including burn_mint_factory, instrument_configuration, etc.
///
/// # Example
/// ```ignore
/// let contracts = get_token_standard_contracts(
///     "https://api.mainnet.bitsafe.finance"
/// ).await?;
/// ```
pub async fn get_token_standard_contracts(api_url: &str) -> Result<TokenStandardContracts, String> {
    let url = format!("{}/cbtc/v1/token-standard-contracts", api_url);

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to send request to Bitsafe API: {}", e))?;

    if !response.status().is_success() {
        return Err(format!(
            "Bitsafe API returned error status: {}",
            response.status()
        ));
    }

    let contracts: TokenStandardContracts = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    Ok(contracts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};

    /// Stand in for the BitSafe API: answer one request on a local port with
    /// `status` and `body`. The handle returns the request line that was sent.
    fn fake_api(status: &'static str, body: serde_json::Value) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut head = Vec::new();
            let mut chunk = [0u8; 1024];
            while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut chunk).unwrap();
                assert!(n > 0, "client closed before sending a full request");
                head.extend_from_slice(&chunk[..n]);
            }
            let body = body.to_string();
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            let head = String::from_utf8(head).unwrap();
            head.lines().next().unwrap().to_string()
        });
        (url, handle)
    }

    fn info(cid: &str) -> serde_json::Value {
        json!({
            "contract_id": cid,
            "template_id": format!("pkg:{cid}"),
            "created_event_blob": format!("blob-{cid}"),
        })
    }

    #[tokio::test]
    async fn get_bitcoin_address_works_when_the_api_sends_only_the_address() {
        let (url, api) = fake_api("200 OK", json!({"bitcoin_address": "bc1qaddress"}));

        let address = get_bitcoin_address(&url, "acct-1").await;

        assert_eq!(address, Ok("bc1qaddress".to_string()));
        assert_eq!(
            api.join().unwrap(),
            "GET /cbtc/v1/bitcoin-address/acct-1 HTTP/1.1"
        );
    }

    #[tokio::test]
    async fn get_bitcoin_address_works_when_the_api_also_sends_the_vote_counters() {
        let (url, api) = fake_api(
            "200 OK",
            json!({
                "bitcoin_address": "bc1qaddress",
                "attestors_requested": 5,
                "attestors_responded": 4,
            }),
        );

        let address = get_bitcoin_address(&url, "acct-1").await;

        assert_eq!(address, Ok("bc1qaddress".to_string()));
        api.join().unwrap();
    }

    #[tokio::test]
    async fn get_bitcoin_address_fails_when_the_address_is_missing() {
        let (url, api) = fake_api(
            "200 OK",
            json!({"attestors_requested": 5, "attestors_responded": 4}),
        );

        let error = get_bitcoin_address(&url, "acct-1").await.unwrap_err();

        assert_eq!(
            error,
            "Failed to parse response: error decoding response body"
        );
        api.join().unwrap();
    }

    #[tokio::test]
    async fn get_bitcoin_address_fails_when_the_address_is_empty_or_blank() {
        for blank in ["", "   "] {
            let (url, api) = fake_api("200 OK", json!({"bitcoin_address": blank}));

            let error = get_bitcoin_address(&url, "acct-1").await.unwrap_err();

            assert_eq!(error, "Bitsafe API returned an empty bitcoin_address");
            api.join().unwrap();
        }
    }

    #[tokio::test]
    async fn get_bitcoin_address_fails_on_an_http_error_status() {
        // A valid-looking body must not hide the error status.
        let (url, api) = fake_api(
            "503 Service Unavailable",
            json!({"bitcoin_address": "bc1qaddress"}),
        );

        let error = get_bitcoin_address(&url, "acct-1").await.unwrap_err();

        assert_eq!(
            error,
            "Bitsafe API returned error status: 503 Service Unavailable"
        );
        api.join().unwrap();
    }

    #[tokio::test]
    async fn get_token_standard_contracts_accepts_a_null_issuer_credential() {
        let (url, api) = fake_api(
            "200 OK",
            json!({
                "burn_mint_factory": info("00factory"),
                "instrument_configuration": info("00config"),
                "issuer_credential": null,
            }),
        );

        let contracts = get_token_standard_contracts(&url).await.unwrap();

        assert_eq!(contracts.burn_mint_factory.contract_id, "00factory");
        assert_eq!(contracts.burn_mint_factory.template_id, "pkg:00factory");
        assert_eq!(
            contracts.burn_mint_factory.created_event_blob,
            "blob-00factory"
        );
        assert_eq!(contracts.instrument_configuration.contract_id, "00config");
        assert!(contracts.issuer_credential.is_none());
        assert_eq!(
            api.join().unwrap(),
            "GET /cbtc/v1/token-standard-contracts HTTP/1.1"
        );
    }

    #[tokio::test]
    async fn get_token_standard_contracts_keeps_an_issuer_credential_the_api_still_sends() {
        let (url, api) = fake_api(
            "200 OK",
            json!({
                "burn_mint_factory": info("00factory"),
                "instrument_configuration": info("00config"),
                "issuer_credential": info("00credential"),
            }),
        );

        let contracts = get_token_standard_contracts(&url).await.unwrap();

        let credential = contracts.issuer_credential.expect("credential was sent");
        assert_eq!(credential.contract_id, "00credential");
        assert_eq!(credential.template_id, "pkg:00credential");
        assert_eq!(credential.created_event_blob, "blob-00credential");
        api.join().unwrap();
    }

    #[tokio::test]
    #[ignore = "needs live devnet; run with --ignored"]
    async fn test_get_account_contract_rules() {
        dotenvy::dotenv().ok();

        let api_url = crate::mint_redeem::test_api_url();

        let rules = get_account_contract_rules(&api_url)
            .await
            .expect("Failed to get account contract rules");

        assert!(!rules.da_rules.contract_id.is_empty());
        assert!(!rules.wa_rules.contract_id.is_empty());
    }

    #[tokio::test]
    #[ignore = "needs live devnet; run with --ignored"]
    async fn test_get_token_standard_contracts() {
        dotenvy::dotenv().ok();

        let api_url = crate::mint_redeem::test_api_url();

        let contracts = get_token_standard_contracts(&api_url)
            .await
            .expect("Failed to get token standard contracts");

        assert!(!contracts.burn_mint_factory.contract_id.is_empty());
        assert!(!contracts.instrument_configuration.contract_id.is_empty());
    }
}
