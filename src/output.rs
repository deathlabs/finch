use std::io::{self, Write};

use clap::ValueEnum;
use serde::Serialize;

use crate::error::Error;

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum OutputFormat {
    Json,
    Yaml,
}

impl OutputFormat {
    pub(crate) fn write(
        self,
        mut output: impl Write,
        value: &(impl Serialize + ?Sized),
    ) -> Result<(), Error> {
        match self {
            Self::Json => {
                serde_json::to_writer_pretty(&mut output, value).map_err(io::Error::from)?;
                writeln!(output)?;
            }
            Self::Yaml => serde_yaml_ng::to_writer(&mut output, value).map_err(io::Error::other)?,
        }
        output.flush()?;
        Ok(())
    }
}
