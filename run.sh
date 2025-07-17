export REDIS_FE_URL=redis://18.200.237.252:6379/
export REDIS_BE_URL=redis://18.200.237.252:6479/
export BF_STREAM_SERVER=stream-api.betfair.com
export BF_FEED_URL=http://127.0.0.1:8082
export BF_REST_SERVER_URL=https://dev-bf-rest.bookiekit.net
export BF_REST_SERVER_URL=http://127.0.0.1:8080
export N_SHARDS=1
export WS_MAX_MARKETS=3
export WS_EVENT_TYPE_IDS="7,4339"
export API_SERVER_URL=http://127.0.0.1:8081
export SENTRY_ENABLED=true
export SENTRY_DSN=https://3209fa7babded815fd0f3301e39d2c64@o4509648546693120.ingest.us.sentry.io/4509667210166272
cargo run --bin out

