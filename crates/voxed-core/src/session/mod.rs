//! One open project and the folder it lives in: what the window or an agent works through.

mod checking;
mod loading;
mod looking;
mod parts;
mod summary;

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

pub use checking::{Check, CheckedPart, Loose, VOXEL_METRES};
pub use looking::{Look, PartFile};
pub use parts::{PartBrief, PartSummary, PartsBrief, PartsSummary};
pub use summary::{
    ClipSummary, ColorSummary, ModelSummary, PartPlace, PointPlace, ProjectSummary, ShapeEffect,
    ShapeSummary,
};

use crate::config::limits::MAX_PROJECT_BYTES;
use crate::document::{Clip, Point, Project};

use crate::editor::{Author, Editor};
use crate::error::{Error, Result};
use crate::export::{Choice, ExportedPart, VOX_EXTENSION, VoxModel, bundle};
use crate::files::{PROJECT_EXTENSION, Workspace, from_text, to_text};
use crate::operations::{Arrival, Operation, take_out};
use crate::posing::{Motion, Watched, motion};
use crate::render::{Picture, PictureRequest, picture, strip};
use loading::Library;

const PICTURE_EXTENSION: &str = ".png";

pub struct Session {
    /// `None` until a person has chosen a folder, by saving or opening something.
    workspace: Option<Workspace>,
    open: Option<Open>,
}

struct Open {
    editor: Editor,
    /// `None` until an untitled project is saved.
    path: Option<PathBuf>,
    /// The file as last read or written here, to notice when somebody else changes it.
    on_disk: Option<String>,
}

/// What an edit did.
#[derive(Clone, Debug, Serialize)]
pub struct Edited {
    /// The shapes it was about. Those that only went to another part are here when they now do
    /// nothing.
    pub shapes: Vec<ShapeEffect>,
    #[serde(skip_serializing_if = "is_zero")]
    pub moved_shapes: usize,
    /// Parts that came from other files.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub arrivals: Vec<Arrival>,
    /// Shapes that cannot be turned exactly, and are painted voxels now.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub became_voxels: Vec<String>,
    pub model: ModelSummary,
}

/// What undo or redo did.
#[derive(Clone, Debug, Serialize)]
pub struct Travelled {
    pub steps: Vec<String>,
    pub undo_left: usize,
    pub redo_left: usize,
    pub model: ModelSummary,
}

#[derive(Clone, Debug, Serialize)]
pub struct Written {
    pub file: PathBuf,
    /// Whether there was a file there before.
    pub replaced: bool,
}

/// A part that was saved in a file of its own.
#[derive(Clone, Debug, Serialize)]
pub struct SavedPart {
    #[serde(flatten)]
    pub written: Written,
    /// The parts in the file.
    pub parts: Vec<String>,
    /// Shapes that cannot be turned back exactly, and are painted voxels in the file.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub became_voxels: Vec<String>,
}

/// A picture, and the parts that were exchanged for it.
pub struct Captured {
    pub picture: Picture,
    pub arrivals: Vec<Arrival>,
}

/// What was exported. The numbers of a single model are here, and those of several in `parts`.
#[derive(Clone, Debug, Serialize)]
pub struct Exported {
    /// The file to load.
    #[serde(flatten)]
    pub written: Written,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub model: Option<VoxModel>,
    /// In the exported file's cells.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<Vec<Point>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<ExportedPart>,
    /// The other files that were written.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also_written: Vec<PathBuf>,
    /// Files from an earlier export under this name that this one did not replace. Nothing
    /// deletes them, and they no longer match.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub left_from_before: Vec<PathBuf>,
}

fn is_zero(count: &usize) -> bool {
    *count == 0
}

impl Session {
    pub fn new(folder: &Path) -> Result<Self> {
        Ok(Self {
            workspace: Some(Workspace::open(folder)?),
            open: None,
        })
    }

    /// An untitled project that is in no folder yet, so nothing can be read or written.
    pub fn without_folder() -> Result<Self> {
        let mut session = Self {
            workspace: None,
            open: None,
        };
        session.create_untitled(true)?;
        Ok(session)
    }

    pub fn folder(&self) -> Option<&Path> {
        self.workspace.as_ref().map(Workspace::root)
    }

    /// Start an empty project. Nothing is written until it is saved.
    pub fn create(
        &mut self,
        file: &str,
        name: Option<&str>,
        overwrite: bool,
        discard: bool,
    ) -> Result<()> {
        self.refuse_unsaved(discard)?;
        let workspace = self.workspace()?;
        let path = workspace.resolve(file, PROJECT_EXTENSION)?;
        let on_disk = if !workspace.exists(&path) {
            None
        } else if overwrite {
            Some(workspace.read_text(&path, MAX_PROJECT_BYTES)?)
        } else {
            return Err(Error::conflict(format!(
                "{} already exists: use open_project to work on it, another file name, or \
                 overwrite: true to replace it when saving",
                path.display()
            )));
        };
        let stem = stem(&path);
        self.open = Some(Open {
            editor: Editor::new(Project::new(name.unwrap_or(&stem))?)?,
            path: Some(path),
            on_disk,
        });
        Ok(())
    }

    /// Start an empty project that has no file yet. Saving it needs a file name.
    pub fn create_untitled(&mut self, discard: bool) -> Result<()> {
        self.refuse_unsaved(discard)?;
        self.open = Some(Open {
            editor: Editor::new(Project::new("untitled")?)?,
            path: None,
            on_disk: None,
        });
        Ok(())
    }

    pub fn open(&mut self, file: &str, discard: bool) -> Result<()> {
        self.refuse_unsaved(discard)?;
        let workspace = self.workspace()?;
        let path = workspace.resolve(file, PROJECT_EXTENSION)?;
        let text = workspace.read_text(&path, MAX_PROJECT_BYTES)?;
        let project = from_text(&text).map_err(|error| error.within(path.display()))?;
        self.open = Some(Open {
            editor: Editor::opened(project)?,
            path: Some(path),
            on_disk: Some(text),
        });
        Ok(())
    }

    /// Write the project, to a new file if one is given, which it then belongs to. What is
    /// being dragged at that moment is not in it.
    pub fn save(&mut self, file: Option<&str>, overwrite: bool) -> Result<Written> {
        let open = self.open.as_mut().ok_or_else(nothing_open)?;
        let workspace = self.workspace.as_ref().ok_or_else(no_folder)?;
        let (path, expected) = match file {
            None => {
                let path = open.path.clone().ok_or_else(|| {
                    Error::conflict("the project has no file yet: save it under a file name")
                })?;
                (path, open.on_disk.as_ref())
            }
            Some(file) => {
                let path = workspace.resolve(file, PROJECT_EXTENSION)?;
                let expected = open
                    .on_disk
                    .as_ref()
                    .filter(|_| open.path.as_ref() == Some(&path));
                (path, expected)
            }
        };
        if workspace.exists(&path) && !overwrite {
            let found = workspace.read_text(&path, MAX_PROJECT_BYTES)?;
            if Some(&found) != expected {
                return Err(Error::conflict(format!(
                    "{} has changed since it was opened, or belongs to something else: save \
                     under another file name, or use overwrite: true to replace it",
                    path.display()
                )));
            }
        }
        if open.path.is_none() {
            // Untitled until now. A file name that will not do as a name leaves it so.
            let _ = open.editor.rename(&stem(&path));
        }
        let text = to_text(open.editor.project())?;
        let replaced = workspace.write(&path, text.as_bytes())?;
        let written = Written {
            file: workspace.absolute(&path),
            replaced,
        };
        open.path = Some(path);
        open.on_disk = Some(text);
        open.editor.mark_saved();
        Ok(written)
    }

    /// Save in another folder, for a person who chose one. The session moves there with the
    /// project.
    pub fn save_in(&mut self, folder: &Path, file: &str) -> Result<Written> {
        let workspace = Workspace::open(folder)?;
        workspace.resolve(file, PROJECT_EXTENSION)?;
        let old = self.workspace.replace(workspace);
        // The person has already agreed to replace a file that is there.
        let written = self.save(Some(file), true);
        if written.is_err() {
            self.workspace = old;
        }
        written
    }

    pub fn editor(&self) -> Result<&Editor> {
        Ok(&self.current()?.editor)
    }

    /// See [`Editor::try_out`].
    pub fn try_out(&mut self, operations: &[Operation]) -> Result<()> {
        self.editor_mut()?.try_out(operations)
    }

    pub fn finish_trial(&mut self, keep: bool) -> Result<()> {
        self.editor_mut()?.finish_trial(keep);
        Ok(())
    }

    pub fn describe(&self) -> Result<ProjectSummary> {
        let editor = self.editor()?;
        Ok(summary::project(editor, editor.current(), self.file()?))
    }

    /// All shapes, or one part's.
    pub fn shapes(&self, part: Option<&str>) -> Result<Vec<ShapeSummary>> {
        let version = self.editor()?.current();
        let mut shapes = summary::shapes(version);
        if let Some(part) = part {
            let part = version.project.part(part)?;
            let inside: HashSet<&str> = part.shapes.iter().map(|shape| shape.id.as_str()).collect();
            shapes.retain(|shape| {
                let id = shape.spec.id.as_deref();
                id.is_some_and(|id| inside.contains(id))
            });
        }
        Ok(shapes)
    }

    /// Like [`Self::describe`] and [`Self::shapes`], with what is being dragged: for the window.
    pub fn describe_shown(&self) -> Result<(ProjectSummary, Vec<ShapeSummary>)> {
        let editor = self.editor()?;
        let shown = editor.shown();
        let mut project = summary::project(editor, shown, self.file()?);
        project.unsaved_changes |= editor.is_dragging();
        Ok((project, summary::shapes(shown)))
    }

    /// The open project's file, once it has one.
    fn file(&self) -> Result<Option<PathBuf>> {
        let path = self.current()?.path.as_ref();
        let workspace = self.workspace.as_ref();
        Ok(path
            .zip(workspace)
            .map(|(path, workspace)| workspace.absolute(path)))
    }

    /// Read the files that operations take parts from. To be done before they are applied.
    pub fn load(&self, operations: &mut [Operation]) -> Result<()> {
        let mut library = Library::default();
        let count = operations.len();
        for (number, operation) in operations.iter_mut().enumerate() {
            let Some((file, loaded)) = operation.file() else {
                continue;
            };
            let project = library.read(self.workspace()?, file);
            let project = project.map_err(|error| match count {
                1 => error,
                _ => error.within(format!(
                    "operation {} of {count}, so none were applied",
                    number + 1
                )),
            })?;
            loaded.0 = Some(project);
        }
        Ok(())
    }

    /// Write a part to a project file of its own, from which it can be exchanged into others.
    pub fn save_part(
        &self,
        part: &str,
        file: &str,
        with_attached: bool,
        overwrite: bool,
    ) -> Result<SavedPart> {
        self.save_part_into(self.workspace()?, part, file, with_attached, overwrite)
    }

    /// Save a part in another folder, for a person who chose one.
    pub fn save_part_to(
        &self,
        folder: &Path,
        part: &str,
        file: &str,
        with_attached: bool,
        overwrite: bool,
    ) -> Result<SavedPart> {
        let workspace = Workspace::open(folder)?;
        self.save_part_into(&workspace, part, file, with_attached, overwrite)
    }

    fn save_part_into(
        &self,
        workspace: &Workspace,
        part: &str,
        file: &str,
        with_attached: bool,
        overwrite: bool,
    ) -> Result<SavedPart> {
        let (project, became_voxels) = take_out(self.editor()?.project(), part, with_attached)?;
        let path = workspace.resolve(file, PROJECT_EXTENSION)?;
        if self
            .file()?
            .is_some_and(|open| open == workspace.absolute(&path))
        {
            return Err(Error::conflict(format!(
                "{} is the project that is open: save the part under another file name",
                path.display()
            )));
        }
        let text = to_text(&project)?;
        if workspace.exists(&path)
            && !overwrite
            && workspace.read_text(&path, MAX_PROJECT_BYTES)? != text
        {
            return Err(Error::conflict(format!(
                "{} already exists: use another file name, or overwrite: true to replace it",
                path.display()
            )));
        }
        let replaced = workspace.write(&path, text.as_bytes())?;
        Ok(SavedPart {
            written: Written {
                file: workspace.absolute(&path),
                replaced,
            },
            parts: project.parts.into_iter().map(|part| part.name).collect(),
            became_voxels,
        })
    }

    pub fn apply(&mut self, by: Author, operations: &[Operation]) -> Result<Edited> {
        let editor = self.editor_mut()?;
        let touched = editor.apply(by, operations)?;
        let effects = summary::effects(editor.current());
        let shapes = effects.filter(|effect| {
            let arrived = || {
                let mut arrivals = touched.arrivals.iter();
                arrivals.any(|arrival| arrival.ids.contains(&effect.id))
            };
            let idle = effect.warning.is_some();
            touched.ids.contains(&effect.id)
                || idle && (touched.moved.contains(&effect.id) || arrived())
        });
        Ok(Edited {
            shapes: shapes.collect(),
            moved_shapes: touched.moved.len(),
            arrivals: touched.arrivals.clone(),
            became_voxels: touched.became_voxels.clone(),
            model: summary::model(editor.current()),
        })
    }

    /// See [`Editor::undo`] for what an agent may undo.
    pub fn undo(&mut self, by: Author, steps: usize) -> Result<Travelled> {
        let editor = self.editor_mut()?;
        let steps = editor.undo(by, steps)?;
        Ok(travelled(editor, steps))
    }

    pub fn redo(&mut self, by: Author, steps: usize) -> Result<Travelled> {
        let editor = self.editor_mut()?;
        let steps = editor.redo(by, steps)?;
        Ok(travelled(editor, steps))
    }

    /// The whole model, or one part. `voxel_metres` is the side of one voxel.
    pub fn check(&self, part: Option<&str>, voxel_metres: Option<f64>) -> Result<Check> {
        checking::check(self.editor()?.current(), part, voxel_metres)
    }

    /// `moment` is a clip and a time in it.
    pub fn parts(&self, pose: Option<&Value>, moment: Option<(&str, f64)>) -> Result<PartsSummary> {
        parts::parts(self.editor()?.current(), pose, moment)
    }

    /// A pose or clip as the window plays it, with what is being dragged.
    pub fn motion(&self, watched: &Watched) -> Result<Motion> {
        let shown = self.editor()?.shown();
        motion(&shown.project, &shown.built, watched)
    }

    /// One clip, or all of them.
    pub fn clips(&self, name: Option<&str>) -> Result<BTreeMap<String, Clip>> {
        let project = self.editor()?.project();
        Ok(match name {
            Some(name) => [(name.to_owned(), project.clip(name)?.clone())].into(),
            None => project.clips.clone(),
        })
    }

    /// The project does not change, whatever `look` exchanges.
    /// With a clip and no single moment of it, a strip.
    pub fn capture(&self, request: &PictureRequest, look: &Look) -> Result<Captured> {
        let version = self.editor()?.current();
        let exchanged = looking::exchanged(version, look, |file| {
            Library::default().read(self.workspace()?, file)
        })?;
        let scene = |at| {
            let new = exchanged.version.as_ref();
            looking::scene(version, new, look, &exchanged.gone, at)
        };
        // The new parts may bring the clip, or only parts that are left off were in it.
        let mut projects = exchanged
            .version
            .iter()
            .chain([version])
            .map(|v| &v.project);
        let has_clip = |project: &&Project| {
            let name = look.clip.as_ref();
            name.is_some_and(|name| project.clips.contains_key(name))
        };
        let project = projects.find(has_clip).unwrap_or(&version.project);
        let is_clip = look.clip.is_some() || !look.times.is_empty();
        let picture = match look.at {
            Some(at) => {
                let one = Look {
                    times: vec![at],
                    ..look.clone()
                };
                if !look.times.is_empty() {
                    return Err(Error::invalid(
                        "give at for one moment or times for a strip, but not both",
                    ));
                }
                looking::moments(project, &one)?;
                picture(&scene(Some(at))?, &request.options()?)?
            }
            None if is_clip => {
                let moments = looking::moments(project, look)?;
                let scenes = moments.into_iter().map(|(at, markers)| {
                    let title = format!("{:.2} S", at);
                    Ok((title, markers.join(" "), scene(Some(at))?))
                });
                strip(
                    &scenes.collect::<Result<Vec<_>>>()?,
                    &request.strip_options()?,
                )?
            }
            None => picture(&scene(None)?, &request.options()?)?,
        };
        Ok(Captured {
            picture,
            arrivals: exchanged.arrivals,
        })
    }

    pub fn write_picture(&self, file: &str, png: &[u8]) -> Result<Written> {
        self.write(file, PICTURE_EXTENSION, png)
    }

    /// `file` ends in `.vox`. The other files an export needs go beside it, under its name.
    pub fn export(&self, file: &str, choice: &Choice) -> Result<Exported> {
        self.export_into(self.workspace()?, file, choice)
    }

    /// Export into another folder, for a person who chose one.
    pub fn export_to(&self, folder: &Path, file: &str, choice: &Choice) -> Result<Exported> {
        self.export_into(&Workspace::open(folder)?, file, choice)
    }

    fn export_into(&self, workspace: &Workspace, file: &str, choice: &Choice) -> Result<Exported> {
        let version = self.editor()?.current();
        let path = workspace.resolve(file, VOX_EXTENSION)?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let stem = name.trim_end_matches(VOX_EXTENSION);
        let mut bundle = bundle(&version.project, &version.built, stem, choice)?;

        let mut written = Vec::new();
        for (name, bytes) in &bundle.files {
            let path = path.with_file_name(name);
            // Points left over from an earlier export would be wrong, so those are replaced
            // even with none. Otherwise a model without any needs no file for them.
            let needless = name.ends_with(".points.json") && bundle.parts[0].points.is_empty();
            if needless && !workspace.exists(&path) {
                continue;
            }
            let replaced = workspace.write(&path, bytes)?;
            written.push(Written {
                file: workspace.absolute(&path),
                replaced,
            });
        }
        let left = bundle
            .leftovers
            .iter()
            .map(|name| path.with_file_name(name));
        let left = left.filter(|path| workspace.exists(path));
        let left_from_before = left.map(|path| workspace.absolute(&path)).collect();
        let only = match &bundle.parts[..] {
            [_] => bundle.parts.pop(),
            _ => None,
        };
        let (model, points) = only.map(|part| (part.about, part.points)).unzip();
        let main = written.remove(0);
        Ok(Exported {
            written: main,
            model,
            points,
            parts: bundle.parts,
            also_written: written.into_iter().map(|written| written.file).collect(),
            left_from_before,
        })
    }

    fn write(&self, file: &str, extension: &str, bytes: &[u8]) -> Result<Written> {
        let workspace = self.workspace()?;
        let path = workspace.resolve(file, extension)?;
        let replaced = workspace.write(&path, bytes)?;
        Ok(Written {
            file: workspace.absolute(&path),
            replaced,
        })
    }

    fn current(&self) -> Result<&Open> {
        self.open.as_ref().ok_or_else(nothing_open)
    }

    fn editor_mut(&mut self) -> Result<&mut Editor> {
        let open = self.open.as_mut().ok_or_else(nothing_open)?;
        Ok(&mut open.editor)
    }

    fn workspace(&self) -> Result<&Workspace> {
        self.workspace.as_ref().ok_or_else(no_folder)
    }

    /// Whether opening something else would lose work.
    pub fn has_unsaved_changes(&self) -> bool {
        self.open.as_ref().is_some_and(|open| {
            // A project that was only just created has nothing in it to lose.
            let touched = open.editor.undo_steps() + open.editor.redo_steps() > 0;
            touched && open.editor.is_unsaved() || open.editor.is_dragging()
        })
    }

    fn refuse_unsaved(&self, discard: bool) -> Result<()> {
        if discard || !self.has_unsaved_changes() {
            return Ok(());
        }
        let path = self.open.as_ref().and_then(|open| open.path.as_deref());
        Err(Error::conflict(format!(
            "{} has unsaved changes: use save_project first, or discard: true to lose them",
            path.unwrap_or(Path::new("the project")).display()
        )))
    }
}

/// A project's file name without the extension.
fn stem(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.trim_end_matches(PROJECT_EXTENSION).to_owned()
}

fn travelled(editor: &Editor, steps: Vec<String>) -> Travelled {
    Travelled {
        steps,
        undo_left: editor.undo_steps(),
        redo_left: editor.redo_steps(),
        model: summary::model(editor.current()),
    }
}

fn nothing_open() -> Error {
    Error::conflict("no project is open: use create_project or open_project first")
}

fn no_folder() -> Error {
    Error::conflict(
        "this project has no folder yet, so there is nowhere to read or write files: ask the \
         person in the window to save it once",
    )
}
