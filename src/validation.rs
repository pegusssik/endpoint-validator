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
        if res.port() == 0 {
            return Err(ValidationError::ZeroPort);
        }
        Ok(res)
    } else {
        Err(ValidationError::Empty)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn check_empty_input() {
        assert!(matches!(validate(""), Err(ValidationError::Empty)));
        assert!(matches!(validate("   "), Err(ValidationError::Empty)));
    }

    #[test]
    fn check_zero_port() {
        assert!(matches!(
            validate("127.0.0.1:0"),
            Err(ValidationError::ZeroPort)
        ));
        assert!(matches!(
            validate("[::1]:0"),
            Err(ValidationError::ZeroPort)
        ));
    }

    #[test]
    fn check_invalid_format() {
        assert!(matches!(
            validate("abc"),
            Err(ValidationError::IpPortParseErr(_))
        ));

        assert!(matches!(
            validate("9.3.8.500:80"),
            Err(ValidationError::IpPortParseErr(_))
        ));

        assert!(matches!(
            validate("8.8.8.8:70000"),
            Err(ValidationError::IpPortParseErr(_))
        ));

        assert!(matches!(
            validate("[::b]:80000"),
            Err(ValidationError::IpPortParseErr(_))
        ));

        assert!(matches!(
            validate("[::g]:8080"),
            Err(ValidationError::IpPortParseErr(_))
        ));
    }

    #[test]
    fn check_port() {
        assert_eq!(validate("127.0.0.1:443").unwrap().port(), 443);
    }
}
