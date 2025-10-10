use clap::ValueEnum;
use phf::phf_map;
use std::path::PathBuf;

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

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Instructions {
    Tar,
    Bzip,
    Gzip,
    Xz,
    Lz4,
    Aes256,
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

pub static INSTRUCTION_MAP: phf::Map<&'static str, Instructions> = phf_map! {
    ".bz2" | ".bzip2" => Instructions::Bzip,
    ".gz" | ".gzip" => Instructions::Gzip,
    ".lz4" => Instructions::Lz4,
    ".xz" => Instructions::Xz,
    ".tar" => Instructions::Tar,
    ".zenc" => Instructions::Aes256,
};

pub fn extension_lexer(file_path: &PathBuf) -> Option<(Vec<String>, String)> {
    let mut result = Vec::new();
    let mut basename = String::new();

    if let Some(name) = file_path.file_name().and_then(|n| n.to_str()) {
        let mut buf = String::new();

        for ch in name.chars().rev() {
            if ch == '.' {
                buf.push(ch);
                result.push(buf.chars().rev().collect());
                buf.clear();
            } else {
                buf.push(ch);
            }
        }

        basename = buf.chars().rev().collect();
    }

    Some((result, basename))
}

pub fn extenstion_parser(exts: Vec<String>) -> (Vec<Instructions>, Vec<String>) {
    let mut tokens = Vec::new();
    let mut possible_bases = Vec::new();

    for ext in exts {
        if let Some(instruction) = INSTRUCTION_MAP.get(&ext) {
            tokens.push(instruction.clone());
        } else {
            println!("Unrecognized File Format: {}", &ext);
            possible_bases.push(ext);
        }
    }

    (tokens, possible_bases)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_lex_extensions_and_basename_multi_extension() {
        let path = PathBuf::from("archive.tar.gz");
        let (exts, base) = extension_lexer(&path).expect("Should parse filename");
        assert_eq!(base, "archive");
        assert_eq!(exts, vec![".gz", ".tar"]);
    }

    #[test]
    fn test_lex_extensions_and_basename_single_extension() {
        let path = PathBuf::from("document.txt");
        let (exts, base) = extension_lexer(&path).expect("Should parse filename");
        assert_eq!(base, "document");
        assert_eq!(exts, vec![".txt"]);
    }

    #[test]
    fn test_no_extension() {
        let path = PathBuf::from("README");
        let (exts, base) = extension_lexer(&path).expect("Should parse filename");
        assert!(exts.is_empty());
        assert_eq!(base, "README");
    }

    #[test]
    fn test_hidden_file() {
        let path = PathBuf::from(".gitignore");
        let (exts, base) = extension_lexer(&path).expect("Should parse filename");
        // Depending on desired semantics, you might consider .gitignore to have no extension
        assert!(exts.is_empty());
        assert_eq!(base, ".gitignore");
    }

    //    #[test]
    // fn test_non_utf8_filename_returns_none() {
    //     // On most systems it’s tricky to create truly non‑UTF8 paths in tests,
    //     // so we simulate by creating an OsStr that isn’t valid UTF‑8.
    //     use std::ffi::OsStr;
    //     use std::os::unix::ffi::OsStrExt;
    //
    //        // Invalid UTF-8 bytes
    //        let invalid = OsStr::from_bytes(b"invalid\xFFname.txt");
    //        let path = PathBuf::from(invalid);
    //        assert!((&path).is_none());
    //    }
}
