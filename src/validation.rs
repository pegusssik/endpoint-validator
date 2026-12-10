use std::io;
use std::net::{AddrParseError, SocketAddr};

#[derive(Debug)]
pub enum ValidationError {
    Empty,
    ReadIO(io::Error),
    IpPortParseErr(AddrParseError),
    ZeroPort,
}

impl std::error::Error for ValidationError {}
impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(f, "пустой ввод"),
            Self::ReadIO(err) => write!(f, "проблема чтения ввода: {}", err),
            Self::IpPortParseErr(err) => {
                write!(f, "проблема парсинга ip и порта {}", err)
            }
            Self::ZeroPort => write!(f, "нулевой порт"),
        }
    }
}
impl From<io::Error> for ValidationError {
    fn from(value: io::Error) -> Self {
        Self::ReadIO(value)
    }
}
impl From<AddrParseError> for ValidationError {
    fn from(value: AddrParseError) -> Self {
        Self::IpPortParseErr(value)
    }
}

pub fn read_input(input: &mut String) -> Result<(), ValidationError> {
    io::stdin().read_line(input)?;
    Ok(())
}

pub fn validate(ip_port: &str) -> Result<SocketAddr, ValidationError> {
    let clear_ip_port = ip_port.trim();
    if !clear_ip_port.is_empty() {
        let res = clear_ip_port.parse::<SocketAddr>()?;
        //
        if res.port() == 0 {
            return Err(ValidationError::ZeroPort);
        }
        Ok(res)
    } else {
        Err(ValidationError::Empty)
    }
}
