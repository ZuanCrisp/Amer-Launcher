//! larp-more-better renders its own window for its smoke test. Amer has another window, so there is nothing to render.
use anyhow::{Result, bail};
use std::path::Path;

pub fn run(_root: &Path, _out: &Path) -> Result<()> {
    bail!("--gui-smoke belongs to larp-more-better's own launcher")
}
