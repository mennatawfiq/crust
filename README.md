# crust

A tiny curl clone written in Rust. It speaks plain HTTP/1.1 over a raw TCP socket.

![crust demo](docs/demo.png)

## Features

- Any HTTP method via `-X` (GET, POST, PUT, DELETE, ...)
- Custom headers with `-H`
- Request body with `-d`
- Save the response to a file with `-o`

## Build

```bash
cargo build --release
```
## Usage
 
Navigate to the build output first:
 
```bash
cd target/debug
```
 
Then run:
 
```bash
./crust [OPTIONS] <url>
```

| Option | Description |
| ------ | ----------- |
| `-H`   | Custom header (`-H "Content-Type: application/json"`) |
| `-X`   | Request method (default: `GET`, or `POST` if headers are given) |
| `-d`   | Request body |
| `-o`   | Write the response to a file |

## Examples

```bash
# Simple GET
./crust http://example.com

# POST with JSON body
./crust -X POST -H "Content-Type: application/json" -d '{"name":"menna"}' http://httpbin.org/post

# DELETE
./crust -X DELETE http://httpbin.org/delete

# Save the response to a file
./crust -o response.txt http://example.com
```
