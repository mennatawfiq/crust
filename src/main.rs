use argh::FromArgs;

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
}
