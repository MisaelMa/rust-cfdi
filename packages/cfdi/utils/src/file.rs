use std::path::Path;

pub fn is_path(s: &str) -> bool {
    Path::new(s).exists()
}
