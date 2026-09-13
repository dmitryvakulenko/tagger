use anyhow::Context;
use image::{DynamicImage, ImageReader};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

type TagIdx = usize;
type TagsList = HashMap<String, ()>;

const CATALOG_FILE_NAME: &str = ".tags";

pub struct ImageWithTag {
    pub image: DynamicImage,
    pub name: String,
    tags: Vec<TagIdx>,
}

pub struct TaggedImages {
    catalog_file: PathBuf,
    pub files: Vec<ImageWithTag>,
    tags: TagsList,
}

impl TaggedImages {
    pub fn new<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let mut full_path: PathBuf = path.as_ref().into();
        full_path.push(CATALOG_FILE_NAME);
        let images = Self::read_directory(path)?;
        Ok(Self {
            catalog_file: full_path,
            files: images,
            tags: TagsList::new(),
        })
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    // fn load(&mut self) -> anyhow::Result<()> {
    //     if !fs::exists(&self.catalog_file)? {
    //         return Ok(());
    //     }
    // }

    fn read_catalog(catalog_file: &PathBuf) -> anyhow::Result<TagsList> {
        let content = fs::read_to_string(&catalog_file)?;
        let mut tags = TagsList::new();
        for l in content.lines() {
            for (idx, line) in l.splitn(2, ':').enumerate() {
                if idx == 0 {
                } else {
                    let cur_tags: TagsList = line.split(',').map(|t| (t.to_string(), ())).collect();
                    tags.extend(cur_tags);
                }
            }
        }

        Ok(tags)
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

            if !ext.eq_ignore_ascii_case("jpg") && !ext.eq_ignore_ascii_case("jpeg") {
                continue;
            }

            res.push(ImageWithTag {
                image: ImageReader::open(path)?.decode()?,
                name: file.file_name().into_string().unwrap(),
                tags: vec![],
            })
        }

        Ok(res)
    }
}
