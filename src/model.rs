use anyhow::Context;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::slice::{Iter, IterMut};

const CATALOG_FILE_NAME: &str = ".tags.json";

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Tag {
    pub id: usize,
    pub name: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct TagsList {
    #[serde(default)]
    next_id: usize,
    #[serde(rename = "tags")]
    list: Vec<Tag>,
}

impl TagsList {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            list: Vec::new(),
        }
    }

    pub fn add(&mut self, name: &str) {
        self.list.push(Tag {
            id: self.next_id,
            name: name.to_string(),
        });

        self.next_id += 1;
    }

    pub fn remove(&mut self, id: usize) {
        let mut idx = None;
        for (i, t) in self.iter().enumerate() {
            if t.id == id {
                idx = Some(i);
                break;
            }
        }

        if let Some(i) = idx {
            self.list.remove(i);
        }
    }

    pub fn get_str_tags(&self, ids: &[usize]) -> String {
        let mut result: Vec<&str> = Vec::with_capacity(ids.len());
        for v in self.iter() {
            if ids.contains(&v.id) {
                result.push(v.name.as_str());
            }
        }

        result.join(",")
    }

    pub fn iter(&self) -> Iter<'_, Tag> {
        self.list.iter()
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, Tag> {
        self.list.iter_mut()
    }
}

pub struct ImageWithTag {
    pub path: PathBuf,
    pub tags: Vec<usize>,
}

impl ImageWithTag {
    pub fn new<P: AsRef<Path>>(path: P, tags: Vec<usize>) -> Self {
        Self {
            path: path.as_ref().into(),
            tags,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Catalog<T> {
    #[serde(flatten)]
    tags: T,
    #[serde(default)]
    images: BTreeMap<String, Vec<usize>>,
}

pub struct TaggedImages {
    catalog_file: PathBuf,
    pub files: Vec<ImageWithTag>,
    pub tags: TagsList,
}

impl TaggedImages {
    pub fn new<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let mut full_path: PathBuf = path.as_ref().into();
        full_path.push(CATALOG_FILE_NAME);
        let mut images = Self::read_directory(path)?;
        let mut catalog = Self::read_catalog(&full_path)
            .with_context(|| format!("Cannot load {}", full_path.display()))?;
        for image in &mut images {
            if let Some(name) = image.path.file_name().and_then(|n| n.to_str())
                && let Some(ids) = catalog.images.remove(name)
            {
                image.tags = ids;
            }
        }
        Ok(Self {
            catalog_file: full_path,
            files: images,
            tags: catalog.tags,
        })
    }

    pub fn remove_tag(&mut self, id: usize) {
        self.tags.remove(id);
        for image in &mut self.files {
            image.tags.retain(|&tag| tag != id);
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let directory = self
            .catalog_file
            .parent()
            .context("Missing project directory")?;
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        let mut images = BTreeMap::new();
        for image in &self.files {
            if !image.tags.is_empty() {
                let name = image
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .with_context(|| format!("Invalid UTF-8 filename: {:?}", image.path))?;
                images.insert(name.to_owned(), image.tags.clone());
            }
        }
        serde_json::to_writer_pretty(
            &mut file,
            &Catalog {
                tags: &self.tags,
                images,
            },
        )?;
        file.persist(&self.catalog_file)?;
        Ok(())
    }

    fn read_catalog(path: &Path) -> anyhow::Result<Catalog<TagsList>> {
        if !path.try_exists()? {
            return Ok(Catalog {
                tags: TagsList::new(),
                images: BTreeMap::new(),
            });
        }
        let mut catalog: Catalog<TagsList> = serde_json::from_slice(&fs::read(path)?)?;
        let tags = &mut catalog.tags;
        let mut ids = HashSet::new();
        for tag in &tags.list {
            anyhow::ensure!(ids.insert(tag.id), "Duplicate tag ID {}", tag.id);
            tags.next_id = tags
                .next_id
                .max(tag.id.checked_add(1).context("Invalid tag ID")?);
        }
        tags.next_id = tags.next_id.max(1);
        for assigned in catalog.images.values_mut() {
            assigned.retain(|id| ids.contains(id));
            assigned.sort_unstable();
            assigned.dedup();
        }
        Ok(catalog)
    }

    fn read_directory<P: AsRef<Path>>(directory: P) -> anyhow::Result<Vec<ImageWithTag>> {
        let dir = directory.as_ref();
        let mut res = Vec::with_capacity(100);
        for e in fs::read_dir(dir).context("reading files in directory")? {
            let file = e?;

            if !file.file_type()?.is_file() {
                continue;
            }

            let path = file.path();
            let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
                continue;
            };

            if !["jpg", "jpeg", "png"]
                .iter()
                .any(|suffix| ext.eq_ignore_ascii_case(suffix))
            {
                continue;
            }

            res.push(ImageWithTag::new(file.path(), vec![]));
        }

        Ok(res)
    }
}
