use bf_common_utils::get_bf_auth::get_current_datetime;
use bf_common_utils::get_bf_auth::make_request;
use dotenv::dotenv;
use reqwest::Method;
use serde::Deserialize;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
// use sentry;

use chrono::Local;
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

use bf_common_utils::get_bf_auth::connect_betfair_tls_stream;
use bf_common_utils::get_bf_auth::get_bf_auth;

use bf_model::order_change::OrderFilter;
use bf_model::order_change::OrderSubscription;
use serde::ser::Error;
use std::sync::Arc;
use tokio::io::AsyncBufReadExt;
use tokio::io::AsyncWriteExt;
use tokio::io::BufReader;
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio_rustls::TlsStream;

use tokio::time::{sleep, Duration};

use std::time::{SystemTime, UNIX_EPOCH};
use rand::Rng;

const BATCH_SIZE: usize = 50; // Define a suitable batch size

#[derive(Debug, Serialize, Deserialize)]
pub struct SettledBet {
    #[serde(rename = "betCount")]
    pub bet_count: u32,
    #[serde(rename = "betId")]
    pub bet_id: String,
    #[serde(rename = "betOutcome")]
    pub bet_outcome: String,
    #[serde(rename = "customerOrderRef")]
    pub customer_order_ref: Option<String>,
    #[serde(rename = "eventId")]
    pub event_id: String,
    #[serde(rename = "eventTypeId")]
    pub event_type_id: String,
    pub handicap: f64,
    #[serde(rename = "lastMatchedDate")]
    pub last_matched_date: String,
    #[serde(rename = "marketId")]
    pub market_id: String,
    #[serde(rename = "orderType")]
    pub order_type: String,
    #[serde(rename = "persistenceType")]
    pub persistence_type: String,
    #[serde(rename = "placedDate")]
    pub placed_date: String,
    #[serde(rename = "priceMatched")]
    pub price_matched: f64,
    #[serde(rename = "priceReduced")]
    pub price_reduced: bool,
    #[serde(rename = "priceRequested")]
    pub price_requested: f64,
    pub profit: f64,
    #[serde(rename = "selectionId")]
    pub selection_id: u32,
    #[serde(rename = "settledDate")]
    pub settled_date: String,
    pub side: String,
    #[serde(rename = "sizeSettled")]
    pub size_settled: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SettledBetResponse {
    pub data: Vec<SettledBet>,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct CancelledBets {
    #[serde(rename = "betId")]
    bet_id: String,
    #[serde(rename = "customerOrderRef")]
    pub customer_order_ref: Option<String>,
    // event_id: String,
    // event_type_id: String,
    // handicap: f64,
    // market_id: String,
    // order_type: String,
    // persistence_type: String,
    // placed_date: String, // or use chrono's DateTime<Utc>
    // price_requested: f64,
    // selection_id: u64,
    #[serde(rename = "settledDate")]
    settled_date: String, // or use chrono's DateTime<Utc>
    // side: String,
    #[serde(rename = "sizeCancelled")]
    size_cancelled: Option<f64>,
    #[serde(rename = "sizeSettled")]
    size_settled: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CancelledBetResponse {
    pub data: Vec<CancelledBets>,
    pub message: String,
}

fn parse_usernames(parsed_json: Value) -> Vec<String> {
    let mut usernames = Vec::new();

    if let Some(result_array) = parsed_json["result"].as_array() {
        for entry in result_array {
            // Extract the "USERNAME" field as a string
            if let Some(username) = entry["USERNAME"].as_str() {
                usernames.push(username.to_string());
            }
        }
    }
    usernames
}

fn unique_int() -> u32 {
    let mut hasher = DefaultHasher::new();
    
    // 1. Get timestamp (truncated to u32)
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32;
    
    // 2. Add randomness
    let rand: u32 = rand::thread_rng().gen();
    
    // 3. Combine and hash
    (secs, rand).hash(&mut hasher);
    hasher.finish() as u32  // Final 32-bit hash
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // env_logger::init();
    dotenv().ok();

    // let sentry_enabled = env::var("SENTRY_ENABLED").unwrap_or_else(|_| "false".to_string());
    // let sentry_dsn = env::var("SENTRY_DSN").ok();

    // let _guard = if sentry_enabled == "true" {
    //     if let Some(dsn) = sentry_dsn {
    //         println!("DSN being used: {}", dsn);
    //         println!("Sentry initialized for dev environment.");
    //         Some(sentry::init((
    //             dsn,
    //             sentry::ClientOptions {
    //                 release: sentry::release_name!(),
    //                 traces_sample_rate: 0.2,
    //                 send_default_pii: true,
    //                 ..Default::default()
    //             },
    //         )))
    //         sentry::capture_message("This is a test message from bf-settlement-rust!", sentry::Level::Error);
    //         tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    //     } else {
    //         eprintln!("SENTRY_ENABLED is true but SENTRY_DSN is not set. Sentry will not be initialized.");
    //         None
    //     }
    // } else {
    //     None
    // };

    let bf_rest_server_url = env::var("BF_REST_SERVER_URL").expect("BF_REST_SERVER_URL not set");
    let api_server_url = env::var("API_SERVER_URL").expect("API_SERVER_URL not set");
    let bf_feed_url = env::var("BF_FEED_URL").expect("BF_FEED_URL not set");

    // Spawn a task to run every 3 minutes
    let end_point = format!("{}/v1/api/bf_placebet/pending", api_server_url);
    let bf_rest_server_url_clone = bf_rest_server_url.clone();
    let api_server_url_clone = api_server_url.clone();
    let bf_feed_url_clone = bf_feed_url.clone();

    // Accounts for WebSocket handling
    // let accounts = vec!["BFHKD04".to_string()];
    // let end_point = format!("{}/v1/api/bf_account/active", api_server_url);
    let v = api_server(
        &format!("{}/v1/api/bf_account/active", api_server_url),
        json!({}),
    )
    .await;
    let accounts = parse_usernames(v);
    println!("BF Accounts {:#?}", accounts);
    // Spawn the WebSocket task
    let ws_task = tokio::spawn(async move {
        let mut handles = Vec::new();

        for account in accounts {
            println!("Listening {}", account);
            let handle = tokio::spawn(async move {
                match bet_status(account.clone()).await {
                    Ok(_) => println!("Success for account: {}", account),
                    Err(e) => eprintln!("Error for account: {} {}", account, e),
                }
            });
            handles.push(handle);
        }

        for handle in handles {
            if let Err(e) = handle.await {
                eprintln!("WebSocket task error: {:?}", e);
            }
        }
    });

    let mut b_initial_run = true;
    let loop_task = tokio::spawn(async move {
        loop {
            let (bet_account_map, market_ids) = unsettled(&end_point).await;
            if !market_ids.is_empty() {
                println!(
                    "{} [Unsettled] Market Ids {:?}",
                    get_current_datetime(),
                    &market_ids
                );

                let mut closed_market_ids =
                    get_inactive_markets(market_ids.clone(), &bf_feed_url_clone).await;
                if b_initial_run {
                    closed_market_ids = market_ids.into_iter().collect();
                    b_initial_run = false;
                }
                if closed_market_ids.is_empty() {
                    println!("{} No Inactive Markets", get_current_datetime());
                } else {
                    for (bf_account, bet_map) in bet_account_map.iter() {
                        let mut unsettled_bets = settle_markets(
                            bet_map,
                            &bf_rest_server_url_clone,
                            &api_server_url_clone,
                            &bf_account,
                            &closed_market_ids,
                        )
                        .await;
                        if !unsettled_bets.is_empty() {
                            // println!("Checking Lapsed / Cancelled Bets {:#?}", unsettled_bets);
                            unsettled_bets = unsettled_markets(
                                &unsettled_bets,
                                &bf_rest_server_url_clone,
                                &api_server_url_clone,
                                &bf_account,
                                "CANCELLED".to_string(),
                            )
                            .await;
                        }
                        if !unsettled_bets.is_empty() {
                            unsettled_bets = unsettled_markets(
                                &unsettled_bets,
                                &bf_rest_server_url_clone,
                                &api_server_url_clone,
                                &bf_account,
                                "LAPSED".to_string(),
                            )
                            .await;
                        }
                        if !unsettled_bets.is_empty() {
                            unsettled_markets(
                                &unsettled_bets,
                                &bf_rest_server_url_clone,
                                &api_server_url_clone,
                                &bf_account,
                                "VOIDED".to_string(),
                            )
                            .await;
                        }
                    }
                }
            }
            api_server(&format!("{}/v1/api/settle_now", api_server_url), json!({})).await;
            api_server(&format!("{}/v1/api/refresh_wallets", api_server_url), json!({})).await;
            sleep(Duration::from_secs(180)).await;
            // std::process::exit(1);
        }
    });
    tokio::try_join!(ws_task, loop_task)?;
    Ok(())
}

async fn get_inactive_markets(market_ids: HashSet<String>, bf_feed_url: &String) -> Vec<String> {
    let endpoint = format!("{}/market/status", bf_feed_url);
    let prefixed_string: String = market_ids
        .iter()
        .map(|s| format!("bf_{}", s))
        .collect::<Vec<String>>()
        .join(",");

    let data = json!({"market_ids": prefixed_string, "statuses": "0,4,5,6,7".to_string()});

    match make_request::<Value>(&endpoint, Method::POST, Some(data), Some(get_headers())).await {
        Ok(response) => {
            if let Some(json) = response.json {
                println!("JSON: {}", json);
                let mut market_ids: Vec<String> = Vec::new();
                if let Some(statuses) = json.get("statuses") {
                    if let Some(status_obj) = statuses.as_object() {
                        for (_, ids) in status_obj {
                            if let Some(array) = ids.as_array() {
                                for id in array {
                                    if let Some(id_str) = id.as_str() {
                                        if let Some(stripped) = id_str.strip_prefix("bf_") {
                                            market_ids.push(stripped.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                println!("To settle markets: {:?}", market_ids);
                return market_ids;
            } else {
                println!("{} ", endpoint);
                eprintln!("Status: {}", response.status);
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }
    // Return an empty vector in case of any errors or if no JSON is returned
    Vec::new()
}

async fn api_server(endpoint: &str, data: Value) -> Value {
    let method = Method::POST;
    match make_request::<Value>(endpoint, method, Some(data.clone()), Some(get_headers())).await {
        Ok(response) => {
            if let Some(json) = response.json {
                return json;
            } else {
                println!("{} {}", endpoint, data);
                eprintln!("Status: {}", response.status);
                return json!({});

                // println!("No JSON returned.");
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            return json!({});
        }
    }
}

async fn settle_markets(
    bet_map: &HashMap<String, Vec<Value>>,
    bf_rest_server_url: &String,
    api_server_url: &String,
    bf_account: &String,
    closed_market_ids: &Vec<String>,
) -> Vec<Value> {
    println!(
        "{} | {} | [Unsettled] Inactive Market Ids {:?}",
        get_current_datetime(),
        bf_account,
        &closed_market_ids
    );

    let mut settled_markets: Vec<Value> = Vec::new();
    for market_id in closed_market_ids {
        if let Some(values) = bet_map.get(market_id) {
            settled_markets.extend(values.clone());
        }
    }

    // let chunk_size = 500;
    // let total_batches = (settled_markets.len() + BATCH_SIZE - 1) / chunk_size;

    // println!(
    //     "{} | {} | Processing {} bets in {} batches",
    //     get_current_datetime(),
    //     bf_account,
    //     settled_markets.len(),
    //     total_batches
    // );

    let bf_settlement_ep = format!("{}/bf/settled-order", bf_rest_server_url);
    let mut processed_bet_ids = HashSet::new(); // Track settled bet IDs

    // **Process batches sequentially**
    for chunk in settled_markets.chunks(BATCH_SIZE) {
        println!(
            "{} | {} | Processing {} bets",
            get_current_datetime(),
            bf_account,
            chunk.to_vec().len()
        );
    
        let data: Value = serde_json::json!({
            "bf_username": bf_account,
            "betStatus": "SETTLED",
            "betIds": get_ids_as_string(&chunk.to_vec(), "BF_BET_ID".to_string()),
            "customerOrderRefs": get_ids_as_string(&chunk.to_vec(), "ID".to_string())
        });

        // println!(
        //     "{} | {} | Sending batch {}/{} ({} bets)",
        //     get_current_datetime(),
        //     bf_account,
        //     i + 1,
        //     total_batches,
        //     chunk.len()
        // );

        match make_request::<Value>(
            &bf_settlement_ep,
            Method::GET,
            Some(data.clone()),
            Some(get_headers()),
        )
        .await
        {
            Ok(response) => {
                if let Some(json) = response.json {
                    if let Some(data) = json.get("data") {
                        if let Some(array) = data.as_array() {
                            println!(
                                "{} | [{}-SETTLED] {} bets",
                                get_current_datetime(),
                                bf_account,
                                array.len()
                            );
                        }
                    }

                    let response = serde_json::from_value::<SettledBetResponse>(json).unwrap();
                    if response.message == "Success" {
                        for bet in response.data {
                            if let Some(order_ref) = bet.customer_order_ref {
                                let endpoint = format!(
                                    "{}/v1/api/bf_placebet/status/update_settled",
                                    &api_server_url
                                );
                                api_server(
                                    &endpoint,
                                    json!({
                                        "ID": order_ref,
                                        "BF_BET_ID": bet.bet_id,
                                        "RESULT": bet.bet_outcome,
                                        "SIZE_SETTLED": bet.size_settled,
                                        "SETTLED_ON": bet.settled_date,
                                        "PROFIT": bet.profit,
                                        "PRICE_MATCHED": bet.price_matched
                                    }),
                                )
                                .await;
                                processed_bet_ids.insert(bet.bet_id.clone());
                            }
                        }
                    }
                }
            }
            Err(e) => {
                println!(
                    "{} | {} | Error processing batch: {}",
                    get_current_datetime(),
                    bf_account,
                    e
                );
            }
        }
    }

    settled_markets
    .into_iter()
    .filter(|bet| {
        if let Some(bet_id) = bet.get("BF_BET_ID").and_then(|id| id.as_str()) {
            !processed_bet_ids.contains(bet_id)
        } else {
            true // If no BF_BET_ID, retain the bet
        }
    })
    .collect()
}

// async fn settle_markets(
//     bet_map: &HashMap<String, Vec<Value>>,
//     bf_rest_server_url: &String,
//     api_server_url: &String,
//     // bf_feed_url: &String,
//     bf_account: &String,
//     closed_market_ids: &Vec<String>,
// ) -> Vec<Value> {
//     println!(
//         "{} | {} | [Unsettled] Inactive Market Ids {:?}",
//         get_current_datetime(),
//         bf_account,
//         &closed_market_ids
//     );

//     let mut settled_markets: Vec<Value> = Vec::new();
//     for market_id in closed_market_ids {
//         if let Some(values) = bet_map.get(market_id) {
//             settled_markets.extend(values.clone()); // Add values to the result
//         }
//     }

//     // Now bet_map contains the market_id and associated id/result pairs
//     let bf_settlement_ep = format!("{}/bf/settled-order", bf_rest_server_url);
//     let data: Value = serde_json::json!({
//         "bf_username": bf_account,
//         "betStatus": "SETTLED",
//         "betIds": get_ids_as_string(&settled_markets, "BF_BET_ID".to_string()),
//         "customerOrderRefs": get_ids_as_string(&settled_markets, "ID".to_string())
//     });

//     // println!("EP:  {}", bf_settlement_ep);
//     // println!("Sending: {}", data);

//     match make_request::<Value>(
//         &bf_settlement_ep,
//         Method::GET,
//         Some(data.clone()),
//         Some(get_headers()),
//     )
//     .await
//     {
//         Ok(response) => {
//             // println!("Check Settled Bets: {}", response.status);
//             if let Some(json) = response.json {
//                 if let Some(data) = json.get("data") {
//                     if let Some(array) = data.as_array() {
//                         let len = array.len();
//                         println!(
//                             "{} | [{}-SETTLED] {} bets",
//                             get_current_datetime(),
//                             bf_account,
//                             len
//                         );
//                     } else {
//                         println!("[Error?] 'data' is not an array: {:?}", data);
//                         return settled_markets;
//                     }
//                 } else {
//                     println!("[Error?] JSON: {}", json);
//                     return settled_markets;
//                 }

//                 let response = serde_json::from_value::<SettledBetResponse>(json).unwrap();
//                 if response.message == "Success" {
//                     let sb = response.data;
//                     for bet in sb {
//                         if bet.customer_order_ref.is_none() {
//                             eprintln!("Error customerOrderRef is missing");
//                             println!("^ {:?}", bet);
//                             continue;
//                         }
//                         println!(
//                             "{} | {} | {} {} {} {} {} {}",
//                             get_current_datetime(),
//                             bf_account,
//                             bet.bet_id,
//                             bet.customer_order_ref.clone().unwrap(),
//                             bet.bet_outcome,
//                             bet.profit,
//                             bet.size_settled,
//                             bet.settled_date
//                         );
//                         let endpoint = format!(
//                             "{}/v1/api/bf_placebet/status/update_settled",
//                             &api_server_url
//                         );
//                         // println!("[settle] {} {:#?}", bet.bet_id, &bet.customer_order_ref);
//                         api_server(
//                             &endpoint,
//                             json!({"ID": &bet.customer_order_ref.unwrap(), "BF_BET_ID": &bet.bet_id, "RESULT": bet.bet_outcome, "SIZE_SETTLED": bet.size_settled, "SETTLED_ON": bet.settled_date, "PROFIT": bet.profit, "PRICE_MATCHED": bet.price_matched}),
//                         )
//                         .await;
//                     }
//                 }
//             } else {
//                 println!("EP:  {}", bf_settlement_ep);
//                 println!("Sent: {}", data);
//                 println!("No JSON returned.");
//             }
//         }
//         Err(e) => {
//             println!("EP:  {}", bf_settlement_ep);
//             println!("Sent: {}", data);
//             println!("Error: {}", e)
//         }
//     }
//     settled_markets
// }

async fn unsettled_markets(
    unsettled_bets: &Vec<Value>,
    bf_rest_server_url: &String,
    api_server_url: &String,
    bf_account: &String,
    bet_status: String,
) -> Vec<Value> {
    // const BATCH_SIZE: usize = 50; // Define a suitable batch size
    let mut processed_bet_ids = HashSet::new(); // Track settled bet IDs

    // Split unsettled_bets into chunks
    for chunk in unsettled_bets.chunks(BATCH_SIZE) {
        let bf_settlement_ep = format!("{}/bf/settled-order", bf_rest_server_url);
        let data: Value = serde_json::json!({
            "bf_username": bf_account,
            "betStatus": bet_status,
            "betIds": get_ids_as_string(&chunk.to_vec(), "BF_BET_ID".to_string()),
            "customerOrderRefs": get_ids_as_string(&chunk.to_vec(), "ID".to_string())
        });

        match make_request::<Value>(
            &bf_settlement_ep,
            Method::GET,
            Some(data.clone()),
            Some(get_headers()),
        )
        .await
        {
            Ok(response) => {
                if let Some(json) = response.json {
                    if let Some(data) = json.get("data") {
                        if let Some(array) = data.as_array() {
                            let len = array.len();
                            if len == 0 {
                                continue;
                            }
                            println!(
                                "{} [{}-{}] {} bets",
                                get_current_datetime(),
                                bf_account,
                                bet_status,
                                len
                            );
                        } else {
                            println!("[Error?] 'data' is not an array: {:?}", data);
                            continue;
                        }
                    } else {
                        println!("[Error?] JSON: {}", json);
                        continue;
                    }

                    let response = serde_json::from_value::<CancelledBetResponse>(json).unwrap();
                    if response.message == "Success" {
                        let sb = response.data;
                        for bet in sb {
                            if bet.customer_order_ref.is_none() {
                                eprintln!("Error: customerOrderRef is missing");
                                println!("^ {:?}", bet);
                                continue;
                            }
                            println!(
                                "{} | {} | {} {} {:#?}",
                                get_current_datetime(),
                                bf_account,
                                bet.bet_id,
                                bet.customer_order_ref.clone().unwrap(),
                                bet
                            );
                            let endpoint = format!(
                                "{}/v1/api/bf_placebet/status/update_unsettled",
                                api_server_url
                            );
                            api_server(
                                &endpoint,
                                json!({
                                    "ID": &bet.customer_order_ref.unwrap(),
                                    "BF_BET_ID": &bet.bet_id,
                                    "SETTLED_ON": bet.settled_date,
                                    "STATUS": bet_status
                                }),
                            )
                            .await;
                            processed_bet_ids.insert(bet.bet_id.clone());
                        }
                    }
                } else {
                    println!("EP:  {}", bf_settlement_ep);
                    println!("Sent: {}", data);
                    println!("No JSON returned.");
                }
            }
            Err(e) => {
                println!("EP:  {}", bf_settlement_ep);
                println!("Sent: {}", data);
                println!("Error: {}", e)
            }
        }

    }
    unsettled_bets.clone()
    .into_iter()
    .filter(|bet| {
        if let Some(bet_id) = bet.get("BF_BET_ID").and_then(|id| id.as_str()) {
            !processed_bet_ids.contains(bet_id)
        } else {
            true // If no BF_BET_ID, retain the bet
        }
    })
    .collect()
}

fn get_headers() -> HashMap<String, String> {
    let mut headers = HashMap::new();
    headers.insert("Content-Type".to_string(), "application/json".to_string());
    return headers;
}

async fn unsettled(
    end_point: &str,
) -> (
    HashMap<String, HashMap<String, Vec<Value>>>,
    HashSet<String>,
) {
    let method = Method::GET;

    match make_request::<Value>(end_point, method, None, Some(get_headers())).await {
        Ok(response) => {
            // println!("[Unsettled Bets] Status: {} {}", response.status, end_point);
            if let Some(json) = response.json {
                return extract_bf_bet_ids(json);
            } else {
                // No JSON returned, return an empty HashMap
                println!("No JSON {}", end_point);
                return (HashMap::new(), HashSet::new());
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            return (HashMap::new(), HashSet::new());
        }
    };
}

fn get_ids_as_string(values: &Vec<Value>, key: String) -> String {
    values
        .iter() // Iterate over the Vec<Value>
        .filter_map(|v| v.get(key.as_str())) // Filter out those that have an "ID" field
        .filter_map(|id| match id {
            // Convert the ID to a string
            Value::String(s) => Some(s.clone()), // If ID is a string
            Value::Number(n) => Some(n.to_string()), // If ID is a number
            _ => None,                           // Ignore other types
        })
        .collect::<Vec<String>>() // Collect the IDs into a Vec<String>
        .join(",") // Join the IDs with a comma
}

fn extract_bf_bet_ids(
    json: Value,
) -> (
    HashMap<String, HashMap<String, Vec<Value>>>,
    HashSet<String>,
) {
    let mut account_map: HashMap<String, HashMap<String, Vec<Value>>> = HashMap::new();
    let mut unique_market_ids: HashSet<String> = HashSet::new();

    if let Some(result_array) = json.get("result").and_then(Value::as_array) {
        for item in result_array {
            // Extract bf_account and market_id
            if let Some(bf_account) = item.get("BF_ACCOUNT").and_then(Value::as_str) {
                if let Some(market_id) = item.get("MARKET_ID").and_then(Value::as_str) {
                    // Clone the item to keep the id and result associated with the market_id
                    let item_clone = item.clone();

                    // Add the market_id to the unique set
                    unique_market_ids.insert(market_id.to_string());

                    // Get or insert the nested market map for this bf_account
                    let market_map = account_map
                        .entry(bf_account.to_string())
                        .or_insert_with(HashMap::new);

                    // Insert the item into the inner market_map under the corresponding market_id
                    market_map
                        .entry(market_id.to_string())
                        .or_insert_with(Vec::new)
                        .push(item_clone);
                }
            }
        }
    }

    (account_map, unique_market_ids)
}

// Bet Status

#[derive(Serialize, Deserialize, Debug)]
pub struct Root {
    pub op: String,
    pub id: u64,
    pub clk: String,
    pub pt: u64,
    pub oc: Vec<OrderChange>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OrderChange {
    pub id: String,
    pub orc: Option<Vec<OrderRunnerChange>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OrderRunnerChange {
    pub id: u64,
    pub uo: Option<Vec<UpdateOrder>>,
    pub mb: Option<Vec<Vec<f64>>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateOrder {
    pub id: String,
    pub p: f64,
    pub s: f64,
    pub side: String,
    pub status: String,
    pub pt: String,
    pub ot: String,
    pub pd: u64,
    pub md: Option<u64>,
    pub avp: Option<f64>,
    pub sm: f64,
    pub sr: f64,
    pub sl: f64,
    pub sc: f64,
    pub sv: f64,
    #[serde(default)]
    pub rac: Option<String>,
    pub rc: Option<String>,
    pub rfo: String,
    pub rfs: String,
}
impl UpdateOrder {
    pub fn persistence_type(&self) -> &str {
        match self.pt.as_str() {
            "P" | "PERSIST" => "PERSIST",
            "L" | "LAPSE" => "LAPSE",
            _ => self.pt.as_str() // default case
        }
    }
}

async fn handle_order_change(buf: &str) {
    println!("Order Change {:#?}", buf);
    // let order_change: Root = serde_json::from_str(&buf).unwrap();
    let order_change: Root = serde_json::from_str(&buf).unwrap_or_else(|e| {
        eprintln!("Fatal Parsing error: {}", e); // Log the error
        std::process::exit(1); // Exit with code 1 (error)
    });
    let api_server_url = env::var("API_SERVER_URL").expect("API_SERVER_URL not set");

    let oc = order_change.oc;
    for o in oc {
        // println!("Market ID {}", o.id);
        let m_orc = o.orc.unwrap_or(vec![]);
        for oc in m_orc {
            if let Some(update_orders) = oc.uo {
                for update_order in update_orders {
                    let avg_price = update_order.avp.unwrap_or(0.0);
                    println!(
                        "{} BetID | {} | {} AveragePriceMatched {} SizeMatched {} SizeCancelled {} SizeLapsed {} SizeRemaining {} SizeVoided {}",
                        Local::now().format("%Y-%m-%d %H:%M:%S"),
                        update_order.id,
                        update_order.persistence_type(),
                        update_order.avp.unwrap_or(0.0),
                        update_order.sm,
                        update_order.sc,
                        update_order.sl,
                        update_order.sr,
                        update_order.sv
                    );
                    if update_order.sm != 0.0
                        || update_order.sc != 0.0
                        || update_order.sl != 0.0
                        || update_order.sv != 0.0
                    {
                        let data = serde_json::json!({
                            "BF_BET_ID": update_order.id,
                            "PRICE": update_order.p,
                            "PERSISTENCE_TYPE": update_order.persistence_type(),
                            "MARKET_ID": o.id,
                            "SIZE_MATCHED": update_order.sm,
                            "SIZE_REMAINING": update_order.sr,
                            "SIZE_LAPSED": update_order.sl,
                            "SIZE_CANCELLED": update_order.sc,
                            "SIZE_VOIDED": update_order.sv,
                            "PRICE_MATCHED": avg_price,
                        });
                        if update_order.status == "ELAPSED" {
                            println!("BF_BET_ID {} Status {}", update_order.id, update_order.status) ;
                        }
                        sleep(Duration::from_secs(1)).await; // Delay
                        let end_point = format!("{}/v1/api/bf_placebet/order_change", api_server_url);
                        api_server(&end_point, data).await;
                    }
                }
            } else {
                println!("No update orders found for oc ID {}", oc.id);
            }
        }
    }
}

async fn handle_order_subscription(
    tls_stream: Arc<Mutex<TlsStream<TcpStream>>>,
) -> Result<(), serde_json::Error> {
    println!("Subscribing to order change");

    let subscription_request = OrderSubscription {
        op: "orderSubscription".to_string(),
        id: 1, //unique_int(),
        order_filter: OrderFilter {},
        conflateMs: 0,
        heartbeatMs: 5000,
        segmentationEnabled: false,
    };

    let subscription_payload = serde_json::to_string(&subscription_request).unwrap();

    println!("{}", subscription_payload);

    let mut stream = tls_stream.lock().await;
    if let Err(e) = stream.write_all(subscription_payload.as_bytes()).await {
        return Err(serde_json::Error::custom(e.to_string()));
    }

    if let Err(e) = stream.write_all(b"\r\n").await {
        return Err(serde_json::Error::custom(e.to_string()));
    }

    Ok(())
}

async fn bet_status(bf_account: String) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let bf_stream_server = env::var("BF_STREAM_SERVER").expect("BF_STREAM_SERVER not defined");
    let bf_rest_server_url = env::var("BF_REST_SERVER_URL").expect("BF_REST_SERVER_URL not set");

    loop {
        // Retrieve authentication credentials
        let credentials = match get_bf_auth(bf_account.clone(), bf_rest_server_url.clone()).await {
            Some(creds) => creds,
            None => {
                eprintln!("[error] Credentials not found for account: {}", bf_account);
                sleep(Duration::from_secs(60)).await; // Retry after 60 seconds
                continue;
            }
        };
        // Establish TLS connection to Betfair
        let tls_stream = Arc::new(Mutex::new(
            connect_betfair_tls_stream(credentials.clone(), bf_stream_server.clone()).await?,
        ));

        // Spawn order subscription handler
        tokio::spawn({
            let tls_stream = tls_stream.clone();
            async move {
                if let Err(e) = handle_order_subscription(tls_stream).await {
                    eprintln!("Error in handle_order_subscription: {}", e);
                }
            }
        });

        sleep(Duration::from_secs(2)).await;

        if let Err(e) = subscribe(tls_stream.clone()).await {
            eprintln!("Error in subscribe for account {}: {}", bf_account, e);
            // sleep(Duration::from_secs(10)); // Retry after 10 seconds
        }
    }
}

pub async fn subscribe(
    tls_stream: Arc<Mutex<TlsStream<TcpStream>>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = String::new();
    let mut stream_guard = tls_stream.lock().await;
    let mut stream_reader = BufReader::new(&mut *stream_guard);

    loop {
        let read_timeout =
            tokio::time::timeout(Duration::from_secs(60), stream_reader.read_line(&mut buf));

        match read_timeout.await {
            Ok(Ok(0)) => {
                eprintln!("Connection closed.");
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "Connection closed",
                )));
            }
            Ok(Ok(_)) => {
                if buf.contains("HEARTBEAT")
                    || buf.contains("initialClk")
                    || buf.contains("connection")
                {
                    buf.clear();
                    continue;
                }
                if buf.contains("id") {
                    handle_order_change(&buf).await;
                } else if !buf.is_empty() {
                    println!("Unhandled {}", buf);
                }
                buf.clear();
            }
            Ok(Err(e)) => {
                eprintln!("Error reading from stream: {}", e);
                return Err(Box::new(e));
            }
            Err(_) => {
                eprintln!("No data for 60 seconds... reconnecting.");
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "No data for 60 seconds",
                )));
            }
        }
    }
}
