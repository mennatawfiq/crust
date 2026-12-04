const DEFAULT_PORT: &str = "80";

pub fn parse_url(url: &String) -> (&str, String, &str) {
    let segments: Vec<&str> = url.split("://").collect();

    println!("{segments:?}");

    let mut protocol = segments.get(0).unwrap();

    if !["http", "https"].contains(protocol) {
        panic!("Protocol: {protocol} is not supported");
    }

    if protocol == &"http" {
        protocol = &"HTTP/1.1";
    } else {
        protocol = &"HTTP/2";
    }

    println!("{protocol}");

    let segment = segments.get(1).unwrap();
    if segment.len() == 0 {
        panic!("Not a valid URL");
    }

    println!("{segment}");
    let subsegments = segment.split_once('/');

    let host: &str;
    let path: &str;
    match subsegments {
        Some(res) => {
            host = res.0;
            path = res.1
        }
        None => {
            host = *segment;
            path = ""
        }
    }

    println!("{host}, {path}");

    let (hostname, port) = if host.contains(":") {
        panic!("Invalid hostname");
    } else {
        (host, DEFAULT_PORT)
    };
    let socket_addr = format!("{}:{}", hostname, port);

    (protocol, socket_addr, path)
}

pub fn parse_headers(headers: &Vec<String>) -> Vec<&str> {
    let mut headers_arr: Vec<&str> = vec![];
    if headers.len() > 0 {
        println!("{:?}", headers);
        for header in headers {
            headers_arr.push(header.as_str());
        }
        println!("{:?}", headers_arr);
    }
    headers_arr
}

pub fn parse_resp(resp: &str) -> (&str, &str) {
    let (response_header, response_data) = resp
        .split_once("\r\n\r\n")
        .expect("Error couldn't split the response");
    (response_header, response_data)
}
