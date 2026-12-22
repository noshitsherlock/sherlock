use super::{Purpose, Runtime, Scope};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Filters {
    pub scope: Scope,
    pub runtime: Option<Runtime>,
    pub purpose: Option<Purpose>,
}

impl Default for Filters {
    fn default() -> Self {
        Self {
            scope: Scope::Development,
            runtime: None,
            purpose: None,
        }
    }
}

pub(super) fn path() -> Option<PathBuf> {
    let home = || env::home_dir().filter(|p| p.is_absolute());
    let base = if cfg!(target_os = "macos") {
        home()?.join("Library/Application Support")
    } else if cfg!(windows) {
        PathBuf::from(env::var_os("LOCALAPPDATA")?)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home().map(|p| p.join(".config")))?
    };
    base.is_absolute()
        .then(|| base.join("noshitsherlock/filters.json"))
}

impl Filters {
    pub(super) fn load(path: Option<&Path>) -> Self {
        let Some(record) = path
            .and_then(|p| read_record(p).ok())
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        else {
            return Self::default();
        };
        if record["version"] != 1 {
            return Self::default();
        }
        Self {
            scope: match record["scope"].as_str() {
                Some("listeners") => Scope::Listeners,
                Some("all") => Scope::All,
                _ => Scope::Development,
            },
            runtime: serde_json::from_value(record["runtime"].clone()).ok(),
            purpose: serde_json::from_value(record["purpose"].clone()).ok(),
        }
    }

    pub(super) fn save(self, path: &Path) -> io::Result<()> {
        let scope = match self.scope {
            Scope::Development => "development",
            Scope::Listeners => "listeners",
            Scope::All => "all",
        };
        let record = serde_json::json!({
            "version": 1, "scope": scope, "runtime": self.runtime, "purpose": self.purpose
        });
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.recursive(true).create(path.parent().unwrap())?;
        check_directory(path)?;
        match fs::symlink_metadata(path) {
            Ok(meta) => validate(&meta, false)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
        }
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut options = fs::OpenOptions::new();
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.write(true).create_new(true).open(&temp)?;
        let result = file.write_all(record.to_string().as_bytes());
        drop(file);
        result
            .and_then(|_| fs::rename(&temp, path))
            .inspect_err(|_| {
                let _ = fs::remove_file(temp);
            })
    }
}

fn validate(meta: &fs::Metadata, dir: bool) -> io::Result<()> {
    if !(if dir { meta.is_dir() } else { meta.is_file() }) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid has no preconditions.
        if meta.uid() != unsafe { libc::geteuid() }
            || meta.mode() & 0o022 != 0
            || (!dir && meta.nlink() != 1)
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
    }
    Ok(())
}
fn checked_open(path: &Path, dir: bool) -> io::Result<fs::File> {
    validate(&fs::symlink_metadata(path)?, dir)?;
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(
        &mut options,
        libc::O_NONBLOCK | libc::O_NOFOLLOW,
    );
    let file = options.read(true).open(path)?;
    let meta = file.metadata()?;
    validate(&meta, dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o077 != 0 {
            file.set_permissions(fs::Permissions::from_mode(if dir { 0o700 } else { 0o600 }))?;
        }
    }
    Ok(file)
}
fn check_directory(path: &Path) -> io::Result<()> {
    let parent = path.parent().unwrap();
    #[cfg(unix)]
    checked_open(parent, true)?;
    #[cfg(not(unix))]
    validate(&fs::symlink_metadata(parent)?, true)?;
    Ok(())
}
fn read_record(path: &Path) -> io::Result<Vec<u8>> {
    check_directory(path)?;
    let mut bytes = Vec::new();
    checked_open(path, false)?
        .take(4097)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 4096 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(bytes)
}

#[cfg(all(test, unix))]
#[test]
fn private_modes_and_unsafe_storage() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = env::temp_dir().join(format!("sherlock-modes-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let dir = root.join("settings");
    let path = dir.join("filters.json");
    let filters = Filters {
        scope: Scope::All,
        ..Default::default()
    };
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    filters.save(&path).unwrap();
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&path), 0o600);
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(Filters::load(Some(&path)) == filters);
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&path), 0o600);
    let link = root.join("linked");
    symlink(&dir, &link).unwrap();
    let linked = link.join("filters.json");
    assert!(Filters::load(Some(&linked)) == Filters::default());
    assert!(filters.save(&linked).is_err());
    let other = root.join("other");
    fs::rename(&path, &other).unwrap();
    symlink(&other, &path).unwrap();
    assert!(Filters::load(Some(&path)) == Filters::default());
    assert!(filters.save(&path).is_err());
    fs::remove_file(&path).unwrap();
    fs::hard_link(&other, &path).unwrap();
    assert!(filters.save(&path).is_err());
    fs::remove_file(&path).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o777)).unwrap();
    assert!(filters.save(&path).is_err());
    fs::remove_dir_all(root).unwrap();
}
