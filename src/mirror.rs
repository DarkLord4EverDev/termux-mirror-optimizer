use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Mirror {
    pub name: String,
    pub group: String,
    pub main_url: String,
    pub description: Option<String>,
}

pub fn discover(prefix: &Path, requested_group: &str) -> io::Result<Vec<Mirror>> {
    if requested_group != "all"
        && (requested_group.is_empty()
            || !requested_group.chars().all(|character| {
                character.is_ascii_alphanumeric() || character == '_' || character == '-'
            }))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "mirror group must contain only letters, numbers, '_' or '-'",
        ));
    }

    let root = prefix.join("etc/termux/mirrors");
    if !root.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Termux mirror catalogue not found at {}", root.display()),
        ));
    }

    let mut definitions = Vec::new();

    if requested_group == "all" {
        let default_file = root.join("default");
        if default_file.is_file() {
            definitions.push(("default".to_string(), default_file));
        }

        let all_group = root.join("all");
        if all_group.is_dir() {
            collect_files(&all_group, "all", &mut definitions)?;
        } else {
            for entry in fs::read_dir(&root)? {
                let entry = entry?;
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if path.is_dir() && name != "chosen_mirrors" {
                    collect_files(&path, &name, &mut definitions)?;
                }
            }
        }
    } else {
        let group_path = root.join(requested_group);
        if !group_path.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "Mirror group '{}' was not found in {}",
                    requested_group,
                    root.display()
                ),
            ));
        }
        collect_files(&group_path, requested_group, &mut definitions)?;
    }

    let mut seen_urls = HashSet::new();
    let mut mirrors = Vec::new();

    for (group, path) in definitions {
        if let Some(mirror) = parse_definition(&path, &group)? {
            if seen_urls.insert(mirror.main_url.clone()) {
                mirrors.push(mirror);
            }
        }
    }

    mirrors.sort_by_key(|mirror| mirror.name.to_lowercase());
    Ok(mirrors)
}

fn collect_files(
    directory: &Path,
    group: &str,
    output: &mut Vec<(String, PathBuf)>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            collect_files(&path, group, output)?;
        } else if path.is_file() && is_mirror_definition(&path) {
            output.push((group.to_string(), path));
        }
    }

    Ok(())
}

fn is_mirror_definition(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };

    !name.starts_with('.')
        && !name.ends_with(".dpkg-old")
        && !name.ends_with(".dpkg-new")
        && !name.ends_with('~')
}

fn parse_definition(path: &Path, group: &str) -> io::Result<Option<Mirror>> {
    let contents = fs::read_to_string(path)?;
    let mut main_url = None;

    for line in contents.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            continue;
        };

        if key.trim() == "MAIN" {
            let value = value.trim();
            let value = value
                .strip_prefix('"')
                .and_then(|value| value.strip_suffix('"'))
                .or_else(|| {
                    value
                        .strip_prefix('\'')
                        .and_then(|value| value.strip_suffix('\''))
                })
                .unwrap_or(value);

            if value.starts_with("https://") || value.starts_with("http://") {
                main_url = Some(value.trim_end_matches('/').to_string());
            }
            break;
        }
    }

    let Some(main_url) = main_url else {
        return Ok(None);
    };

    let description = contents
        .lines()
        .find(|line| line.trim_start().starts_with("# "))
        .map(|line| line.trim().trim_start_matches('#').trim().to_string())
        .filter(|value| !value.is_empty());

    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("unknown")
        .to_string();

    Ok(Some(Mirror {
        name,
        group: group.to_string(),
        main_url,
        description,
    }))
}

#[cfg(test)]
mod tests {
    use super::{is_mirror_definition, parse_definition};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_file(contents: &str) -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("tmo-mirror-{nonce}"));
        fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn parses_main_url_and_description_without_sourcing_shell_file() {
        let path = temporary_file(
            "# Mirror by Example. Hosted in Example City.\nMAIN=\"https://mirror.example/termux\"\nWEIGHT=1\n",
        );

        let mirror = parse_definition(&path, "asia").unwrap().unwrap();
        assert_eq!(mirror.main_url, "https://mirror.example/termux");
        assert_eq!(mirror.group, "asia");
        assert_eq!(
            mirror.description.as_deref(),
            Some("Mirror by Example. Hosted in Example City.")
        );

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn ignores_definitions_without_a_valid_main_url() {
        let path = temporary_file("ROOT=https://mirror.example/root\n");
        assert!(parse_definition(&path, "asia").unwrap().is_none());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn ignores_package_manager_backup_files() {
        assert!(!is_mirror_definition(std::path::Path::new(
            "mirror.dpkg-old"
        )));
        assert!(!is_mirror_definition(std::path::Path::new("mirror~")));
        assert!(is_mirror_definition(std::path::Path::new("mirror.example")));
    }
}
