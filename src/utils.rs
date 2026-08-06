pub trait ErrorLogExt<T, E> {
    #[allow(dead_code)]
    fn log(self, message: impl tracing::Value) -> Result<T, E>;
    fn log_with<F, D>(self, f: F) -> Result<T, E>
    where
        D: std::fmt::Display + Send + Sync + 'static,
        F: FnOnce(&E) -> D;
}

impl<T, E> ErrorLogExt<T, E> for Result<T, E> {
    /// Calls [`tracing::error`] with `message` if [`Self::Err`].
    fn log(self, message: impl tracing::Value) -> Result<T, E> {
        if self.is_err() {
            tracing::error!(message);
        }
        self
    }

    /// Calls [`tracing::error`] with return value of `f` if [`Self::Err`].
    fn log_with<F, D>(self, f: F) -> Result<T, E>
    where
        D: std::fmt::Display + Send + Sync + 'static,
        F: FnOnce(&E) -> D,
    {
        if let Err(e) = &self {
            tracing::error!("{}", f(e));
        }
        self
    }
}

pub trait ErrorIntoLogExt<T, E> {
    #[allow(dead_code)]
    fn log_into(self, message: impl tracing::Value);
    fn log_into_with<F, D>(self, f: F)
    where
        D: std::fmt::Display + Send + Sync + 'static,
        F: FnOnce(&E) -> D;
}

impl<T, E> ErrorIntoLogExt<T, E> for Result<T, E> {
    /// Calls [`tracing::error`] with `message` if [`Self::Err`], consuming self.
    fn log_into(self, message: impl tracing::Value) {
        if self.is_err() {
            tracing::error!(message);
        }
    }

    /// Calls [`tracing::error`] with return value of `f` if [`Self::Err`], consuming self.
    fn log_into_with<F, D>(self, f: F)
    where
        D: std::fmt::Display + Send + Sync + 'static,
        F: FnOnce(&E) -> D,
    {
        if let Err(e) = &self {
            tracing::error!("{}", f(e));
        }
    }
}
