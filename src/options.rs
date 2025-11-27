use std::{env::Args, error::Error, fs::File};

#[derive(Debug)]
enum ReqType {
    GET,
    POST,
    PUT,
    DELETE,
    HEAD,
}

impl ReqType {
    fn as_str(&self) -> &'static str {
        match self {
            Self::GET => "GET",
            Self::POST => "POST",
            Self::PUT => "PUT",
            Self::DELETE => "DELETE",
            Self::HEAD => "HEAD",
        }
    }
}

#[derive(Debug)]
pub struct Options {
    uri: String,
    path: String,
    req_type: ReqType,
    file_out: String,
}

const NEA_ERROR: &'static str = "Not enough arguments...";
const INV_ERROR: &'static str = "Invalid arguments...";
const FLG_REP_ERROR: &'static str = "Repeated flags...";
const INV_FILE_ERROR: &'static str = "Invalid Out File...";

impl Options {
    pub fn from_args(mut args: Args) -> Result<Options, Box<dyn Error>> {
        args.next(); // Consume exe arg

        let mut options: Options = Options {
            uri: String::new(),
            path: String::from("/ls"), // TODO: Change this
            req_type: ReqType::GET,
            file_out: String::new(),
        };

        while let Some(flag) = args.next() {
            match flag.as_str() {
                "-u" => match args.next() {
                    Some(uri) => {
                        if options.uri == String::new() {
                            options.uri = uri
                        } else {
                            return Err(FLG_REP_ERROR.into());
                        }
                    }
                    None => return Err(NEA_ERROR.into()),
                },
                "-g" => options.req_type = ReqType::GET,
                "-p" => match args.next() {
                    Some(path) => {
                        if options.path == String::new() {
                            options.path = path
                        } else {
                            return Err(FLG_REP_ERROR.into());
                        }
                    }
                    None => return Err(NEA_ERROR.into()),
                },
                "-f" => match args.next() {
                    Some(file) => {
                        if options.file_out == String::new() {
                            if !std::fs::exists(&file)? {
                                options.file_out = file;
                            } else {
                                return Err(INV_FILE_ERROR.into());
                            }
                        } else {
                            return Err(FLG_REP_ERROR.into());
                        }
                    }
                    None => return Err(NEA_ERROR.into()),
                },
                _ => return Err(INV_ERROR.into()),
            }
        }

        Ok(options)
    }

    pub fn into_request(&self) -> String {
        format!(
            "{} {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.req_type.as_str(),
            self.path,
            self.uri
        )
    }

    pub fn get_uri(&self) -> &String {
        &self.uri
    }

    pub fn open_file(&self) -> Result<File, Box<dyn Error>> {
        let file: File = File::create(&self.file_out)?;

        Ok(file)
    }
}
