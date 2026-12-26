use std::collections::BTreeMap;
use std::fs::File;
use std::io::{ErrorKind, Read, Seek};
use std::path::{Path, PathBuf};

use flexuml_application::DocumentStore;
use flexuml_storage::FileDocumentStore;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const MAX_PACK_BYTES: usize = 32 * 1024 * 1024;

fn library_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|directory| directory.join("azure-icons.json"))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn load_azure_icons(app: AppHandle) -> Result<Vec<AzureIcon>, String> {
    let path = library_path(&app)?;
    match File::open(path) {
        Ok(file) => serde_json::from_reader(file.take(MAX_PACK_BYTES as u64))
            .map_err(|error| format!("Cannot read the Azure icon library: {error}")),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.to_string()),
    }
}

#[derive(Deserialize, Serialize)]
pub struct AzureIcon {
    id: String,
    label: String,
    category: String,
    svg: String,
}

#[derive(Serialize)]
pub struct AzureIconPack {
    icons: Vec<AzureIcon>,
    skipped: usize,
}

#[tauri::command]
pub async fn import_azure_icons(app: AppHandle, path: String) -> Result<AzureIconPack, String> {
    let destination = library_path(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let pack = read_azure_library(Path::new(&path))?;
        let bytes = serde_json::to_vec(&pack.icons).map_err(|error| error.to_string())?;
        FileDocumentStore::new()
            .write_bytes(&destination.to_string_lossy(), &bytes)
            .map_err(|error| error.to_string())?;
        Ok(pack)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn read_azure_library(path: &Path) -> Result<AzureIconPack, String> {
    if path.is_dir() {
        let mut entries = Vec::new();
        find_svg_files(path, 0, &mut entries)?;
        entries.sort();
        let mut library = PackBuilder::default();
        for path in entries {
            if library.accepts(&path) {
                let file = File::open(&path).map_err(|error| error.to_string())?;
                library.add(&path, file)?;
            }
        }
        return library.finish();
    }

    let file = File::open(path).map_err(|error| error.to_string())?;
    if file.metadata().map_err(|error| error.to_string())?.len() > MAX_PACK_BYTES as u64 {
        return Err("The Azure icon pack is too large.".into());
    }
    read_azure_pack(file)
}

const MAX_PACK_ENTRIES: usize = 2_000;
const MAX_ICON_BYTES: usize = 96 * 1024;

fn find_svg_files(
    directory: &Path,
    depth: usize,
    svg_files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if depth > 16 {
        return Err("The Azure icon folder is nested too deeply.".into());
    }
    for entry in std::fs::read_dir(directory).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        let path = entry.path();
        if kind.is_dir() {
            find_svg_files(&path, depth + 1, svg_files)?;
        } else if kind.is_file() && is_svg(&path) {
            if svg_files.len() == MAX_PACK_ENTRIES {
                return Err("The Azure icon pack has too many SVG files.".into());
            }
            svg_files.push(path);
        }
    }
    Ok(())
}

fn is_svg(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
}

fn read_azure_pack(reader: impl Read + Seek) -> Result<AzureIconPack, String> {
    let mut archive = zip::ZipArchive::new(reader).map_err(|error| error.to_string())?;
    if archive.len() > MAX_PACK_ENTRIES {
        return Err("The Azure icon pack has too many files.".into());
    }

    let mut library = PackBuilder::default();
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|error| error.to_string())?;
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        if entry.is_file() && is_svg(&path) && library.accepts(&path) {
            library.add(&path, entry)?;
        }
    }
    library.finish()
}

#[derive(Default)]
struct PackBuilder {
    icons: BTreeMap<String, AzureIcon>,
    skipped: usize,
    artwork_bytes: usize,
}

fn icon_metadata(path: &Path) -> Option<(String, String, String)> {
    let stem = path.file_stem()?.to_str()?.trim();
    let (key, name) = stem.split_once("-icon-service-").unwrap_or((stem, stem));
    let slug = key.to_ascii_lowercase().replace([' ', '_'], "-");
    let label = name.replace(['-', '_'], " ");
    let category = path
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .unwrap_or("Azure")
        .replace(['-', '_'], " ");
    Some((format!("azure-pack-{slug}"), label, category))
}

impl PackBuilder {
    fn accepts(&self, path: &Path) -> bool {
        icon_metadata(path).is_some_and(|(id, _, _)| !self.icons.contains_key(&id))
    }

    fn add(&mut self, path: &Path, reader: impl Read) -> Result<(), String> {
        let Some((id, label, category)) = icon_metadata(path) else {
            return Ok(());
        };
        let mut bytes = Vec::new();
        reader
            .take(MAX_ICON_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        let Some(svg) = flexuml_export::encode_cloud_icon(&bytes) else {
            self.skipped += 1;
            return Ok(());
        };
        self.artwork_bytes += svg.len();
        if self.artwork_bytes > 16 * 1024 * 1024 {
            return Err("The decoded Azure icon pack is too large.".into());
        }
        self.icons.insert(
            id.clone(),
            AzureIcon {
                id,
                label,
                category,
                svg,
            },
        );
        Ok(())
    }

    fn finish(self) -> Result<AzureIconPack, String> {
        if self.icons.is_empty() {
            return Err("No usable SVG icons were found in the selected folder or ZIP.".into());
        }
        let mut icons: Vec<_> = self.icons.into_values().collect();
        icons.sort_by(|a, b| (&a.category, &a.label).cmp(&(&b.category, &b.label)));
        Ok(AzureIconPack {
            icons,
            skipped: self.skipped,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;

    #[test]
    fn reads_svg_files_from_nested_folders() {
        let directory =
            std::env::temp_dir().join(format!("flexuml-azure-folder-{}", std::process::id()));
        let nested = directory.join("Icons").join("Compute");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(
            nested.join("10029-icon-service-Function-Apps.svg"),
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><rect width="12" height="12"/></svg>"#,
        ).unwrap();
        let result = read_azure_library(&directory);
        std::fs::remove_dir_all(directory).unwrap();
        let pack = result.unwrap();
        assert_eq!(pack.icons.len(), 1);
        assert_eq!(pack.icons[0].id, "azure-pack-10029");
        assert_eq!(pack.icons[0].category, "Compute");
    }

    #[test]
    #[ignore = "uses a local Microsoft Azure pack for manual verification"]
    fn inspect_local_azure_pack() {
        let path = std::env::var("FLEXUML_TEST_AZURE_PACK").unwrap();
        let pack = read_azure_library(Path::new(&path)).unwrap();
        eprintln!("{} usable SVGs, {} skipped", pack.icons.len(), pack.skipped);
        let output = std::env::var("FLEXUML_TEST_AZURE_OUTPUT").unwrap();
        std::fs::write(output, serde_json::to_vec(&pack.icons).unwrap()).unwrap();
    }

    #[test]
    fn reads_azure_pack_and_skips_invalid_svg() {
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        archive
            .start_file(
                "Icons/Networking/10001-icon-service-Virtual-Networks.svg",
                options,
            )
            .unwrap();
        archive.write_all(br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><circle cx="12" cy="12" r="8" fill="#0078d4"/></svg>"##).unwrap();
        archive.start_file("Icons/invalid.svg", options).unwrap();
        archive.write_all(b"not an SVG").unwrap();
        let pack = read_azure_pack(archive.finish().unwrap()).unwrap();
        assert_eq!(pack.skipped, 1);
        assert_eq!(pack.icons.len(), 1);
        let icon = &pack.icons[0];
        assert_eq!(icon.id, "azure-pack-10001");
        assert_eq!(icon.label, "Virtual Networks");
        assert_eq!(icon.category, "Networking");
    }
}
