use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{Error as IoError, ErrorKind, Read},
};

use zip::ZipArchive;

use crate::extractor::child_text;

#[derive(Debug, Clone)]
pub struct ManifestItem {
    pub id: String,
    pub href: String,
    pub media_type: String,
}

#[derive(Debug, Clone)]
pub struct EpubBook {
    pub title: Option<String>,
    pub author: Option<String>,
    pub language: Option<String>,
    pub manifest: Vec<ManifestItem>,
    pub spine: Vec<ManifestItem>,
}

pub fn find_package(archive: &mut ZipArchive<File>) -> Result<String, Box<dyn Error>> {
    let mut file = archive.by_name("META-INF/container.xml")?;

    let mut xml = String::new();
    file.read_to_string(&mut xml)?;
    drop(file);

    let document = roxmltree::Document::parse(&xml)?;

    let rootfile = document
        .descendants()
        .find(|node| {
            node.is_element()
                && node.tag_name().name() == "rootfile"
                && node.attribute("media-type") == Some("application/oebps-package+xml")
        })
        .ok_or_else(|| IoError::new(ErrorKind::NotFound, "Package document not found"))?;

    let path = rootfile
        .attribute("full-path")
        .ok_or_else(|| IoError::new(ErrorKind::InvalidData, "Missing rootfile full-path"))?;

    Ok(path.to_string())
}

pub fn parse_package(
    archive: &mut ZipArchive<File>,
    package_path: &str,
) -> Result<EpubBook, Box<dyn Error>> {
    let mut file = archive.by_name(package_path)?;

    let mut xml = String::new();
    file.read_to_string(&mut xml)?;
    drop(file);

    let document = roxmltree::Document::parse(&xml)?;
    let package = document.root_element();

    let metadata = package
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "metadata")
        .ok_or_else(|| IoError::new(ErrorKind::InvalidData, "Missing metadata"))?;

    let manifest_node = package
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "manifest")
        .ok_or_else(|| IoError::new(ErrorKind::InvalidData, "Missing manifest"))?;

    let spine_node = package
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "spine")
        .ok_or_else(|| IoError::new(ErrorKind::InvalidData, "Missing spine"))?;

    let title = child_text(metadata, "title");
    let author = child_text(metadata, "creator");
    let language = child_text(metadata, "language");

    let mut manifest = Vec::new();

    for item in manifest_node
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "item")
    {
        let id = item.attribute("id").unwrap_or_default();
        let href = item.attribute("href").unwrap_or_default();
        let media_type = item.attribute("media-type").unwrap_or_default();

        if id.is_empty() || href.is_empty() {
            continue;
        }

        manifest.push(ManifestItem {
            id: id.to_string(),
            href: href.to_string(),
            media_type: media_type.to_string(),
        });
    }

    let manifest_map: HashMap<String, ManifestItem> = manifest
        .iter()
        .map(|item| (item.id.clone(), item.clone()))
        .collect();

    let mut spine = Vec::new();

    for itemref in spine_node
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "itemref")
    {
        let Some(idref) = itemref.attribute("idref") else {
            continue;
        };

        if let Some(item) = manifest_map.get(idref) {
            spine.push(item.clone());
        }
    }

    Ok(EpubBook {
        title,
        author,
        language,
        manifest,
        spine,
    })
}
