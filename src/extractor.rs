//! Plugin system — custom extractors for pulling structured data from pages.
//!
//! Extractors run JavaScript in the browser context and return JSON results.
//! They can be built-in presets or user-defined scripts loaded from config.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// Result of running an extractor on a page.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractResult {
    /// Name of the extractor that produced this result.
    pub extractor: String,
    /// The URL the extractor ran on.
    pub url: String,
    /// Extracted data as JSON.
    pub data: serde_json::Value,
}

/// Trait for custom extractors.
///
/// Implementors provide a JavaScript expression that runs in the page context
/// and returns a JSON-serializable value.
#[async_trait]
pub trait Extractor: Send + Sync {
    /// Unique name for this extractor (used in config and MCP calls).
    fn name(&self) -> &str;

    /// Human-readable description.
    fn description(&self) -> &str;

    /// JavaScript expression to evaluate in the page.
    /// Must return a JSON-serializable value.
    fn script(&self) -> &str;

    /// Optional: filter results by URL pattern (glob-like, e.g. "*.github.com/*").
    /// Return None to run on all pages.
    fn url_pattern(&self) -> Option<&str> {
        None
    }
}

/// A built-in extractor preset.
pub struct BuiltinExtractor {
    name: &'static str,
    description: &'static str,
    script: &'static str,
    url_pattern: Option<&'static str>,
}

impl BuiltinExtractor {
    fn new(name: &'static str, description: &'static str, script: &'static str) -> Self {
        Self {
            name,
            description,
            script,
            url_pattern: None,
        }
    }

    #[allow(dead_code)]
    fn with_pattern(
        name: &'static str,
        description: &'static str,
        script: &'static str,
        url_pattern: &'static str,
    ) -> Self {
        Self {
            name,
            description,
            script,
            url_pattern: Some(url_pattern),
        }
    }
}

#[async_trait]
impl Extractor for BuiltinExtractor {
    fn name(&self) -> &str {
        self.name
    }
    fn description(&self) -> &str {
        self.description
    }
    fn script(&self) -> &str {
        self.script
    }
    fn url_pattern(&self) -> Option<&str> {
        self.url_pattern
    }
}

/// A user-defined extractor loaded from config.
pub struct CustomExtractor {
    name: String,
    description: String,
    script: String,
    url_pattern: Option<String>,
}

#[async_trait]
impl Extractor for CustomExtractor {
    fn name(&self) -> &str {
        &self.name
    }
    fn description(&self) -> &str {
        &self.description
    }
    fn script(&self) -> &str {
        &self.script
    }
    fn url_pattern(&self) -> Option<&str> {
        self.url_pattern.as_deref()
    }
}

/// Registry of available extractors.
pub struct ExtractorRegistry {
    extractors: HashMap<String, Arc<dyn Extractor>>,
    /// Names of extractors that shipped with the binary and are therefore
    /// trusted. Tracked by provenance, not by name lookup, so a custom
    /// extractor cannot shadow a built-in name and slip past the policy gate.
    trusted: std::collections::HashSet<String>,
}

impl ExtractorRegistry {
    /// Create a new registry with built-in extractors pre-loaded.
    pub fn new() -> Self {
        let mut registry = Self {
            extractors: HashMap::new(),
            trusted: std::collections::HashSet::new(),
        };
        registry.register_builtins();
        registry
    }

    /// Create a new registry with built-in + custom extractors.
    pub fn with_custom(custom_defs: &[ExtractorDef]) -> Self {
        let mut registry = Self::new();
        registry.load_custom(custom_defs);
        registry
    }

    /// Register a trusted (built-in) extractor.
    ///
    /// Marks the extractor as trusted by provenance. Built-in extractors ship
    /// with the binary and are allowed to run without the `allow_evaluate_js`
    /// policy gate.
    pub fn register(&mut self, extractor: Arc<dyn Extractor>) {
        tracing::debug!("registered extractor: {}", extractor.name());
        let name = extractor.name().to_string();
        self.trusted.insert(name.clone());
        self.extractors.insert(name, extractor);
    }

    /// Register a custom (untrusted) extractor from config.
    ///
    /// Custom extractors are never trusted, even if they reuse a built-in name:
    /// the name is removed from the trusted set so a custom `links` cannot slip
    /// past the `allow_evaluate_js` policy gate by shadowing the built-in.
    pub fn register_custom(&mut self, extractor: Arc<dyn Extractor>) {
        let name = extractor.name().to_string();
        tracing::debug!("registered custom extractor: {}", name);
        // A custom extractor with a built-in name shadows it and becomes untrusted.
        self.trusted.remove(&name);
        self.extractors.insert(name, extractor);
    }

    /// Get an extractor by name.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Extractor>> {
        self.extractors.get(name).cloned()
    }

    /// List all registered extractor names and descriptions.
    pub fn list(&self) -> Vec<ExtractorInfo> {
        let mut infos: Vec<ExtractorInfo> = self
            .extractors
            .values()
            .map(|e| ExtractorInfo {
                name: e.name().to_string(),
                description: e.description().to_string(),
                url_pattern: e.url_pattern().map(|s| s.to_string()),
                builtin: self.trusted.contains(e.name()),
            })
            .collect();
        infos.sort_by(|a, b| a.name.cmp(&b.name));
        infos
    }

    /// Check if a URL matches an extractor's pattern.
    pub fn url_matches(&self, extractor_name: &str, url: &str) -> bool {
        if let Some(ext) = self.extractors.get(extractor_name) {
            match ext.url_pattern() {
                Some(pattern) => glob_match(pattern, url),
                None => true,
            }
        } else {
            false
        }
    }

    /// Whether an extractor is a trusted built-in preset.
    ///
    /// Trusted by provenance (registered via `register`), not by name lookup.
    /// A custom extractor that shadows a built-in name is NOT trusted, so it
    /// cannot bypass the `allow_evaluate_js` policy gate.
    pub fn is_builtin(&self, extractor_name: &str) -> bool {
        self.trusted.contains(extractor_name)
    }

    /// Load custom extractors from config definitions.
    pub fn load_custom(&mut self, defs: &[ExtractorDef]) {
        for def in defs {
            let ext = CustomExtractor {
                name: def.name.clone(),
                description: def.description.clone(),
                script: def.script.clone(),
                url_pattern: if def.url_pattern.is_empty() {
                    None
                } else {
                    Some(def.url_pattern.clone())
                },
            };
            tracing::info!("loaded custom extractor: {}", ext.name);
            self.register_custom(Arc::new(ext));
        }
    }

    fn register_builtins(&mut self) {
        // Links extractor
        self.register(Arc::new(BuiltinExtractor::new(
            "links",
            "Extract all links with href, text, and rel attributes",
            r#"(() => {
                const links = [];
                document.querySelectorAll('a[href]').forEach(a => {
                    links.push({
                        href: a.href,
                        text: (a.textContent || '').trim().slice(0, 200),
                        rel: a.rel || '',
                        target: a.target || ''
                    });
                });
                return links;
            })()"#,
        )));

        // Forms extractor
        self.register(Arc::new(BuiltinExtractor::new(
            "forms",
            "Extract all forms with their input fields",
            r#"(() => {
                const forms = [];
                document.querySelectorAll('form').forEach(form => {
                    const fields = [];
                    form.querySelectorAll('input, textarea, select').forEach(el => {
                        fields.push({
                            tag: el.tagName.toLowerCase(),
                            type: el.type || '',
                            name: el.name || '',
                            id: el.id || '',
                            placeholder: el.placeholder || '',
                            required: el.required || false,
                            value: el.value || ''
                        });
                    });
                    forms.push({
                        action: form.action || '',
                        method: form.method || 'get',
                        id: form.id || '',
                        fields
                    });
                });
                return forms;
            })()"#,
        )));

        // Tables extractor
        self.register(Arc::new(BuiltinExtractor::new(
            "tables",
            "Extract all tables as arrays of rows",
            r#"(() => {
                const tables = [];
                document.querySelectorAll('table').forEach(table => {
                    const rows = [];
                    table.querySelectorAll('tr').forEach(tr => {
                        const cells = [];
                        tr.querySelectorAll('th, td').forEach(cell => {
                            cells.push((cell.textContent || '').trim().slice(0, 500));
                        });
                        if (cells.length > 0) rows.push(cells);
                    });
                    if (rows.length > 0) {
                        tables.push({
                            caption: table.caption ? table.caption.textContent.trim() : '',
                            rows
                        });
                    }
                });
                return tables;
            })()"#,
        )));

        // Meta extractor
        self.register(Arc::new(BuiltinExtractor::new(
            "meta",
            "Extract page metadata (title, description, OpenGraph, etc.)",
            r#"(() => {
                const meta = {
                    title: document.title || '',
                    description: '',
                    canonical: '',
                    lang: document.documentElement.lang || '',
                    og: {}
                };
                document.querySelectorAll('meta[name="description"]').forEach(el => {
                    meta.description = el.content || '';
                });
                document.querySelectorAll('link[rel="canonical"]').forEach(el => {
                    meta.canonical = el.href || '';
                });
                document.querySelectorAll('meta[property^="og:"]').forEach(el => {
                    const prop = el.getAttribute('property') || '';
                    meta.og[prop] = el.content || '';
                });
                return meta;
            })()"#,
        )));

        // Headings extractor
        self.register(Arc::new(BuiltinExtractor::new(
            "headings",
            "Extract all headings (h1-h6) with their text and level",
            r#"(() => {
                const headings = [];
                document.querySelectorAll('h1, h2, h3, h4, h5, h6').forEach(el => {
                    headings.push({
                        level: parseInt(el.tagName[1]),
                        text: (el.textContent || '').trim().slice(0, 300),
                        id: el.id || ''
                    });
                });
                return headings;
            })()"#,
        )));

        // Images extractor
        self.register(Arc::new(BuiltinExtractor::new(
            "images",
            "Extract all images with src, alt, and dimensions",
            r#"(() => {
                const images = [];
                document.querySelectorAll('img').forEach(img => {
                    images.push({
                        src: img.src || '',
                        alt: img.alt || '',
                        width: img.naturalWidth || img.width || 0,
                        height: img.naturalHeight || img.height || 0,
                        loading: img.loading || ''
                    });
                });
                return images;
            })()"#,
        )));

        // Scripts extractor (for security analysis)
        self.register(Arc::new(BuiltinExtractor::new(
            "scripts",
            "Extract all script sources and inline script counts",
            r#"(() => {
                const scripts = [];
                document.querySelectorAll('script[src]').forEach(s => {
                    scripts.push({ src: s.src, inline: false });
                });
                const inline = document.querySelectorAll('script:not([src])').length;
                return { external: scripts, inline_count: inline };
            })()"#,
        )));
    }
}

impl Default for ExtractorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Info about a registered extractor (for listing).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractorInfo {
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_pattern: Option<String>,
    pub builtin: bool,
}

/// Config definition for a custom extractor (from TOML).
#[derive(Debug, Clone, Deserialize)]
pub struct ExtractorDef {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub script: String,
    #[serde(default)]
    pub url_pattern: String,
}

/// Simple glob matching for URL patterns.
/// Supports `*` as wildcard (matches any sequence of characters).
fn glob_match(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();

    if parts.len() == 1 {
        return pattern == text;
    }

    // If pattern starts with *, skip prefix check
    let mut pos = 0;
    if !parts[0].is_empty() {
        if !text.starts_with(parts[0]) {
            return false;
        }
        pos = parts[0].len();
    }

    // If pattern ends with *, skip suffix check
    let last = parts.len() - 1;
    if !parts[last].is_empty() {
        if !text.ends_with(parts[last]) {
            return false;
        }
        // For middle matching, limit the search range
        let suffix_len = parts[last].len();
        let search_end = text.len().saturating_sub(suffix_len);

        // Check middle parts exist in order within the searchable range
        for &part in &parts[1..last] {
            if let Some(found) = text[pos..search_end].find(part) {
                pos += found + part.len();
            } else {
                return false;
            }
        }
    } else {
        // Pattern ends with *, just check middle parts
        for &part in &parts[1..last] {
            if let Some(found) = text[pos..].find(part) {
                pos += found + part.len();
            } else {
                return false;
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glob_match() {
        assert!(glob_match("*", "anything"));
        assert!(glob_match("*github.com*", "https://github.com/user/repo"));
        assert!(glob_match("*example.com*", "sub.example.com"));
        assert!(glob_match("exact", "exact"));
        assert!(!glob_match("exact", "not-exact"));
        assert!(glob_match(
            "https://*example.com*",
            "https://api.example.com/v1/users"
        ));
        assert!(glob_match("*shop.com*", "https://store.shop.com/item/123"));
    }

    #[test]
    fn test_registry_has_builtins() {
        let registry = ExtractorRegistry::new();
        let list = registry.list();
        assert!(list.len() >= 7);
        assert!(list.iter().any(|e| e.name == "links"));
        assert!(list.iter().any(|e| e.name == "forms"));
        assert!(list.iter().any(|e| e.name == "tables"));
        assert!(list.iter().any(|e| e.name == "meta"));
        assert!(list.iter().any(|e| e.name == "headings"));
        assert!(list.iter().any(|e| e.name == "images"));
        assert!(list.iter().any(|e| e.name == "scripts"));
    }

    #[test]
    fn test_custom_extractor() {
        let mut registry = ExtractorRegistry::new();
        registry.load_custom(&[ExtractorDef {
            name: "prices".into(),
            description: "Extract product prices".into(),
            script: "document.querySelectorAll('.price')".into(),
            url_pattern: "*.shop.com/*".into(),
        }]);

        assert!(registry.get("prices").is_some());
        assert!(registry.url_matches("prices", "https://store.shop.com/item/123"));
        assert!(!registry.url_matches("prices", "https://other.com/page"));
    }
}
