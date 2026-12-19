use std::path::Path;

use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RoomData {
    pub files: Vec<FileSystem>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum FileSystem {
    Dir(StreamerDir),
    File(StreamerFile),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StreamerDir {
    pub name: String,
    pub files: Vec<FileSystem>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StreamerFile {
    pub name: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileChange {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Code {
    pub code: String,
    pub lang: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Room {
    pub code: String,
    pub token: String,
}

impl FileSystem {
    pub fn name(&self) -> &str {
        match self {
            FileSystem::Dir(streamer_dir) => &streamer_dir.name,
            FileSystem::File(streamer_file) => &streamer_file.name,
        }
    }

    pub fn get_mut(&mut self, path: String) -> Option<&mut FileSystem> {
        let mut cursor = self;
        for name in path.split("/").filter(|i| !i.is_empty()) {
            cursor = match cursor {
                FileSystem::Dir(streamer_dir) => {
                    streamer_dir.files.iter_mut().find(|a| a.name() == name)?
                }
                FileSystem::File(_) => return None,
            }
        }
        Some(cursor)
    }
}

impl RoomData {
    pub fn get_mut(&mut self, path: String) -> Option<&mut FileSystem> {
        let split_path: Vec<&str> = path.split("/").filter(|i| !i.is_empty()).collect();
        if let Some(f) = self.files.iter_mut().find(|a| a.name() == split_path[0]) {
            let new_path = split_path[1..].join("/");
            return f.get_mut(new_path);
        }
        None
    }

    pub fn upsert(&mut self, path: &str, content: String) {
        let mut parts: Vec<&str> = path.split('/').filter(|i| !i.is_empty()).collect();
        let Some(file_name) = parts.pop() else { return };

        let mut files = &mut self.files;
        for name in parts {
            let index = files
                .iter()
                .position(|f| matches!(f, FileSystem::Dir(d) if d.name == name))
                .unwrap_or_else(|| {
                    files.push(FileSystem::Dir(StreamerDir {
                        name: name.to_string(),
                        files: vec![],
                    }));
                    files.len() - 1
                });
            let FileSystem::Dir(dir) = &mut files[index] else {
                unreachable!()
            };
            files = &mut dir.files;
        }

        for f in files.iter_mut() {
            if let FileSystem::File(file) = f
                && file.name == file_name
            {
                file.content = content;
                return;
            }
        }
        files.push(FileSystem::File(StreamerFile {
            name: file_name.to_string(),
            content,
        }));
    }
}

#[test]
fn test_aaa() {
    let a = FileSystem::Dir(StreamerDir {
        name: "aaa".to_string(),
        files: vec![
            FileSystem::Dir(StreamerDir {
                name: "bbb".to_string(),
                files: vec![
                    FileSystem::Dir(StreamerDir {
                        name: "aaa".to_string(),
                        files: vec![],
                    }),
                    FileSystem::File(StreamerFile {
                        name: "aaa.txt".to_string(),
                        content: "aaa".to_string(),
                    }),
                ],
            }),
            FileSystem::Dir(StreamerDir {
                name: "ccc".to_string(),
                files: vec![],
            }),
            FileSystem::Dir(StreamerDir {
                name: "aaa".to_string(),
                files: vec![],
            }),
        ],
    });
    let mut root = RoomData { files: vec![a] };
    println!("{}", root.get_mut("aaa/bbb/aaa.txt".into()).unwrap().name())
}

// pub fn path_to_streamer_file(room: &mut RoomData, path: &str) {
//     let path = Path::new(path);
//     let current: &Vec<FileSystem> = &room.files;
//     for n in path.components() {
//         match n {
//             std::path::Component::Prefix(prefix_component) => unreachable!(),
//             std::path::Component::RootDir => unreachable!(),
//             std::path::Component::CurDir => {}
//             std::path::Component::ParentDir => unreachable!(),
//             std::path::Component::Normal(os_str) => {
//                 match current.iter().find(|s| match s {
//                     FileSystem::Dir(streamer_dir) => streamer_dir.name.as_str() == os_str,
//                     FileSystem::File(streamer_file) => streamer_file.name.as_str() == os_str,
//                 }) {
//                     Some(f) => match f {
//                         FileSystem::Dir(streamer_dir) => current = &mut streamer_dir.files,
//                         FileSystem::File(streamer_file) => {}
//                     },
//                     None => todo!(),
//                 }
//             }
//         }
//     }
// }
