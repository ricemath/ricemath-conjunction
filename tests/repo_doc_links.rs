//! Repository tests of the README links. They read files outside the crate package, so
//! `include` in Cargo.toml leaves this file out of the package.

// Given the README, when its links are read, then each one is absolute in the repository or a `#` link to a heading of the page.
#[test]
fn readme_links_are_absolute_or_anchors() {
    let readme = include_str!("../README.md");
    let base = "https://github.com/ricemath/ricemath-conjunction/blob/main/";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for tail in readme.split("](").skip(1) {
        let target = tail.split(')').next().unwrap_or_default();
        if let Some(path) = target.strip_prefix(base) {
            let path = path.split('#').next().unwrap_or_default();
            assert!(root.join(path).exists(), "link target missing: {target}");
        } else if !target.starts_with("https://") {
            assert!(target.starts_with('#'), "relative link: {target}");
        }
    }
}

// Given README and all guides, when resolving Markdown links, then every target stays in the repository and exists.
#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        for tail in text.split("](").skip(1) {
            let (target, _) = tail.split_once(')').ok_or("unclosed Markdown link")?;
            let target = target.split('#').next().ok_or("missing link target")?;
            if target.starts_with("https://") {
                continue;
            }
            let resolved = page
                .parent()
                .ok_or("missing page directory")?
                .join(target)
                .canonicalize()?;
            assert!(
                resolved.starts_with(&root),
                "link outside repository: {target}"
            );
        }
    }
    Ok(())
}
