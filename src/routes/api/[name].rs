use frosh::prelude::*;

use crate::state::AppState;

pub async fn get(ctx: Context<AppState>) -> String {
    let name = ctx.param("name").unwrap_or("");
    let mut chars = name.chars();
    let capitalized = match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    };
    format!("Hello, {capitalized}!")
}
