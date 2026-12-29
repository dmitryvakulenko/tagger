use crate::model::{ImageWithTag, TaggedImages};
use egui::{Checkbox, Modifiers, ScrollArea, Ui};
use std::collections::BTreeSet;

#[derive(Default)]
pub struct Selection {
    indices: BTreeSet<usize>,
    anchor: Option<usize>,
}

impl Selection {
    pub fn contains(&self, idx: usize) -> bool {
        self.indices.contains(&idx)
    }

    pub fn click(&mut self, idx: usize, modifiers: Modifiers) {
        let additive = modifiers.command || modifiers.ctrl;
        if !additive {
            self.indices.clear();
        }
        if modifiers.shift
            && let Some(start) = self.anchor
        {
            self.indices.extend(start.min(idx)..=start.max(idx));
        } else {
            if !self.indices.insert(idx) {
                self.indices.remove(&idx);
            }
            self.anchor = Some(idx);
        }
    }

    fn set_tag(&self, files: &mut [ImageWithTag], id: usize, checked: bool) {
        for &idx in &self.indices {
            let tags = &mut files[idx].tags;
            if !checked {
                tags.retain(|&tag| tag != id);
            } else if !tags.contains(&id) {
                tags.push(id);
            }
        }
    }

    pub fn panel(&mut self, ui: &mut Ui, images: &mut TaggedImages) {
        ui.heading("Tags");
        ui.horizontal(|ui| {
            ui.label(format!("{} selected", self.indices.len()));
            if !self.indices.is_empty() && ui.small_button("Clear").clicked() {
                *self = Self::default();
            }
        });
        if self.indices.is_empty() {
            ui.weak("Click an image to select it. Ctrl/Cmd adds or removes images. Shift selects a range.");
        }
        ui.separator();
        if images.tags.iter().len() == 0 {
            ui.weak("Add tags in the Tags editor.");
            return;
        }
        let mut counts = std::collections::HashMap::<usize, usize>::new();
        for &idx in &self.indices {
            for &id in &images.files[idx].tags {
                *counts.entry(id).or_default() += 1;
            }
        }
        ScrollArea::vertical().show(ui, |ui| {
            for tag in images.tags.iter() {
                let count = counts.get(&tag.id).copied().unwrap_or_default();
                let mut checked = count > 0 && count == self.indices.len();
                let mixed = count > 0 && !checked;
                ui.horizontal(|ui| {
                    let (dot, _) =
                        ui.allocate_exact_size(egui::vec2(10., 10.), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 4., crate::tag_badges::color(tag.id));
                    let checkbox = Checkbox::new(&mut checked, &tag.name).indeterminate(mixed);
                    if ui.add_enabled(!self.indices.is_empty(), checkbox).changed() {
                        self.set_tag(&mut images.files, tag.id, checked);
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_toggle_and_range() {
        let mut selection = Selection::default();
        selection.click(1, Modifiers::NONE);
        selection.click(4, Modifiers::CTRL);
        assert_eq!(selection.indices, BTreeSet::from([1, 4]));
        selection.click(1, Modifiers::COMMAND);
        assert_eq!(selection.indices, BTreeSet::from([4]));
        selection.click(4, Modifiers::NONE);
        selection.click(2, Modifiers::SHIFT);
        assert_eq!(selection.indices, BTreeSet::from([2, 3, 4]));
    }

    #[test]
    fn group_tags_round_trip_by_filename() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["один.jpg", "two.jpg", "three.jpg"] {
            std::fs::write(dir.path().join(name), []).unwrap();
        }
        std::fs::write(
            dir.path().join(".tags.json"),
            r#"{"tags":[{"id":7,"name":"Sky"}],"next_id":8}"#,
        )
        .unwrap();
        let mut project = TaggedImages::new(dir.path()).unwrap();
        let mut selection = Selection::default();
        selection.click(0, Modifiers::NONE);
        selection.set_tag(&mut project.files, 7, true);
        selection.click(1, Modifiers::CTRL);
        selection.set_tag(&mut project.files, 7, true);
        assert_eq!(project.files[0].tags, [7]);
        assert_eq!(project.files[1].tags, [7]);
        assert!(project.files[2].tags.is_empty());
        selection.set_tag(&mut project.files, 7, false);
        assert!(project.files.iter().all(|f| f.tags.is_empty()));
        selection.click(0, Modifiers::NONE);
        selection.set_tag(&mut project.files, 7, true);
        let tagged = project.files[0].path.clone();
        project.files.reverse();
        project.save().unwrap();
        let mut reopened = TaggedImages::new(dir.path()).unwrap();
        for file in &reopened.files {
            assert_eq!(file.tags.contains(&7), file.path == tagged);
        }
        reopened.remove_tag(7);
        assert!(reopened.files.iter().all(|f| f.tags.is_empty()));
    }
}
