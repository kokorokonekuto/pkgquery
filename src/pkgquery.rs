use human_bytes::human_bytes;
use regex::Regex;
use std::{fs, io};

use crate::utils::{self, BOX_EMOJI, get_current_user};

pub struct Pkg {
    pub name: String,
    pub size: String,
    pub raw_size: f64,
}

pub struct PkgQuery {
    version: f32,
    arch: String,
    index_path: String,
    pkgs: Vec<Pkg>,
    show_emoji: bool,
}

pub enum SortType {
    Name,
    Size,
}

impl Pkg {
    pub fn take_from<R>(name: R, size: R, raw_size: f64) -> Self
    where
        R: AsRef<str> + ToString,
    {
        Self {
            name: name.to_string(),
            size: size.to_string(),
            raw_size,
        }
    }
}

impl PkgQuery {
    pub fn new() -> Self {
        Self {
            version: 0.0,
            arch: "".to_string(),
            index_path: "".to_string(),
            pkgs: vec![Pkg::take_from("", "", 0.0)],
            show_emoji: false,
        }
    }

    pub fn release_arch_conf(&self) -> Option<(f32, String)> {
        let user = get_current_user();
        let conf = format!("/home/{}/.cache/pkgquery/pkgquery.conf", user.unwrap());
        if let Ok(data) = fs::read_to_string(&conf) {
            let version = utils::get_value_from_key(&data, "OPENBSD_VERSION")?
                .parse::<f32>()
                .unwrap();
            let arch = utils::get_value_from_key(&data, "OPENBSD_ARCH")?;
            Some((version, arch.to_string()))
        } else {
            None
        }
    }

    pub fn conf_mirror(&self) -> Option<String> {
        let user = get_current_user();
        let conf = format!("/home/{}/.cache/pkgquery/pkgquery.conf", user?);
        if let Ok(data) = fs::read_to_string(&conf) {
            let mirror_url = utils::get_value_from_key(&data, "OPENBSD_CDN")?;
            Some(mirror_url.to_string())
        } else {
            None
        }
    }

    pub fn create_cache_dir(&mut self) -> Result<(), io::Error> {
        let user = get_current_user();

        self.index_path = format!("/home/{}/.cache/pkgquery/index.txt", user.unwrap());
        Ok(fs::create_dir_all(
            &self.index_path.rsplit_once('/').unwrap().0,
        )?)
    }

    pub fn set_openbsd_version(&mut self, version: f32) {
        self.version = version;
    }

    pub fn set_openbsd_arch(&mut self, arch: &str) {
        self.arch = arch.to_string();
    }

    pub fn set_show_emoji(&mut self, show_emoji: bool) {
        self.show_emoji = show_emoji;
    }

    pub fn clean_previous_index(&self) {
        if let Ok(_) = fs::remove_file(&self.index_path) {};
    }

    pub fn retrieve_index(&mut self, mirror_url: &str, update: bool) -> Result<(), ureq::Error> {
        if fs::exists(&self.index_path)? && !update {
            Ok(())
        } else {
            let url = format!(
                "{}/{}/packages/{}/index.txt",
                mirror_url, self.version, self.arch
            );
            let data = ureq::get(url).call()?.body_mut().read_to_string()?;
            Ok(fs::write(&self.index_path, data)?)
        }
    }

    pub fn read_index(&mut self) -> Result<(), io::Error> {
        let data = fs::read_to_string(&self.index_path)?;

        for line in data.lines() {
            match line.rsplit_once(' ') {
                Some(pkg) => {
                    // Adds a box emoji before the package name
                    let pkg = if self.show_emoji {
                        &format!("{BOX_EMOJI} {}", pkg.1.trim_end_matches(".tgz"))
                    } else {
                        pkg.1.trim_end_matches(".tgz")
                    };

                    let elems = line.rsplit(' ').collect::<Vec<_>>();
                    if let Ok(size) = elems[5].parse::<f64>() {
                        self.pkgs
                            .push(Pkg::take_from(pkg, &human_bytes(size), size));
                    }
                }
                None => {}
            }
        }

        Ok(())
    }

    pub fn sort_by_type(&mut self, sort_type: SortType, rev_ord: bool) {
        match sort_type {
            SortType::Name => {
                if rev_ord {
                    self.pkgs.sort_by(|a, b| b.name.cmp(&a.name));
                } else {
                    self.pkgs.sort_by(|a, b| a.name.cmp(&b.name));
                }
            }

            SortType::Size => {
                if rev_ord {
                    self.pkgs
                        .sort_by(|a, b| b.raw_size.partial_cmp(&a.raw_size).unwrap());
                } else {
                    self.pkgs
                        .sort_by(|a, b| a.raw_size.partial_cmp(&b.raw_size).unwrap());
                }
            }
        }
    }

    pub fn search_by_exact_name(&self, name: &str) -> Option<&Pkg> {
        for pkg in &self.pkgs {
            if pkg.name == name {
                return Some(pkg);
            } else {
                // Check whether or not we have a '-' somewhere in the name
                // and do a right split, to extract the possible prefix name.
                let pkg_name = if pkg.name.contains('-') {
                    Some(pkg.name.rsplit_once('-')?.0)
                } else {
                    None
                };

                if let Some(pkg_name) = pkg_name {
                    if pkg_name == name {
                        return Some(pkg);
                    }
                }
            }
        }

        None
    }

    pub fn search_by_relative_name(&self, name: &str) -> Option<Vec<&Pkg>> {
        let mut relatives = Vec::new();
        for pkg in &self.pkgs {
            if pkg.name.contains(name) {
                relatives.push(pkg);
            }
        }

        if relatives.is_empty() {
            None
        } else {
            Some(relatives)
        }
    }

    pub fn search_by_pattern(&self, pattern: &str) -> Option<Vec<(&str, &str)>> {
        let re = Regex::new(pattern).unwrap();
        let mut res = vec![];

        for pkg in &self.pkgs {
            if re.captures(&pkg.name).is_some() {
                res.push((pkg.name.as_str(), pkg.size.as_str()));
            }
        }

        if res.is_empty() { None } else { Some(res) }
    }

    pub fn get_config_path(&self) -> Option<&str> {
        Some(self.index_path.rsplit_once('/')?.0)
    }

    pub fn create_pkg_config(&self, version: f32, arch: &str) -> Result<(), io::Error> {
        let user = get_current_user();
        let path = format!("/home/{}/.cache/pkgquery/pkgquery.conf", user.unwrap());

        fs::create_dir_all(path.rsplit_once('/').unwrap().0)?;
        let conf = format!("OPENBSD_VERSION={}\nOPENBSD_ARCH={}\n", version, arch);
        Ok(fs::write(path, conf)?)
    }
}
