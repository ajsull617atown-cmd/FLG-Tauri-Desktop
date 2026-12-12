pub const NAME: &str = "FLG_NATIVE_RUNTIME";
pub const VERSION: &str = "0.2.0";

#[derive(Debug, Clone)]
pub struct MemoryBudget {
    pub total_mb: u64,
    pub textures_mb: u64,
    pub geometry_mb: u64,
    pub audio_mb: u64,
    pub working_mb: u64,
}

impl MemoryBudget {
    pub fn validate(&self) -> Result<(), String> {
        if self.total_mb == 0 {
            return Err("Total budget must be positive".into());
        }

        let allocated = self.textures_mb
            + self.geometry_mb
            + self.audio_mb
            + self.working_mb;

        if allocated > self.total_mb {
            return Err(format!(
                "Allocation {} exceeds budget {}",
                allocated, self.total_mb
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub application: String,
    pub api_major: u32,
    pub api_minor: u32,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            application: "FLG Forge".into(),
            api_major: 1,
            api_minor: 0,
        }
    }
}

pub fn identity() -> String {
    format!("{} {}", NAME, VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_identity() {
        assert!(identity().contains("FLG_NATIVE_RUNTIME"));
    }

    #[test]
    fn default_configuration() {
        let c = RuntimeConfig::default();
        assert_eq!(c.api_major, 1);
    }

    #[test]
    fn accepts_valid_memory_budget() {
        let b = MemoryBudget {
            total_mb: 512,
            textures_mb: 192,
            geometry_mb: 96,
            audio_mb: 32,
            working_mb: 128,
        };
        assert!(b.validate().is_ok());
    }

    #[test]
    fn rejects_overallocated_memory() {
        let b = MemoryBudget {
            total_mb: 512,
            textures_mb: 300,
            geometry_mb: 200,
            audio_mb: 32,
            working_mb: 128,
        };
        assert!(b.validate().is_err());
    }
}
