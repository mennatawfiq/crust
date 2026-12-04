use argh::FromArgs;
use std::path;
use std::{
    fs::File,
    io::{Read, Write},
    net::TcpStream,
};
mod file_redirection;
mod parsers;
mod request;

#[derive(FromArgs, Debug)]
/// crust is a tiny curl clone written in rust lang
struct Args {
    /// the target url
    #[argh(positional)]
    url: String,

    /// custom headers
    #[argh(option, short = 'H')]
    headers: Vec<String>,

    /// the request method
    #[argh(option, short = 'X')]
    method: Option<String>,

    /// a request body
    #[argh(option, short = 'd')]
    body: Option<String>,

    /// redirect output to file
    #[argh(option, short = 'o')]
    file: Option<path::PathBuf>, // relative path
}

fn main() {
    let args: Args = argh::from_env();

    println!("{:?}", args);

    // parse the url: protocol, host, path. https://example.com/api
    println!("{}", args.url);
    let (protocol, socket_addr, path) = parsers::parse_url(&args.url);

    // parse the headers, if there
    let headers = parsers::parse_headers(&args.headers);

    let request = request::generate_request(
        protocol,
        &socket_addr.as_str(),
        path,
        &args.body,
        &args.method,
        headers,
    );

    println!("request: {:?}", request);

    let tcp_socket = TcpStream::connect(socket_addr);

    match tcp_socket {
        Ok(mut stream) => {
            stream
                .write_all(request.as_bytes())
                .expect("Failed to make the request");

            // initialising the buffer and reading data from the stream
            let mut buffer = [0; 1024];
            stream
                .read(&mut buffer)
                .expect("Failed to read the response");

            // converting buffer data into a UTF-8 encoded string (lossy ensures invalid data can be truncated)
            let response = String::from_utf8_lossy(&buffer[..]);

            // dividing the response headers and body
            let (response_header, response_data) = parsers::parse_resp(&response);
            let lines = response_header.split("\r\n");

            match args.file {
                Some(name) => {
                    let mut file: File = file_redirection::get_file(&name);
                    for line in lines {
                        file.write(line.as_bytes())
                            .expect("Failed to write to file");
                        file.write(b"\r\n").expect("Failed to write to file");
                    }
                    file.write(response_data.as_bytes())
                        .expect("Failed to write to file");
                }
                None => {
                    for line in lines {
                        println!("> {}", line)
                    }
                    println!("{:?}", response_data);
                }
            }
        }
        Err(e) => {
            panic!("Failed to establish connection: {}", e);
        }
    }
}
