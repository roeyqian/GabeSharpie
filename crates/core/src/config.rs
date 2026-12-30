use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::appinfo::Node;

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub appinfo_path: PathBuf,
    pub backup_dir: PathBuf,
    pub modifications_path: PathBuf,
}

#[derive(Serialize, Deserialize)]
pub struct LocalConfig {
    pub version: u32,
    pub apps: Vec<LocalAppEntry>,
}

impl Default for LocalConfig {
    fn default() -> Self {
        Self {
            version: 1,
            apps: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct LocalAppEntry {
    pub id: u32,
    pub name: String,
    pub app_type: String,
    pub modified: bool,
    pub metainfo: Node,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct BaseConfig {
    pub window_width: f32,
    pub window_height: f32,
    pub window_x: i32,
    pub window_y: i32,
    pub is_fullscreen: bool,
    pub left_panel_width: f32,
}

impl Default for BaseConfig {
    fn default() -> Self {
        Self {
            window_width: 1024.0,
            window_height: 720.0,
            window_x: 80,
            window_y: 80,
            is_fullscreen: false,
            left_panel_width: 420.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RuntimeConfigPaths {
    pub base_path: PathBuf,
    pub base: BaseConfig,
    pub steam_path: PathBuf,
}

fn data_dir() -> Result<PathBuf> {
    Ok(dirs::data_local_dir()
        .context("cannot locate local application data directory")?
        .join("RoeyQian")
        .join("GabeSharpie"))
}

fn backup_dir(base: &Path, cache: &Path) -> Result<PathBuf> {
    let cache = cache.canonicalize()?;
    let id = Sha1::digest(cache.as_os_str().as_encoded_bytes());
    Ok(base.join("backups").join(format!("{id:x}")))
}

// Publish only complete copies and never replace a file created by another instance.
pub fn import_if_missing(source: &Path, destination: &Path) -> Result<()> {
    if destination.try_exists()? || !source.try_exists()? {
        return Ok(());
    }
    let parent = destination
        .parent()
        .context("missing destination directory")?;
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    std::io::copy(&mut fs::File::open(source)?, &mut tmp)?;
    match tmp.persist_noclobber(destination) {
        Ok(_) => Ok(()),
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn detect_paths() -> Result<AppPaths> {
    let steam_path = std::env::var("STEAM_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(r"C:\Program Files (x86)\Steam"));
    let cache = steam_path.join("appcache");
    let appinfo_path = if cache.join("appinfo").is_dir()
        && crate::appinfo::has_shards(&cache.join("appinfo"))?
    {
        cache.join("appinfo")
    } else if cache.join("appinfo.vdf").is_file() {
        cache.join("appinfo.vdf")
    } else {
        bail!(
            "cannot find appinfo/appinfo_XX.vdf or appinfo.vdf in {} (set STEAM_PATH to your Steam directory)",
            cache.display()
        );
    };

    let base = data_dir()?;
    fs::create_dir_all(&base).with_context(|| format!("failed creating {}", base.display()))?;
    let modifications_path = base.join("modifications.json");

    Ok(AppPaths {
        appinfo_path,
        backup_dir: backup_dir(&base, &cache)?,
        modifications_path,
    })
}

pub fn init_or_load_runtime_configs() -> Result<RuntimeConfigPaths> {
    let exe = std::env::current_exe()?;
    let old_dir = exe
        .parent()
        .context("missing executable directory")?
        .join("config");
    init_configs(&data_dir()?.join("config"), &old_dir)
}

fn init_configs(config_dir: &Path, old_dir: &Path) -> Result<RuntimeConfigPaths> {
    fs::create_dir_all(config_dir)
        .with_context(|| format!("failed creating {}", config_dir.display()))?;

    let base_path = config_dir.join("base.toml");
    let steam_path = config_dir.join("steam.toml");
    import_if_missing(&old_dir.join("base.toml"), &base_path)?;
    import_if_missing(&old_dir.join("steam.toml"), &steam_path)?;
    let base = load_or_reset_base_config(&base_path)?;
    load_or_reset_steam_config(&steam_path)?;

    Ok(RuntimeConfigPaths {
        base_path,
        base,
        steam_path,
    })
}

pub fn save_base_config(path: &Path, base: &BaseConfig) -> Result<()> {
    let content = toml::to_string_pretty(base)?;
    fs::write(path, content).with_context(|| format!("failed writing {}", path.display()))
}

pub fn save_local_config(path: &Path, apps: Vec<LocalAppEntry>) -> Result<()> {
    let snapshot = LocalConfig { version: 1, apps };
    let content = toml::to_string_pretty(&snapshot)?;
    fs::write(path, content).with_context(|| format!("failed writing {}", path.display()))
}

pub fn load_local_config(path: &Path) -> Result<LocalConfig> {
    let content =
        fs::read_to_string(path).with_context(|| format!("failed reading {}", path.display()))?;
    toml::from_str(&content).context("invalid steam.toml format")
}

fn load_or_reset_base_config(path: &Path) -> Result<BaseConfig> {
    if path.is_file() {
        match fs::read_to_string(path)
            .with_context(|| format!("failed reading {}", path.display()))
            .and_then(|raw| toml::from_str::<BaseConfig>(&raw).context("invalid base.toml format"))
        {
            Ok(base) => return Ok(base),
            Err(_) => {
                let defaults = BaseConfig::default();
                save_base_config(path, &defaults)?;
                return Ok(defaults);
            }
        }
    }

    let defaults = BaseConfig::default();
    save_base_config(path, &defaults)?;
    Ok(defaults)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configs_migrate_once_and_backups_are_isolated() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let old = tmp.path().join("exe/config");
        let new = tmp.path().join("data/config");
        fs::create_dir_all(&old)?;
        fs::write(old.join("base.toml"), "window_x = 123")?;
        let snapshot = "version = 1\napps = []\n# imported";
        fs::write(old.join("steam.toml"), snapshot)?;
        let cfg = init_configs(&new, &old)?;
        assert_eq!(cfg.base.window_x, 123);
        assert_eq!(fs::read_to_string(cfg.steam_path)?, snapshot);
        fs::write(cfg.base_path, "window_x = 456")?;
        assert_eq!(init_configs(&new, &old)?.base.window_x, 456);
        assert_eq!(fs::read_to_string(old.join("base.toml"))?, "window_x = 123");
        assert_ne!(backup_dir(tmp.path(), &old)?, backup_dir(tmp.path(), &new)?);
        Ok(())
    }
}

fn load_or_reset_steam_config(path: &Path) -> Result<LocalConfig> {
    if path.is_file() {
        match fs::read_to_string(path)
            .with_context(|| format!("failed reading {}", path.display()))
            .and_then(|raw| {
                toml::from_str::<LocalConfig>(&raw).context("invalid steam.toml format")
            }) {
            Ok(cfg) => return Ok(cfg),
            Err(_) => {
                let defaults = LocalConfig::default();
                let content = toml::to_string_pretty(&defaults)?;
                fs::write(path, content)
                    .with_context(|| format!("failed writing {}", path.display()))?;
                return Ok(defaults);
            }
        }
    }

    let defaults = LocalConfig::default();
    let content = toml::to_string_pretty(&defaults)?;
    fs::write(path, content).with_context(|| format!("failed writing {}", path.display()))?;
    Ok(defaults)
}
