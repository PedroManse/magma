use std::os::unix::ffi::OsStringExt;

#[derive(Debug)]
pub enum Error {
    ReaderError(String),
    Io(std::io::Error),
}

pub struct Source {
    pub name: String,
    pub program: String,
}

impl Source {
    pub fn execute(&self, song: &str, band: Option<&str>, limit: u8) -> Result<(), Error> {
        let mut proc = std::process::Command::new(&self.program);
        proc.env("SONG", song);
        proc.env("LIMIT", limit.to_string());
        if let Some(band) = band {
            proc.env("BAND", band);
        }
        let child = proc.spawn().map_err(Error::Io)?;
        let output = child.wait_with_output().map_err(Error::Io)?;
        let st = std::ffi::OsString::from_vec(output.stdout);
        println!("<{}>", st.display());
        todo!()
    }
}
