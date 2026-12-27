use anyhow::Context;
use log::debug;
use std::fs;
use std::path::{Path, PathBuf};

const CATALOG_FILE_NAME: &str = ".tags";

pub struct Tag {
    pub id: usize,
    pub name: String,
}

pub struct TagsList {
    next_id: usize,
    list: Vec<Tag>,
}

impl TagsList {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            list: Vec::new(),
        }
    }

    pub fn get_name_by_id(&self, id: usize) -> &str {
        &self.list[id].name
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
                break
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

    pub fn iter(&self) -> TagsListIterator<'_> {
        TagsListIterator {
            list: &self.list,
            cur_idx: 0,
        }
    }
}

pub struct TagsListIterator<'a> {
    list: &'a Vec<Tag>,
    cur_idx: usize,
}

impl<'a> Iterator for TagsListIterator<'a> {
    type Item = &'a Tag;

    fn next(&mut self) -> Option<Self::Item> {
        let res = self.list.get(self.cur_idx);
        self.cur_idx += 1;

        res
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

pub struct TaggedImages {
    catalog_file: PathBuf,
    pub files: Vec<ImageWithTag>,
    pub tags: TagsList,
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

    pub fn get_image(&self, idx: usize) -> Option<&ImageWithTag> {
        self.files.get(idx)
    }

    pub fn update_tags(&mut self, idx: usize, new_tags: &str) -> anyhow::Result<()> {
        debug!("Updating tags for image {}", idx);
        Ok(())
    }

    // pub fn get_image_mut(&mut self, idx: usize) -> Option<&mut ImageWithTag> {
    //     self.files.get_mut(idx)
    // }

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
                    // let cur_tags: TagsList = line.split(',').map(|t| (t.to_string(), ())).collect();
                    // tags.extend(cur_tags);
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

            res.push(ImageWithTag::new(file.path(), vec![]));
        }

        Ok(res)
    }

    pub fn get_image_and_tags(&self, idx: usize) -> (&ImageWithTag, &TagsList) {
        (self.files.get(idx).unwrap(), &self.tags)
    }
}
