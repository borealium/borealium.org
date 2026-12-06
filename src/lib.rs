pub mod islands;
pub mod types;

#[cfg(not(target_arch = "wasm32"))]
pub mod app;
#[cfg(not(target_arch = "wasm32"))]
pub mod components;
#[cfg(not(target_arch = "wasm32"))]
pub mod data;
#[cfg(not(target_arch = "wasm32"))]
pub mod i18n;
#[cfg(not(target_arch = "wasm32"))]
pub mod markdown;
#[cfg(not(target_arch = "wasm32"))]
pub mod search;
#[cfg(not(target_arch = "wasm32"))]
pub mod state;

pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/routes_manifest.rs"));
    include!(concat!(env!("OUT_DIR"), "/fs_router.rs"));
    include!(concat!(env!("OUT_DIR"), "/islands_manifest.rs"));
    include!(concat!(env!("OUT_DIR"), "/island_registry.rs"));
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use frosh::poem::http::{StatusCode, header};

    use crate::app::build_app;
    use crate::generated::{ISLAND_MANIFEST, ROUTE_MANIFEST};

    #[test]
    fn build_script_discovers_all_routes_and_islands() {
        let patterns: Vec<&str> = ROUTE_MANIFEST.iter().map(|r| r.url_pattern).collect();
        assert!(patterns.contains(&"/:lang?"));
        assert!(patterns.contains(&"/:lang?/about"));
        assert!(patterns.contains(&"/:lang?/privacy"));
        assert!(patterns.contains(&"/:lang?/search"));
        assert!(patterns.contains(&"/:lang?/category/:id"));
        assert!(patterns.contains(&"/:lang?/language/:tag"));
        assert!(patterns.contains(&"/:lang?/resource/:id"));
        assert!(patterns.contains(&"/:lang?/doc/*slug"));
        assert!(patterns.contains(&"/:lang?/post/*slug"));
        assert!(patterns.contains(&"/api/search"));
        assert!(patterns.contains(&"/api/:name"));

        let island_names: Vec<&str> = ISLAND_MANIFEST.iter().map(|i| i.name).collect();
        assert!(island_names.contains(&"SearchForm"));
        assert!(island_names.contains(&"TtsTest"));
        assert!(island_names.contains(&"LanguageMap"));
    }

    #[tokio::test]
    async fn core_pages_redirects_markdown_and_search_work() {
        let client = build_app().test_client();

        // Root redirects based on Accept-Language
        let root = client
            .get("/")
            .header(header::ACCEPT_LANGUAGE, "se,nb;q=0.8")
            .send()
            .await;
        root.assert_status(StatusCode::FOUND);
        root.assert_header(header::LOCATION, "/se/");

        // Trailing slash canonicalization skips /api/ and files
        let no_slash = client.get("/en/about").send().await;
        no_slash.assert_status(StatusCode::MOVED_PERMANENTLY);
        no_slash.assert_header(header::LOCATION, "/en/about/");

        // Landing page renders SSR HTML + islands + hreflang + styles.css
        let home = client.get("/en/").send().await;
        home.assert_status_is_ok();
        let home_html = home.0.into_body().into_string().await.unwrap();
        assert!(home_html.starts_with("<!DOCTYPE html>"));
        assert!(home_html.contains("<html lang=\"en\" dir=\"ltr\">"));
        assert!(home_html.contains("data-frosh-island=\"SearchForm\""));
        assert!(home_html.contains("data-frosh-island=\"LanguageMap\""));
        assert!(home_html.contains("/styles.css?__frosh="));
        assert!(home_html.contains("Divvun Keyboards"));
        assert!(home_html.contains("Divvun Manager"));

        // RTL support for Yiddish
        let yi = client.get("/yi/").send().await;
        yi.assert_status_is_ok();
        let yi_html = yi.0.into_body().into_string().await.unwrap();
        assert!(yi_html.contains("<html lang=\"yi\" dir=\"rtl\">"));

        // About & Privacy pages render localized Fluent Markdown via markdawn
        let about = client.get("/nb/about/").send().await;
        about.assert_status_is_ok();
        let about_html = about.0.into_body().into_string().await.unwrap();
        assert!(about_html.contains("Nordisk"));

        let privacy = client.get("/en/privacy/").send().await;
        privacy.assert_status_is_ok();
        let priv_html = privacy.0.into_body().into_string().await.unwrap();
        assert!(priv_html.contains("Plausible"));

        // Category redirect voices -> text-to-speech & real category page
        let voices = client.get("/en/category/voices/").send().await;
        voices.assert_status(StatusCode::MOVED_PERMANENTLY);
        voices.assert_header(header::LOCATION, "/en/category/text-to-speech/");

        let dicts = client.get("/en/category/dictionaries/").send().await;
        dicts.assert_status_is_ok();
        let dicts_html = dicts.0.into_body().into_string().await.unwrap();
        assert!(dicts_html.contains("search-page-results"));

        // Language page
        let se_lang = client.get("/en/language/se/").send().await;
        se_lang.assert_status_is_ok();
        let se_html = se_lang.0.into_body().into_string().await.unwrap();
        assert!(se_html.contains("tag-category"));

        // Resource page
        let dm = client.get("/en/resource/divvun-manager/").send().await;
        dm.assert_status_is_ok();
        let dm_html = dm.0.into_body().into_string().await.unwrap();
        assert!(dm_html.contains("Divvun Manager"));
        assert!(dm_html.contains("downloads"));

        // Doc page with markdawn TOC + ntreesitter syntax highlighting
        let doc = client.get("/en/doc/website/").send().await;
        doc.assert_status_is_ok();
        let doc_html = doc.0.into_body().into_string().await.unwrap();
        assert!(doc_html.contains("class=\"toc\""));
        assert!(doc_html.contains("<a-"));

        // Blog post page
        let post = client
            .get("/en/post/datamaskiner-snakker-lulesamisk/")
            .send()
            .await;
        post.assert_status_is_ok();
        let post_html = post.0.into_body().into_string().await.unwrap();
        assert!(post_html.contains("lulesamisk"));
        assert!(post_html.contains("<figure>"));

        // Search API + Search page
        let api = client.get("/api/search?q=divvun&lang=en").send().await;
        api.assert_status_is_ok();
        let api_json = api.0.into_body().into_string().await.unwrap();
        assert!(api_json.contains("divvun-manager"));

        let search_page = client.get("/en/search/?q=divvun").send().await;
        search_page.assert_status_is_ok();
        let sp_html = search_page.0.into_body().into_string().await.unwrap();
        assert!(sp_html.contains("divvun-manager"));

        // 404 wrapped in layout + app shell
        let nf = client.get("/en/resource/no-such-tool/").send().await;
        nf.assert_status(StatusCode::NOT_FOUND);
        let nf_html = nf.0.into_body().into_string().await.unwrap();
        assert!(nf_html.contains("error-code"));
        assert!(nf_html.contains("404"));
        assert!(nf_html.contains("class=\"wrapper\""));
    }
}
