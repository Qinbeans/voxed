//! One open project and the folder it lives in: what the window or an agent works through.

mod summary;

use std::path::{Path, PathBuf};

use serde::Serialize;

pub use summary::{ColorSummary, ModelSummary, ProjectSummary, ShapeEffect, ShapeSummary};

use crate::config::limits::MAX_PROJECT_BYTES;
use crate::document::{Point, Project};
use crate::editor::{Author, Editor};
use crate::error::{Error, Result};
use crate::export::{VoxFile, in_file, to_points_file, to_vox};
use crate::files::{PROJECT_EXTENSION, Workspace, from_text, to_text};
use crate::operations::Operation;
use crate::render::{Picture, PictureOptions, picture};

const VOX_EXTENSION: &str = ".vox";
const POINTS_EXTENSION: &str = ".points.json";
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
    /// The shapes it was about.
    pub shapes: Vec<ShapeEffect>,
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

#[derive(Clone, Debug, Serialize)]
pub struct Exported {
    #[serde(flatten)]
    pub written: Written,
    #[serde(flatten)]
    pub vox: VoxFile,
    /// Written beside the model when the project has points.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points_file: Option<PathBuf>,
    /// In the exported file's cells.
    pub points: Vec<Point>,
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

    pub fn shapes(&self) -> Result<Vec<ShapeSummary>> {
        Ok(summary::shapes(self.editor()?.current()))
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

    pub fn apply(&mut self, by: Author, operations: &[Operation]) -> Result<Edited> {
        let editor = self.editor_mut()?;
        let ids = editor.apply(by, operations)?;
        let effects = summary::effects(editor.current());
        let shapes = effects.filter(|effect| ids.contains(&effect.id)).collect();
        Ok(Edited {
            shapes,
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

    pub fn capture(&self, options: &PictureOptions) -> Result<Picture> {
        let editor = &self.current()?.editor;
        let project = editor.project();
        picture(
            &editor.built().grid,
            &project.palette,
            &project.points,
            options,
        )
    }

    pub fn write_picture(&self, file: &str, png: &[u8]) -> Result<Written> {
        self.write(file, PICTURE_EXTENSION, png)
    }

    pub fn export_vox(&self, file: &str) -> Result<Exported> {
        self.export_vox_into(self.workspace()?, file)
    }

    /// Export into another folder, for a person who chose one.
    pub fn export_vox_to(&self, folder: &Path, file: &str) -> Result<Exported> {
        self.export_vox_into(&Workspace::open(folder)?, file)
    }

    fn export_vox_into(&self, workspace: &Workspace, file: &str) -> Result<Exported> {
        let editor = &self.current()?.editor;
        let project = editor.project();
        let vox = to_vox(&editor.built().grid, &project.palette)?;
        let path = workspace.resolve(file, VOX_EXTENSION)?;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let stem = name.trim_end_matches(VOX_EXTENSION);
        let beside = path.with_file_name(format!("{stem}{POINTS_EXTENSION}"));

        let points = in_file(&project.points, &vox);
        let replaced = workspace.write(&path, &vox.bytes)?;
        // Points left over from an earlier export would be wrong, so those are replaced too.
        let wanted = !points.is_empty() || workspace.exists(&beside);
        if wanted {
            let text = to_points_file(&points, &vox, &name);
            workspace.write(&beside, text.as_bytes())?;
        }
        Ok(Exported {
            written: Written {
                file: workspace.absolute(&path),
                replaced,
            },
            vox,
            points_file: wanted.then(|| workspace.absolute(&beside)),
            points,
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
