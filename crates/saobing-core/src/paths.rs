//! 每个系统各自的数据/配置/下载位置。新软件用自己的目录名，与旧版（`~/llama-console.prefs.json` 那一套）分开写。

use std::path::PathBuf;

pub const ORG: &str = "local.Saobing";
pub const APP: &str = "ModelControllerRs";

#[derive(Debug, Clone)]
pub struct Paths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub download_dir: PathBuf,
    pub home: PathBuf,
}

fn dirs_home() -> PathBuf {
    if let Some(b) = directories::BaseDirs::new() {
        return b.home_dir().to_path_buf();
    }
    #[cfg(windows)]
    if let Ok(p) = std::env::var("USERPROFILE") {
        return PathBuf::from(p);
    }
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

impl Paths {
    pub fn detect() -> Paths {
        let proj = directories::ProjectDirs::from("", ORG, APP);
        let home = dirs_home();
        let fallback = |p: Option<PathBuf>, tail: &str| p.unwrap_or_else(|| home.join(tail));
        let downloads = directories::UserDirs::new()
            .and_then(|u| u.download_dir().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| home.join("Downloads"));
        Paths {
            config_dir: fallback(
                proj.as_ref().map(|p| p.config_dir().to_path_buf()),
                &format!(".config/{APP}"),
            ),
            data_dir: fallback(
                proj.as_ref().map(|p| p.data_dir().to_path_buf()),
                &format!(".local/share/{APP}"),
            ),
            cache_dir: fallback(
                proj.as_ref().map(|p| p.cache_dir().to_path_buf()),
                &format!(".cache/{APP}"),
            ),
            download_dir: if downloads.is_dir() {
                downloads
            } else {
                home.clone()
            },
            home,
        }
    }

    pub fn prefs(&self) -> PathBuf {
        self.config_dir.join("prefs.json")
    }

    pub fn state(&self) -> PathBuf {
        self.data_dir.join("state.json")
    }

    pub fn ctx_profiles(&self) -> PathBuf {
        self.data_dir.join("ctx-profiles.json")
    }

    pub fn cache(&self) -> PathBuf {
        self.cache_dir.clone()
    }

    pub fn logs(&self) -> PathBuf {
        self.data_dir.join("logs")
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        for d in [
            &self.config_dir,
            &self.data_dir,
            &self.cache_dir,
            &self.logs(),
        ] {
            std::fs::create_dir_all(d)?;
        }
        Ok(())
    }
}

pub fn home() -> PathBuf {
    dirs_home()
}

/// 旧 Python 版留在用户目录的文件：本应用只读，不写不删。
#[derive(Debug, Clone)]
pub struct Legacy {
    pub prefs: PathBuf,
    pub ctx_profiles: PathBuf,
    pub state: PathBuf,
}

pub fn legacy() -> Legacy {
    let h = dirs_home();
    Legacy {
        prefs: h.join("llama-console.prefs.json"),
        ctx_profiles: h.join("llama-ctx-profiles.json"),
        state: h.join("llama-console.state.json"),
    }
}
