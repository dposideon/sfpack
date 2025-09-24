use clap::ValueEnum;
use phf::phf_map;
use std::path::PathBuf;

pub struct FileFormat {
    pub archive: ArchiveType,
    pub compression: CompressionType,
    pub inner_extension: Option<String>,
}

impl FileFormat {
    pub fn extract_from_path(path: PathBuf) -> Option<Self> {
        let mut extensions = Vec::new();
        let mut current_path = path;

        while let Some(ext) = current_path.extension() {
            extensions.push(ext.to_string_lossy().to_string());
            current_path = current_path.with_extension("");
        }

        match extensions.len() {
            0 => None,
            1 => {
                let extension = &extensions[0];
                if let Some(archive) = ARCHIVED_FILE_TYPE.get(extension.as_str()) {
                    Some(FileFormat {
                        archive: *archive,
                        compression: CompressionType::None,
                        inner_extension: None,
                    })
                } else if let Some(compressor) = COMPRESSED_FILE_TYPE.get(extension.as_str()) {
                    Some(FileFormat {
                        archive: ArchiveType::None,
                        compression: *compressor,
                        inner_extension: None,
                    })
                } else {
                    None
                }
            }
            2 => {
                let mut archive = ArchiveType::None;
                let mut compression = CompressionType::None;
                let mut inner_extension = None;

                for extension in extensions {
                    if let Some(compressor) = COMPRESSED_FILE_TYPE.get(extension.as_str()) {
                        compression = *compressor;
                        continue;
                    }

                    if let Some(archiver) = ARCHIVED_FILE_TYPE.get(extension.as_str()) {
                        archive = *archiver;
                        continue;
                    }

                    inner_extension = Some(extension);
                }

                Some(FileFormat {
                    archive,
                    compression,
                    inner_extension,
                })
            }
            _ => None,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub enum CompressionType {
    Bz2,
    Gzip,
    Lz4,
    Xz,
    None,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ArchiveType {
    Tar,
    None,
}

pub static COMPRESSED_FILE_TYPE: phf::Map<&'static str, CompressionType> = phf_map! {
    ".bz2" | ".bzip2" => CompressionType::Bz2,
    ".gz" | ".gzip" => CompressionType::Gzip,
    ".lz4" => CompressionType::Lz4,
    ".xz" => CompressionType::Xz,
};

pub static ARCHIVED_FILE_TYPE: phf::Map<&'static str, ArchiveType> = phf_map! {
    ".tar" => ArchiveType::Tar,
};
