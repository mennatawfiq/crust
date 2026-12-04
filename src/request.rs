pub fn generate_request(
    protocol: &str,
    host: &str,
    path: &str,
    body: &Option<String>,
    method: &Option<String>,
    headers: Vec<&str>,
) -> String {
    let default_method = if headers.len() > 0 {
        String::from("POST")
    } else {
        String::from("GET")
    };
    let method = &(*method.as_ref().unwrap_or(&default_method));
    let mut res = String::new();
    res += &format!("{} /{} {}\r\n", method, path, protocol);
    res += &format!("Host: {}\r\n", host);
    res += "Accept: */*\r\n";
    res += "Connection: close\r\n";

    if method == "POST" || method == "PUT" {
        if headers.len() > 0 {
            for head in headers {
                res += head;
            }
            res += "\r\n"
        } else {
            res += "Content-Type: application/json\r\n";
        }
        if let Some(data_str) = body {
            let data_bytes = data_str.as_bytes();
            res += &format!("Content-Length: {}\r\n\r\n", data_bytes.len());
            res += data_str;
            res += "\r\n";
        }
    }

    res += "\r\n";
    res
}
