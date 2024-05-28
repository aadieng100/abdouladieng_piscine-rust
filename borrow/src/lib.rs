pub fn str_len<S: AsRef<str>>(s: S)   -> usize {
    s.as_ref().len()
}