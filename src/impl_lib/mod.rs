use crate::Savable;
impl Savable<String> for String {
    const START_MARKER: &'static [u8] = b"__RUST_SAVABLE_MARKER__START__";
    const END_MARKER: &'static [u8] = b"__RUST_SAVABLE_MARKER__END__";
    fn to_binary(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }
    fn from_binary(data: &[u8]) -> Option<String> {
        Some(String::from_utf8_lossy(data).into_owned())
    }
}
impl Savable<String> for &str {
    const START_MARKER: &'static [u8] = b"__RUST_SAVABLE_MARKER__START__";
    const END_MARKER: &'static [u8] = b"__RUST_SAVABLE_MARKER__END__";
    fn to_binary(&self) -> Vec<u8> {
        self.as_bytes().to_vec()
    }
    fn from_binary(data: &[u8]) -> Option<String> {
        Some(String::from_utf8_lossy(data).into_owned())
    }
}
