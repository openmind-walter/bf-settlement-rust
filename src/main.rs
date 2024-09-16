// use bf_common_utils::get_bf_auth::connect_betfair_tls_stream;
// use bf_common_utils::get_bf_auth::get_bf_auth;
use bf_common_utils::get_bf_auth::get_current_datetime;
use bf_common_utils::get_bf_auth::make_request;
// use bf_model::order_change::OrderChangeMessage;
// use bf_model::order_change::OrderFilter;
// use bf_model::order_change::OrderSubscription;
use dotenv::dotenv;
// use futures_util::future::pending;
// use futures_util::lock::Mutex;
use reqwest::Method;
// use serde::ser::Error;
use serde::Deserialize;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::env;
// use  std::sync::Arc;
// use tokio::io::AsyncBufReadExt;
// use tokio::io::AsyncWriteExt;
// use tokio::io::BufReader;
// use tokio::net::TcpStream;
use std::collections::HashSet;

// use tokio_rustls::TlsStream;

use tokio::time::{sleep, Duration};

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
    pub handicap: i32,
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


// #[derive(Debug, Clone)]
// struct CachedAuth {
//     credentials: Credentials,
//     headers: HeaderMap,
// }

// // Global variable to store cached credentials and headers
// // static CACHED_AUTH: Lazy<Arc<Mutex<Option<CachedAuth>>>> = Lazy::new(|| Arc::new(Mutex::new(None)));
// static CACHED_AUTH_MAP: Lazy<Arc<Mutex<HashMap<String, CachedAuth>>>> =
//     Lazy::new(|| Arc::new(Mutex::new(HashMap::new())));


// pub async fn bf_request(
//     bf_account: String,
//     params: serde_json::Value,
//     method: &str,
//     configuration: &Configuration,
//     url: String,
//     service_name: &str,
// ) -> Result<reqwest::Response, Box<dyn Error>> {

//     let mut cached_auth_map = CACHED_AUTH_MAP.lock().await;
//     let b_fetch_credentials = match cached_auth_map.get(&bf_account) {
//         Some(cached_auth) => {
//             if has_token_expired(&cached_auth.credentials) {
//                 cached_auth_map.remove(&bf_account);
//                 true
//             } else {
//                 false
//             }
//         }
//         None => true,
//     };

//     if b_fetch_credentials {
//         // If not cached, fetch credentials and construct headers
//         if let Some(credentials) = get_bf_auth(bf_account.clone(), url.clone()).await {
//             let mut headers = HeaderMap::new();
//             headers.insert("Accept", HeaderValue::from_static("application/json"));
//             headers.insert("Content-Type", HeaderValue::from_static("application/json"));
//             headers.insert(
//                 "X-Authentication",
//                 HeaderValue::from_str(&credentials.token).map_err(|e| {
//                     eprintln!("Error setting X-Authentication header: {}", e);
//                     e
//                 })?,
//             );
//             headers.insert(
//                 "X-Application",
//                 HeaderValue::from_str(&credentials.app_key).map_err(|e| {
//                     eprintln!("Error setting X-Application header: {}", e);
//                     e
//                 })?,
//             );

//             cached_auth_map.insert(
//                 bf_account.clone(),
//                 CachedAuth {
//                     credentials,
//                     headers,
//                 },
//             );
//         } else {
//             eprintln!(
//                 "Failed to get Betfair authentication for account: {}",
//                 bf_account
//             );
//             return Err("Failed to get Betfair authentication".into());
//         }
//     }

//     drop(cached_auth_map);

//     let cached_auth = CACHED_AUTH_MAP
//         .lock()
//         .await
//         .get(&bf_account)
//         .unwrap()
//         .clone();

//     let id = request_id();
//     let def = RequestPayload {
//         jsonrpc: "2.0".to_string(),
//         method: format!("SportsAPING/v1.0/{}", service_name), //.to_owned(),
//         params,
//         id,
//     };

//     let form_data = serde_json::to_string(&def)?;

//     let client = reqwest::Client::new();
//     client
//         .post(&configuration.betfair_betting_url)
//         .headers(cached_auth.headers.clone())
//         .body(form_data)
//         .send()
//         .await
//         .map_err(|e| Box::new(e) as Box<dyn Error>)
// }

// pub struct Configuration {
//     pub betfair_betting_url: String,
// }
    
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // env_logger::init();
    dotenv().ok();

    let bf_rest_server_url = env::var("BF_REST_SERVER_URL").expect("BF_REST_SERVER_URL not set");
    let api_server_url = env::var("API_SERVER_URL").expect("API_SERVER_URL not set");
    let bf_feed_url = env::var("BF_FEED_URL").expect("BF_FEED_URL not set");

    // Spawn a task to run every 3 minutes
    let end_point = format!("{}/v1/api/bf_placebet/pending", api_server_url);
    let bf_rest_server_url_clone = bf_rest_server_url.clone();
    let api_server_url_clone = api_server_url.clone();
    let bf_feed_url_clone = bf_feed_url.clone();

    // tokio::spawn(async move {
        loop {
            let (bet_account_map, market_ids) = unsettled(&end_point).await;
            // let market_ids: Vec<&String> = bet_map.keys().collect();
            if !market_ids.is_empty() {
                println!(
                    "{} [Unsettled] Market Ids {:?}",
                    get_current_datetime(),
                    &market_ids
                );

                let closed_market_ids = get_inactive_markets(market_ids, &bf_feed_url_clone).await;
                if closed_market_ids.is_empty() {
                    println!("{} No Inactive Markets", get_current_datetime());
                } else {
                    for (bf_account, bet_map) in bet_account_map.iter() {
                        let unsettled_bets = settle_markets(
                            bet_map,
                            &bf_rest_server_url_clone,
                            &api_server_url_clone,
                            &bf_account,
                            &closed_market_ids,
                        )
                        .await;
                        if !unsettled_bets.is_empty() {
                            // println!("Checking Lapsed / Cancelled Bets {:#?}", unsettled_bets);
                            unsettled_markets(
                                &unsettled_bets,
                                &bf_rest_server_url_clone,
                                &api_server_url_clone,
                                &bf_account,
                                "CANCELLED".to_string(),
                            )
                            .await;
                            unsettled_markets(
                                &unsettled_bets,
                                &bf_rest_server_url_clone,
                                &api_server_url_clone,
                                &bf_account,
                                "LAPSED".to_string(),
                            )
                            .await;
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
            sleep(Duration::from_secs(180)).await;
        }
    // });

    // tokio::spawn(async move {
    //     placebet(postgres_url.to_owned()).await;
    // });

    // println!("Subscribing");

    // subscribe(tls_stream_clone, api_server_url).await;

    // Ok(())
}

// async fn handle_order_subscription(
//     tls_stream: Arc<Mutex<TlsStream<TcpStream>>>,
// ) -> Result<(), serde_json::Error> {
//     println!("Subscribing to order change");

//     let subscription_request = OrderSubscription {
//         op: "orderSubscription".to_string(),
//         id: 1,
//         order_filter: OrderFilter {},
//         conflateMs: 500,
//         heartbeatMs: 15000,
//         segmentationEnabled: false,
//     };

//     let subscription_payload = serde_json::to_string(&subscription_request).unwrap();

//     println!("{}", subscription_payload);

//     let mut stream = tls_stream.lock().await;
//     if let Err(e) = stream.write_all(subscription_payload.as_bytes()).await {
//         return Err(serde_json::Error::custom(e.to_string()));
//     }

//     if let Err(e) = stream.write_all(b"\r\n").await {
//         return Err(serde_json::Error::custom(e.to_string()));
//     }

//     Ok(())
// }

// fn remove_prefix_from_json_array(json_array: &Value) -> Vec<String> {
//     // Ensure the JSON value is an array
//     let binding = vec![];
//     let array = json_array.as_array().unwrap_or(&binding);

//     // Use iterators to process the array and remove the "bf_" prefix
//     array
//         .iter()
//         .filter_map(|item| {
//             item.as_str()
//                 .map(|s| s.strip_prefix("bf_").unwrap_or(s).to_string())
//         })
//         .collect()
// }

async fn get_inactive_markets(
    market_ids: HashSet<String>,
    bf_feed_url: &String,
) -> Vec<String> {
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

async fn api_server(endpoint: &str, data: Value) {
    let method = Method::POST;
    match make_request::<Value>(endpoint, method, Some(data.clone()), Some(get_headers())).await {
        Ok(response) => {
            if let Some(json) = response.json {
                // println!("JSON: {}", json);
            } else {
                println!("{} {}", endpoint, data);
                eprintln!("Status: {}", response.status);
                // println!("No JSON returned.");
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}

async fn settle_markets(
    bet_map: &HashMap<String, Vec<Value>>,
    bf_rest_server_url: &String,
    api_server_url: &String,
    // bf_feed_url: &String,
    bf_account: &String,
    closed_market_ids: &Vec<String>,
) -> Vec<Value> {
    println!(
        "{} | {} | [Unsettled] Inactive Market Ids {:?}",
        bf_account,
        get_current_datetime(),
        &closed_market_ids
    );

    let mut settled_markets: Vec<Value> = Vec::new();
    for market_id in closed_market_ids {
        if let Some(values) = bet_map.get(market_id) {
            settled_markets.extend(values.clone()); // Add values to the result
        }
    }

    // Now bet_map contains the market_id and associated id/result pairs
    let bf_settlement_ep = format!("{}/bf/settled-order", bf_rest_server_url);
    let data: Value = serde_json::json!({
        "bf_username": bf_account,
        "betStatus": "SETTLED",
        "betIds": get_ids_as_string(&settled_markets, "BF_BET_ID".to_string()),
        "customerOrderRefs": get_ids_as_string(&settled_markets, "ID".to_string())
    });

    // println!("EP:  {}", bf_settlement_ep);
    // println!("Sending: {}", data);

    match make_request::<Value>(
        &bf_settlement_ep,
        Method::GET,
        Some(data.clone()),
        Some(get_headers()),
    )
    .await
    {
        Ok(response) => {
            // println!("Check Settled Bets: {}", response.status);
            if let Some(json) = response.json {
                if let Some(data) = json.get("data") {
                    if let Some(array) = data.as_array() {
                        let len = array.len();
                        println!("{} | [{}-SETTLED] {} bets", bf_account, get_current_datetime(), len);
                    } else {
                        println!("[Error?] 'data' is not an array: {:?}", data);
                        return settled_markets;
                    }
                } else {
                    println!("[Error?] JSON: {}", json);
                    return settled_markets;
                }

                let response = serde_json::from_value::<SettledBetResponse>(json).unwrap();
                if response.message == "Success" {
                    let sb = response.data;
                    for bet in sb {
                        if bet.customer_order_ref.is_none() {
                            eprintln!("Error customerOrderRef is missing");
                            println!("^ {:?}", bet);
                            continue;
                        }
                        println!(
                            "{} | {} | {} {} {} {} {} {}",
                            get_current_datetime(),
                            bf_account, 
                            bet.bet_id,
                            bet.customer_order_ref.clone().unwrap(),
                            bet.bet_outcome,
                            bet.profit,
                            bet.size_settled,
                            bet.settled_date
                        );
                        let endpoint = format!(
                            "{}/v1/api/bf_placebet/status/update_settled",
                            &api_server_url
                        );
                        // println!("[settle] {} {:#?}", bet.bet_id, &bet.customer_order_ref);
                        api_server(
                            &endpoint,
                            json!({"ID": &bet.customer_order_ref.unwrap(), "BF_BET_ID": &bet.bet_id, "RESULT": bet.bet_outcome, "SIZE_SETTLED": bet.size_settled, "SETTLED_ON": bet.settled_date, "PROFIT": bet.profit, "PRICE_MATCHED": bet.price_matched}),
                        )
                        .await;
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
    settled_markets
}

async fn unsettled_markets(
    unsettled_bets: &Vec<Value>,
    bf_rest_server_url: &String,
    api_server_url: &String,
    // bf_feed_url: &String,
    bf_account: &String,
    bet_status: String,
) {
    // Now bet_map contains the market_id and associated id/result pairs
    let bf_settlement_ep = format!("{}/bf/settled-order", bf_rest_server_url);
    let data: Value = serde_json::json!({
        "bf_username": bf_account,
        "betStatus": bet_status,
        "betIds": get_ids_as_string(&unsettled_bets, "BF_BET_ID".to_string()),
        "customerOrderRefs": get_ids_as_string(&unsettled_bets, "ID".to_string())
    });

    // println!("EP:  {}", bf_settlement_ep);
    // println!("Sending: {}", data);

    match make_request::<Value>(
        &bf_settlement_ep,
        Method::GET,
        Some(data.clone()),
        Some(get_headers()),
    )
    .await
    {
        Ok(response) => {
            // println!("Check {} Bets: {}", bet_status, response.status);
            // println!("Response: {:#?}", response);
            if let Some(json) = response.json {
                if let Some(data) = json.get("data") {
                    if let Some(array) = data.as_array() {
                        let len = array.len();
                        if len == 0 {
                            return;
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
                        return;
                    }
                } else {
                    println!("[Error?] JSON: {}", json);
                    return;
                }

                let response = serde_json::from_value::<CancelledBetResponse>(json).unwrap();
                if response.message == "Success" {
                    let sb = response.data;
                    for bet in sb {
                        if bet.customer_order_ref.is_none() {
                            eprintln!("Error customerOrderRef is missing");
                            println!("^ {:?}", bet);
                            continue;
                        }
                        println!(
                            "{} | {} | {} {} {:#?}",
                            get_current_datetime(),
                            bf_account, 
                            bet.bet_id,
                            bet.customer_order_ref.clone().unwrap(),
                            bet // bet.bet_outcome,
                                // bet.profit,
                                // // bet.size_settled,
                                // bet.settled_date
                        );
                        let endpoint = format!(
                            "{}/v1/api/bf_placebet/status/update_unsettled",
                            &api_server_url
                        );
                        api_server(
                                &endpoint,
                                json!({"ID": &bet.customer_order_ref.unwrap(), "BF_BET_ID": &bet.bet_id, "SETTLED_ON": bet.settled_date, "STATUS": bet_status }),
                            )
                            .await;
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

// // pub async fn closed_market(market_id: String) {}
// pub async fn subscribe(tls_stream: Arc<Mutex<TlsStream<TcpStream>>>, api_server_url: String) {
//     let mut buf = String::new();
//     let mut stream_guard = tls_stream.lock().await;
//     let mut stream_reader = BufReader::new(&mut *stream_guard);
//     let end_point = format!("{}/v1/api/bf_bet_status", api_server_url);

//     loop {
//         let _ = stream_reader.read_line(&mut buf).await;
//         if buf.contains("HEARTBEAT") {
//             buf.clear();
//             continue;
//         }
//         if !buf.contains("ocm") {
//             if !buf.is_empty() {
//                 println!("{}", buf);
//             }
//             buf.clear();
//             continue;
//         }
//         println!("{}", buf);
//         let order_change: OrderChangeMessage = serde_json::from_str(&buf).unwrap();
//         for oc in order_change.oc.unwrap_or_default() {
//             if !oc.closed.is_none() {
//                 println!("Market Closed {}", oc.market_id);
//                 let end_point = format!("{}/v1/api/bf_bet_status_closed_market", api_server_url);
//                 let data = Some(serde_json::json!({
//                     "MARKET_ID": oc.market_id,
//                 }));
//                 store_in_db(data.clone(), &end_point).await;
//                 continue;
//             }
//             if let Some(order_chng) = oc.orc.clone() {
//                 println!("[order] market {}: {:?}", oc.market_id, order_chng);
//                 for o in order_chng {
//                     let uo = o.unmatched_order;
//                     if !uo.is_none() {
//                         for o in uo.unwrap() {
//                             let status: String;
//                             if !o.matched_date.is_none() {
//                                 if o.size_remaining == 0 as f64 {
//                                     status = "MATCHED".to_string();
//                                 } else {
//                                     status = "PARTIAL MATCH".to_string();
//                                 }
//                             } else {
//                                 status = "UNMATCHED".to_string();
//                             }
//                             let data = Some(serde_json::json!({
//                                 "BF_BET_ID": o.bet_id,
//                                 "BF_PLACEBET_ID": o.bf_placebet_id,
//                                 "STATUS": status,
//                                 "SIZE_MATCHED": o.size_matched,
//                                 "SIZE_REMAINING": o.size_remaining,
//                                 "SIZE_LAPSED": o.size_lapsed,
//                                 "SIZE_CANCELLED": o.size_cancelled,
//                                 "SIZE_VOIDED": o.size_voided,
//                                 "AVG_PRICE": o.average_price,
//                             }));

//                             sleep(Duration::from_secs(2)).await; // Delay for 2 seconds
//                             store_in_db(data.clone(), &end_point).await;
//                         }
//                     }
//                 }

//                 // "INSERT INTO bf_bet_status (bf_bet_id, bf_placebet_id,  status, created_on, size, avg_price) VALUES (356747099766, 57, 'MATACHED', '2024-08-06 20:48:32', 1, 1.05 )"
//             }
//         }
//         buf.clear();
//     }
// }

fn get_headers() -> HashMap<String, String> {
    let mut headers = HashMap::new();
    headers.insert("Content-Type".to_string(), "application/json".to_string());
    return headers;
}

// async fn store_in_db(data: Option<Value>, end_point: &String) {
//     let method = Method::POST;

//     match make_request::<Value>(end_point, method, data, Some(get_headers())).await {
//         Ok(response) => {
//             if let Some(json) = response.json {
//                 if let Some(status) = json.get("status").and_then(|v| v.as_str()) {
//                     if status != "ok" {
//                         println!("[store_in_db] {:?}", json);
//                     }
//                 }
//             } else {
//                 println!("** Status: {} {}", response.status, end_point);
//             }
//         }
//         Err(e) => eprintln!("Error: {}", e),
//     }
// }

async fn unsettled(end_point: &str) -> (HashMap<String, HashMap<String, Vec<Value>>>, HashSet<String>) {
    let method = Method::GET;

    match make_request::<Value>(end_point, method, None, Some(get_headers())).await {
        Ok(response) => {
            // println!("[Unsettled Bets] Status: {} {}", response.status, end_point);
            if let Some(json) = response.json {
                return extract_bf_bet_ids(json)
            } else {
                // No JSON returned, return an empty HashMap
                println!("No JSON");
                return (HashMap::new(), HashSet::new())
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            return (HashMap::new(), HashSet::new())
        }
    };

    // (hm, HashSet::new())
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

// fn extract_bf_bet_ids(json: Value) -> HashMap<String, Vec<Value>> {
//     let mut market_map: HashMap<String, Vec<Value>> = HashMap::new();
//     if let Some(result_array) = json.get("result").and_then(Value::as_array) {
//         for item in result_array {
//             // Extract market_id, id, and result
//             if let Some(market_id) = item.get("MARKET_ID").and_then(Value::as_str) {
//                 // Clone the item to keep the id and result associated with the market_id
//                 let item_clone = item.clone();
//                 // Insert into the map
//                 market_map
//                     .entry(market_id.to_string())
//                     .or_insert_with(Vec::new)
//                     .push(item_clone);
//             }
//         }
//     }

//     market_map
// }


fn extract_bf_bet_ids(json: Value) -> (HashMap<String, HashMap<String, Vec<Value>>>, HashSet<String>) {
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