use frosh::poem::Response;
use frosh::prelude::*;

use crate::search::perform_search;
use crate::state::AppState;

pub async fn get(ctx: Context<AppState>) -> Response {
    let query = ctx.query_param("q").unwrap_or_default().trim().to_owned();
    let lang = ctx.query_param("lang").unwrap_or_else(|| "en".to_owned());
    let limit = ctx
        .query_param("limit")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(20)
        .min(50);

    let results = perform_search(&query, &lang, limit);
    let body = serde_json::json!({
        "results": results,
        "query": query,
    })
    .to_string();

    Response::builder()
        .content_type("application/json; charset=utf-8")
        .body(body)
}
