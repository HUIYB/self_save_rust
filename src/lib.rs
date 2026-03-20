use std::fs;
use std::path::{Path, PathBuf};

pub mod impl_lib;
#[inline]
fn find_marker(data: &[u8], marker: &[u8]) -> Option<usize> {
    data.windows(marker.len()).rposition(|w| w == marker)
}
pub trait Savable<T> {
    const START_MARKER: &'static [u8] = b"__RUST_SAVABLE_MARKER__START__";
    const END_MARKER: &'static [u8] = b"__RUST_SAVABLE_MARKER__END__";
    fn to_binary(&self) -> Vec<u8>;
    fn from_binary(data: &[u8]) -> Option<T>;
}
pub trait SaveEx<T>: Savable<T> {
    fn save(&self, path: &Path) -> Result<(), std::io::Error>;
    fn load(path: &Path) -> Option<T>;
}
impl<T, U> SaveEx<U> for T
where
    T: Savable<U>,
{
    fn save(&self, path: &Path) -> Result<(), std::io::Error> {
        // 1. 读取原始可执行文件
        let mut exe_data = fs::read(path)?;
        if exe_data.ends_with(T::END_MARKER) {
            if let Some(pos) = find_marker(&exe_data, T::START_MARKER) {
                exe_data.truncate(pos + T::START_MARKER.len());
            } else {
                return Err(std::io::Error::other("未找到开始标签"));
            }
        } else {
            exe_data.extend_from_slice(T::START_MARKER);
        }
        exe_data.extend(self.to_binary());
        exe_data.extend_from_slice(T::END_MARKER);
        let temp_path = path.with_extension("tmp.saved");
        fs::write(&temp_path, exe_data)?;
        self_replace::self_replace(&temp_path)?;
        fs::remove_file(&temp_path)?;
        Ok(())
    }
    fn load(path: &Path) -> Option<U> {
        let data = fs::read(path).unwrap();
        if data.ends_with(T::END_MARKER) {
            let start = find_marker(&data, T::START_MARKER).unwrap() + T::START_MARKER.len();
            let end = find_marker(&data, T::END_MARKER).unwrap();
            T::from_binary(&data[start..end])
        } else {
            None
        }
    }
}
pub fn get_temp(path: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let self_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let dir = path.parent().unwrap();
    let match_str = if self_name.ends_with(".exe") {
        format!(".{}.", &self_name[..self_name.len() - 4])
    } else {
        format!(".{}", self_name)
    };
    let mut r = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with(&match_str) {
            let end = &name[match_str.len()..];
            dbg!(end);
            if let Some((s, e)) = end.split_once(".")
                && (e == "__selfdelete__.exe" || e == "__relocated__.exe")
                && s.trim().len() == 32
            {
                r.push(path);
            }
        }
    }
    Ok(r)
}
mod test {
    #[test]
    fn test_save_load() {
        use super::*;
        let path = std::env::current_exe().unwrap();
        let data = "Hello, World!";
        data.save(&path).unwrap();
        let loaded = String::load(&path).unwrap();
        assert_eq!(data, loaded);
    }
}
