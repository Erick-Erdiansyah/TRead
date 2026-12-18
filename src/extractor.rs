use std::{
    error::Error, fs::File, io::Read, path::{Component, Path, PathBuf},
};

use scraper::{Html, Selector};
use zip::ZipArchive;

use crate::parser::ManifestItem;

pub fn resolve_path(package_path: &str, href: &str) -> String {
    let base = Path::new(package_path).parent().unwrap_or(Path::new(""));

    let mut result = PathBuf::new();

    for component in base.join(href).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            Component::Normal(part) => {
                result.push(part);
            }
            _ => {}
        }
    }

    result.to_string_lossy().replace('\\', "/")
}

pub fn extract_chapter(
    archive: &mut ZipArchive<File>,
    package_path: &str,
    chapter: &ManifestItem,
) -> Result<String, Box<dyn Error>> {
    let path = resolve_path(package_path, &chapter.href);

    let mut file = archive.by_name(&path)?;

    let mut content = String::new();
    file.read_to_string(&mut content)?;

    Ok(content)
}

pub fn child_text(node: roxmltree::Node, name: &str) -> Option<String> {
    node.children()
        .find(|child| child.is_element() && child.tag_name().name() == name)
        .and_then(|child| child.text())
        .map(|text| text.trim().to_string())
}

pub fn extract_text(xhtml: &str) -> String {
    let document = Html::parse_document(xhtml);

    let selector = Selector::parse("body p, body h1, body h2, body h3").unwrap();

    document
        .select(&selector)
        .map(|element| {
            element
                .text()
                .collect::<Vec<_>>()
                .join("")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}
