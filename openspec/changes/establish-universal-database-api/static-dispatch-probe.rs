pub trait MoveWords {
    fn words(&self) -> &[u16];
}
pub struct Native<'a>(pub &'a [u16]);
impl MoveWords for Native<'_> {
    #[inline] fn words(&self) -> &[u16] { self.0 }
}
#[inline] fn generic<T: MoveWords>(value: &T) -> u64 {
    value.words().iter().map(|&v| u64::from(v)).sum()
}
#[unsafe(no_mangle)]
pub fn direct(words: &[u16]) -> u64 {
    words.iter().map(|&v| u64::from(v)).sum()
}
#[unsafe(no_mangle)]
pub fn shared(words: &[u16]) -> u64 {
    generic(&Native(words))
}
