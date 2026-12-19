use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::Manager;
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn timestamp(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    path: PathBuf,
    pinned: bool,
    last_opened_at: u64,
    last_modified_at: u64,
    #[serde(skip_deserializing, default)]
    available: bool,
}

fn validate(name: &str) -> Result<()> {
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_uppercase();
    let device = matches!(stem.as_str(), "CON" | "NUL" | "AUX" | "PRN")
        || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|suffix| {
                suffix.chars().count() == 1 && "123456789¹²³".contains(suffix)
            })
        });
    if device
        || name.trim().is_empty()
        || name.starts_with(' ')
        || name.ends_with([' ', '.'])
        || name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c))
    {
        return Err("项目名称不符合 Windows 文件夹命名规则。".into());
    }
    Ok(())
}
fn valid(p: &Path) -> bool {
    p.is_absolute()
        && p.parent().is_some()
        && p.is_dir()
        && p.join(".astrographia").is_dir()
        && fs::canonicalize(p).is_ok_and(|actual| actual == p)
}
fn refresh(row: &mut Project) {
    row.available = valid(&row.path);
    if row.available
        && let Ok(time) = fs::metadata(&row.path).and_then(|m| m.modified())
    {
        row.last_modified_at = timestamp(time)
    }
}
struct Registry {
    file: PathBuf,
    rows: Vec<Project>,
    _lock: fs::File,
}
impl Registry {
    fn load(dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&dir).map_err(err)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("projects.lock"))
            .map_err(err)?;
        fs2::FileExt::try_lock_exclusive(&lock).map_err(|_| "项目列表正忙，请重试。")?;
        let file = dir.join("projects.json");
        let mut rows: Vec<Project> = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(err)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => vec![],
            Err(e) => return Err(err(e)),
        };
        for row in &mut rows {
            refresh(row)
        }
        Ok(Self {
            file,
            rows,
            _lock: lock,
        })
    }
    fn save(&self) -> Result<()> {
        let mut tmp = tempfile::NamedTempFile::new_in(self.file.parent().unwrap()).map_err(err)?;
        serde_json::to_writer_pretty(&mut tmp, &self.rows).map_err(err)?;
        tmp.flush().map_err(err)?;
        tmp.as_file().sync_all().map_err(err)?;
        tmp.persist(&self.file).map_err(err)?;
        Ok(())
    }
    fn register(&mut self, path: PathBuf) -> Result<PathBuf> {
        let path = fs::canonicalize(path).map_err(err)?;
        if !valid(&path) {
            return Err("项目无效。请确保所选目录中存在有效的 .astrographia 配置目录。".into());
        }
        let now = timestamp(SystemTime::now());
        if let Some(row) = self.rows.iter_mut().find(|r| r.path == path) {
            row.last_opened_at = now;
            refresh(row)
        } else {
            let mut row = Project {
                path: path.clone(),
                pinned: false,
                last_opened_at: now,
                last_modified_at: 0,
                available: true,
            };
            refresh(&mut row);
            self.rows.push(row)
        }
        self.save()?;
        Ok(path)
    }
    fn create(&mut self, parent: &Path, name: &str) -> Result<PathBuf> {
        validate(name)?;
        let root = parent.join(name);
        fs::create_dir(&root).map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                format!("{name} 已存在。")
            } else {
                err(e)
            }
        })?;
        let config = root.join(".astrographia");
        if let Err(e) = fs::create_dir(&config) {
            let _ = fs::remove_dir(&root);
            return Err(err(e));
        }
        if let Err(e) = fs::create_dir(root.join("templates")) {
            let _ = fs::remove_dir(config);
            let _ = fs::remove_dir(root);
            return Err(err(e));
        }
        self.register(root)
    }
    fn act(&mut self, path: &Path, action: &str, name: &str) -> Result<()> {
        let i = self
            .rows
            .iter()
            .position(|r| r.path == path)
            .ok_or("项目记录已失效。")?;
        if action != "remove" && !valid(path) {
            return Err("项目不可用。".into());
        }
        match action {
            "open" => {
                self.register(path.into())?;
                return Ok(());
            }
            "folder" => {
                let shell_path = dunce::simplified(path);
                std::process::Command::new("explorer.exe")
                    .arg(shell_path)
                    .spawn()
                    .map_err(err)?;
                return Ok(());
            }
            "pin" => self.rows[i].pinned = !self.rows[i].pinned,
            "rename" => {
                validate(name)?;
                let target = path.with_file_name(name);
                if target == path {
                    return Ok(());
                }
                if target.try_exists().map_err(err)? {
                    return Err(format!("{name} 已存在。"));
                }
                // MoveFileW refuses to replace an existing destination, including races.
                move_directory(path, &target)?;
                self.rows[i].path = target.clone();
                if let Err(e) = self.save() {
                    return match move_directory(&target, path) {
                        Ok(()) => Err(e),
                        Err(rollback) => Err(format!("{e}；恢复原目录名失败：{rollback}")),
                    };
                }
                return Ok(());
            }
            "remove" => {
                self.rows.remove(i);
            }
            "delete" => {
                trash::delete(dunce::simplified(path)).map_err(err)?;
                self.rows.remove(i);
            }
            _ => return Err("未知项目操作。".into()),
        }
        self.save()
    }
}
#[cfg(windows)]
fn move_directory(from: &Path, to: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileW(from: *const u16, to: *const u16) -> i32;
    }
    let wide = |p: &Path| {
        p.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let (a, b) = (wide(from), wide(to));
    if unsafe { MoveFileW(a.as_ptr(), b.as_ptr()) } == 0 {
        return Err(err(io::Error::last_os_error()));
    }
    Ok(())
}
#[cfg(not(windows))]
fn move_directory(_: &Path, _: &Path) -> Result<()> {
    Err("当前仅支持 Windows。".into())
}
fn registry(app: &tauri::AppHandle) -> Result<Registry> {
    Registry::load(app.path().app_data_dir().map_err(err)?)
}
#[tauri::command]
pub fn projects(app: tauri::AppHandle) -> Result<Vec<Project>> {
    Ok(registry(&app)?.rows)
}
#[tauri::command]
pub async fn select_project(
    app: tauri::AppHandle,
    name: Option<String>,
) -> Result<Option<PathBuf>> {
    if let Some(n) = &name {
        validate(n)?
    }
    let picker = rfd::AsyncFileDialog::new().set_title(if name.is_some() {
        "选择项目的父文件夹"
    } else {
        "选择 AstroGraphia 项目文件夹"
    });
    let Some(selected) = picker.pick_folder().await else {
        return Ok(None);
    };
    let mut reg = registry(&app)?;
    if let Some(n) = name {
        reg.create(selected.path(), &n).map(Some)
    } else {
        reg.register(selected.path().into()).map(Some)
    }
}
#[tauri::command]
pub fn project_action(
    app: tauri::AppHandle,
    path: PathBuf,
    action: String,
    name: Option<String>,
) -> Result<()> {
    registry(&app)?.act(&path, &action, name.as_deref().unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_lifecycle() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("registry");
        let mut registry = Registry::load(home.clone()).unwrap();
        for bad in ["..", " ", "LPT1.txt", "bad?", "end.", " head"] {
            assert!(registry.create(temp.path(), bad).is_err());
        }
        assert!(registry.register(temp.path().into()).is_err());
        let path = registry.create(temp.path(), "测试 World").unwrap();
        assert!(path.join(".astrographia").is_dir());
        assert_eq!(path.join("templates").read_dir().unwrap().count(), 0);
        assert!(registry.create(temp.path(), "测试 World").is_err());
        registry.register(path.clone()).unwrap();
        assert_eq!(registry.rows.len(), 1);
        registry.act(&path, "pin", "").unwrap();
        assert!(registry.act(&path, "rename", "registry").is_err());
        registry.act(&path, "rename", "New World").unwrap();
        let new_path = registry.rows[0].path.clone();
        drop(registry);
        let registry = Registry::load(home.clone()).unwrap();
        assert!(registry.rows[0].pinned);
        fs::remove_dir(new_path.join(".astrographia")).unwrap();
        drop(registry);
        let mut registry = Registry::load(home).unwrap();
        assert!(!registry.rows[0].available);
        assert!(registry.act(&new_path, "delete", "").is_err());
        registry.act(&new_path, "remove", "").unwrap();
        assert!(new_path.exists());
    }

    #[test]
    #[ignore = "requires a Windows session with access to the system recycle bin"]
    fn windows_recycle_bin() {
        let temp = tempfile::tempdir().unwrap();
        let mut registry = Registry::load(temp.path().join("registry")).unwrap();
        let recycled = registry.create(temp.path(), "Recycle smoke test").unwrap();
        registry.act(&recycled, "delete", "").unwrap();
        assert!(!recycled.exists());
        assert!(registry.rows.is_empty());
        assert!(
            trash::os_limited::list()
                .unwrap()
                .iter()
                .any(|item| item.original_path() == dunce::simplified(&recycled))
        );
    }
}
