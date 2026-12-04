use argh::FromArgs;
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
    file: Option<String>,
}

fn main() {
    let args: Args = argh::from_env();

    println!("{:?}", args);

    // parse the url: protocol, host, path. https://example.com/api
    println!("{}", args.url);
    let (protocol, socket_addr, path) = parsers::parse_url(&args.url);

    // parse the headers, if there. "Authorization: Bearer token"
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
}
