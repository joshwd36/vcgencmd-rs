use nix::ioctl_readwrite;
use std::borrow::Cow;
use std::fmt::{Arguments, Display};
use std::fs::{File, OpenOptions};
use std::io::{self, Cursor, Write};
use std::os::fd::AsRawFd;

pub mod get_throttled;
pub mod measure_clock;
pub mod measure_temp;
pub mod measure_volts;

const VCIO_IOC_MAGIC: u8 = 100;
const MAX_STRING: usize = 4 * 1024;
const GET_GENCMD_RESULT: u32 = 0x0003_0080;

const BUFFER_WORDS: usize = MAX_STRING / 4;
const MESSAGE_WORDS: usize = BUFFER_WORDS + 7;

const DEVICES: &[&str] = &["/dev/vcio_gencmd", "/dev/vcio"];

pub type Result<T> = core::result::Result<T, Error>;

ioctl_readwrite!(mailbox_property, VCIO_IOC_MAGIC, 0, *mut u8);

/// Configuration for communicating with the Raspberry Pi VideoCore.
#[derive(Debug, Clone)]
pub struct VcgencmdConfig<'a> {
    /// Device paths to try, in priority order.
    pub devices: &'a [&'a str],
}

impl Default for VcgencmdConfig<'static> {
    fn default() -> Self {
        Self { devices: DEVICES }
    }
}

/// Raspberry Pi VideoCore command interface.
#[derive(Debug)]
pub struct Vcgencmd {
    file: File,
    message: Box<[u32; MESSAGE_WORDS]>,
}

impl Vcgencmd {
    /// Create a new instance with the supplied configuration.
    pub fn new(config: VcgencmdConfig) -> Result<Self> {
        let file = Self::open_device(config)?;
        Ok(Self {
            file,
            message: Box::new([0u32; MESSAGE_WORDS]),
        })
    }

    fn open_device(config: VcgencmdConfig) -> Result<File> {
        let mut last_error = None;

        for device in config.devices {
            match OpenOptions::new().read(true).write(true).open(device) {
                Ok(file) => return Ok(file),
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.map(Error::Io).unwrap_or(Error::NoMailbox))
    }

    /// Execute a raw VideoCore command.
    ///
    /// Returns the response string from VideoCore.
    ///
    /// A non-zero VideoCore response status is returned as an error.
    pub fn command<'a>(&'a mut self, command: Arguments<'_>) -> Result<Cow<'a, str>> {
        self.message[0] = (MESSAGE_WORDS * 4) as u32; // actual size
        self.message[1] = 0; // process request

        self.message[2] = GET_GENCMD_RESULT; // the tag id
        self.message[3] = (MAX_STRING + 4) as u32; // buffer_len: response word + command/result
        self.message[4] = 0; // request_len (set to response length)
        self.message[5] = 0; // error response

        let command_buffer = get_string_buffer(&mut self.message);

        // Use a cursor to allow writing the trailing zero in the right place
        let mut cursor = Cursor::new(&mut command_buffer[..MAX_STRING]);
        cursor.write_fmt(command)?;
        cursor.write(&[0])?;

        self.message[6 + BUFFER_WORDS] = 0; // end tag

        // SAFETY: file is open and accessed exclusively, message is initialised
        unsafe {
            mailbox_property(
                self.file.as_raw_fd(),
                self.message.as_mut_ptr() as *mut *mut u8,
            )
            .map_err(|errno| io::Error::from_raw_os_error(errno as i32))?;
        }

        let status = self.message[5];

        // Response starts at word 6.
        // SAFETY: MAX_STRING <= MESSAGE_WORDS * 4 + 6, align(u8) < align(u32)
        let response_buffer = get_string_buffer(&mut self.message);

        let response_len = response_buffer
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(MAX_STRING);

        let response = String::from_utf8_lossy(&response_buffer[..response_len]);

        if status != 0 {
            return Err(Error::ResponseCode(status, response.into_owned()));
        }

        Ok(response)
    }
}

fn get_string_buffer(message: &mut [u32; MESSAGE_WORDS]) -> &mut [u8] {
    // SAFETY: MAX_STRING <= MESSAGE_WORDS * 4 + 6, align(u8) < align(u32)
    unsafe { std::slice::from_raw_parts_mut(message.as_mut_ptr().add(6) as *mut u8, MAX_STRING) }
}

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    NoMailbox,
    ResponseCode(u32, String),
    Parse(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(io) => io.fmt(f),
            Self::NoMailbox => write!(f, "no mailbox device configured"),
            Self::ResponseCode(code, response) => {
                write!(f, "vc_gencmd_read_response returned {code}: {response}")
            }
            Self::Parse(response) => write!(f, "could not parse response: {response}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use crate::{Result, Vcgencmd, VcgencmdConfig};

    #[test]
    fn basic_command() -> Result<()> {
        let mut vc = Vcgencmd::new(VcgencmdConfig::default())?;
        let response = vc.command(format_args!("measure_temp"))?;
        assert!(response.starts_with("temp="));

        Ok(())
    }

    #[test]
    fn invalid_command() -> Result<()> {
        let mut vc = Vcgencmd::new(VcgencmdConfig::default())?;
        let response = vc.command(format_args!("invalid"));
        assert_matches!(response, Err(_));

        Ok(())
    }
}
