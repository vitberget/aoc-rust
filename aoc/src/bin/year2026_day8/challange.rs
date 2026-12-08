pub struct Challenge<'a> {
    pub seed: &'a str,
    pub password_start: usize,
    pub password_len: usize
}
