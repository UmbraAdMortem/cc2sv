use anyhow::Result;
use std::path::PathBuf;

pub(crate) struct Workdir {
    stack: Vec<PathBuf>,
}

impl Workdir {
    pub(crate) fn new() -> Self {
        Self { stack: Vec::new() }
    }

    pub(crate) fn push_cd(&mut self, change_dir: &PathBuf, debug: bool) -> Result<()> {
        if !change_dir.exists() {
            let absolute_workdir = std::path::absolute(change_dir)?;
            return Err(anyhow::anyhow!(
                "Workdir does not exist: {}",
                absolute_workdir.display()
            ));
        }

        let current_workdir = std::env::current_dir()?;
        std::env::set_current_dir(change_dir)?;
        self.stack.push(current_workdir);
        if debug {
            println!(
                "Working directory changed to {}",
                std::env::current_dir()?.display()
            );
        }
        Ok(())
    }

    pub(crate) fn pop_cd(&mut self, debug: bool) -> Result<()> {
        let return_dir = self
            .stack
            .last()
            .ok_or_else(|| anyhow::anyhow!("No working directory available to restore"))?;

        std::env::set_current_dir(return_dir)?;
        self.stack.pop();
        if debug {
            println!(
                "Working directory changed to {}",
                std::env::current_dir()?.display()
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Workdir;
    use std::path::PathBuf;

    #[test]
    fn test_push_cd_successfully() {
        let initial_dir = std::env::current_dir().unwrap();
        let change_dir = std::env::temp_dir().canonicalize().unwrap();

        let mut ccsv = Workdir::new();

        assert!(ccsv.push_cd(&change_dir, false).is_ok());

        assert_eq!(std::env::current_dir().unwrap(), change_dir);

        assert!(std::env::set_current_dir(initial_dir).is_ok());
    }

    #[test]
    fn test_push_cd_with_non_existant_dir() {
        let initial_dir = std::env::current_dir().unwrap();
        let change_dir = PathBuf::from("tmp");

        let mut workdir = Workdir::new();

        assert!(workdir.push_cd(&change_dir, false).is_err());

        assert_eq!(std::env::current_dir().unwrap(), initial_dir);

        assert!(std::env::set_current_dir(initial_dir).is_ok());
    }

    #[test]
    fn test_pop_cd_on_empty_stack() {
        let initial_dir = std::env::current_dir().unwrap();

        let mut workdir = Workdir::new();

        assert!(workdir.pop_cd(false).is_err());

        assert!(std::env::set_current_dir(initial_dir).is_ok());
    }

    #[test]
    fn test_pop_cd_successfully() {
        let initial_dir = std::env::current_dir().unwrap();
        let change_dir = std::env::temp_dir().canonicalize().unwrap();

        let mut workdir = Workdir::new();
        assert!(workdir.push_cd(&change_dir, false).is_ok());

        assert!(workdir.pop_cd(false).is_ok());

        assert_eq!(std::env::current_dir().unwrap(), initial_dir);

        assert!(std::env::set_current_dir(initial_dir).is_ok());
    }
}
