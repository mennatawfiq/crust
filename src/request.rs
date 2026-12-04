pub fn generate_request(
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
    res += &format!("{} /{} HTTP/1.1\r\n", method, path);
    res += &format!("Host: {}\r\n", host);
    res += "Accept: */*\r\n";
    res += "Connection: close\r\n";

    if method != "GET" {
        for head in &headers {
            res += head;
            res += "\r\n";
        }
        if let Some(data_str) = body {
            res += &format!("Content-Length: {}\r\n\r\n", data_str.len());
            res += data_str;
        } else {
            res += "\r\n";
        }
    }

    res += "\r\n";
    res
}
