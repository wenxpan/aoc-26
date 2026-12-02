#[cfg(test)]
pub mod test_utils {
    pub fn init() {
        let _ =
            env_logger::try_init_from_env(env_logger::Env::default().default_filter_or("debug"));
    }
}
