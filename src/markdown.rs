use std::fs;
use std::path::Path;

use frosh::{MarkdownOptions, ParsedMarkdown, TocEntry, parse_markdown, render_markdown_html};
use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use crate::i18n::project_root;
use crate::types::SimplePost;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DocFrontmatter {
    #[serde(default)]
    pub id: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub date: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct PostFrontmatter {
    #[serde(default)]
    pub title: String,
    pub author: Option<String>,
    #[serde(default)]
    pub date: String,
    pub category: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ParsedDoc {
    pub frontmatter: DocFrontmatter,
    pub content: String,
    pub html: String,
    pub toc: Vec<TocEntry>,
}

#[derive(Clone, Debug)]
pub struct ParsedPost {
    pub slug: String,
    pub frontmatter: PostFrontmatter,
    pub content: String,
    pub html: String,
}

fn preprocess_mdx_embeds(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(open) = rest.find("{<") {
        let after_brace = &rest[open + 1..];
        let is_embed = ["<figure", "<img", "<video", "<audio"]
            .iter()
            .any(|prefix| after_brace.starts_with(prefix));
        if is_embed && let Some(close) = after_brace.find('}') {
            out.push_str(&rest[..open]);
            out.push_str(&after_brace[..close]);
            rest = &after_brace[close + 1..];
            continue;
        }
        out.push_str(&rest[..open + 2]);
        rest = &rest[open + 2..];
    }
    out.push_str(rest);
    out
}

fn doc_markdown_options() -> MarkdownOptions {
    MarkdownOptions {
        allow_raw_html: true,
        highlight: true,
        heading_ids: true,
        ..MarkdownOptions::default()
    }
}

pub fn render_snippet_html(md: &str) -> String {
    let opts = MarkdownOptions {
        highlight: false,
        heading_ids: false,
        allow_raw_html: false,
        ..MarkdownOptions::default()
    };
    render_markdown_html(md, &opts).unwrap_or_else(|_| md.to_owned())
}

fn load_doc_file(path: &Path) -> Option<ParsedDoc> {
    let raw = fs::read_to_string(path).ok()?;
    let preprocessed = preprocess_mdx_embeds(&raw);
    let parsed: ParsedMarkdown<DocFrontmatter> =
        parse_markdown(&preprocessed, &doc_markdown_options()).ok()?;
    Some(ParsedDoc {
        frontmatter: parsed.frontmatter,
        content: parsed.body,
        html: parsed.html,
        toc: parsed.toc,
    })
}

pub fn load_doc(slug: &str) -> Option<ParsedDoc> {
    let clean = slug.trim_matches('/');
    if clean.is_empty() || clean.contains("..") {
        return None;
    }
    let doc_dir = project_root().join("content/doc");

    let index_path = doc_dir.join(clean).join("index.mdx");
    if let Some(doc) = load_doc_file(&index_path) {
        return Some(doc);
    }

    let direct_path = doc_dir.join(format!("{clean}.mdx"));
    if let Some(doc) = load_doc_file(&direct_path) {
        return Some(doc);
    }

    None
}

fn parse_post_dir_name(name: &str) -> (String, String) {
    if name.len() > 11
        && name.as_bytes()[4] == b'-'
        && name.as_bytes()[7] == b'-'
        && name.as_bytes()[10] == b'_'
    {
        (name[..10].to_owned(), name[11..].to_owned())
    } else {
        (String::new(), name.to_owned())
    }
}

pub fn load_post(slug: &str) -> Option<ParsedPost> {
    let clean = slug.trim_matches('/');
    if clean.is_empty() || clean.contains("..") {
        return None;
    }
    let post_dir = project_root().join("content/post");
    let entries = fs::read_dir(&post_dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let dir_name = entry.file_name().to_string_lossy().into_owned();
        let (_, dir_slug) = parse_post_dir_name(&dir_name);
        let dir_slug_nfc: String = dir_slug.nfc().collect();
        let clean_nfc: String = clean.nfc().collect();
        if dir_slug_nfc == clean_nfc {
            let raw = fs::read_to_string(path.join("index.mdx")).ok()?;
            let preprocessed = preprocess_mdx_embeds(&raw);
            let parsed: ParsedMarkdown<PostFrontmatter> =
                parse_markdown(&preprocessed, &doc_markdown_options()).ok()?;
            return Some(ParsedPost {
                slug: clean_nfc,
                frontmatter: parsed.frontmatter,
                content: parsed.body,
                html: parsed.html,
            });
        }
    }
    None
}

pub fn get_recent_posts(lang: &str, limit: usize) -> Vec<SimplePost> {
    let post_dir = project_root().join("content/post");
    let Ok(entries) = fs::read_dir(&post_dir) else {
        return Vec::new();
    };
    let mut slugs: Vec<(String, String)> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            parse_post_dir_name(&name)
        })
        .collect();
    slugs.sort_by(|a, b| b.0.cmp(&a.0));

    let mut out = Vec::new();
    for (_, slug) in slugs.into_iter().take(limit) {
        if let Some(post) = load_post(&slug) {
            let excerpt: String = post.content.chars().take(150).collect();
            out.push(SimplePost {
                id: post.slug.clone(),
                date: post.frontmatter.date,
                tag: post
                    .frontmatter
                    .category
                    .unwrap_or_else(|| "news".to_owned()),
                title: post.frontmatter.title,
                url: format!("/{lang}/post/{}/", post.slug),
                excerpt: Some(format!("{excerpt}...")),
            });
        }
    }
    out
}
