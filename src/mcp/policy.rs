//! Runtime guards for write and destructive operations.

use crate::config::Config;
use crate::error::TaigaError;

#[derive(Debug, Clone, Copy)]
pub struct Policy {
    pub read_only: bool,
    pub allow_destructive: bool,
}

impl Policy {
    pub fn from_config(config: &Config) -> Self {
        Self {
            read_only: config.read_only,
            allow_destructive: config.allow_destructive,
        }
    }

    /// Any mutation (create/update/vote/watch).
    pub fn ensure_write(&self) -> Result<(), TaigaError> {
        if self.read_only {
            return Err(TaigaError::policy(
                "server is read-only (TAIGA_READ_ONLY is enabled)",
            ));
        }
        Ok(())
    }

    /// Irreversible operations (delete, transfer, duplicate).
    pub fn ensure_destructive(&self) -> Result<(), TaigaError> {
        self.ensure_write()?;
        if !self.allow_destructive {
            return Err(TaigaError::policy(
                "destructive operations require TAIGA_ENABLE_DESTRUCTIVE=true",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_blocks_writes() {
        let policy = Policy {
            read_only: true,
            allow_destructive: false,
        };
        assert!(policy.ensure_write().is_err());
        assert!(policy.ensure_destructive().is_err());
    }

    #[test]
    fn destructive_requires_explicit_opt_in() {
        let policy = Policy {
            read_only: false,
            allow_destructive: false,
        };
        assert!(policy.ensure_write().is_ok());
        assert!(policy.ensure_destructive().is_err());
    }

    #[test]
    fn full_access_passes() {
        let policy = Policy {
            read_only: false,
            allow_destructive: true,
        };
        assert!(policy.ensure_write().is_ok());
        assert!(policy.ensure_destructive().is_ok());
    }
}
