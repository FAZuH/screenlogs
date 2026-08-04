pub trait AnyhowToEyreExt<T> {
    fn into_eyre(self) -> eyre::Result<T>;
}

impl<T> AnyhowToEyreExt<T> for Result<T, anyhow::Error> {
    fn into_eyre(self) -> eyre::Result<T> {
        self.map_err(|e| eyre::eyre!(e))
    }
}
