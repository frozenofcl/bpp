# B++ Standard Library — `http`

The `http` module provides client and server APIs for networking.

---

## 1. Data Structures

### 1.1 `Request`
Represents an outgoing or incoming HTTP request:
```b++
export struct Request {
    method: string,
    url: string,
    headers: Map[string, string],
    body: string,
}
```

### 1.2 `Response`
Represents an HTTP response:
```b++
export struct Response {
    status_code: int,
    headers: Map[string, string],
    body: string,
}
```

---

## 2. Client API

### 2.1 `send`
Sends an asynchronous HTTP request.
```b++
export async fn send(req: Request) -> Result[Response, string]
```

### 2.2 `get`
Shortcut function to execute an asynchronous `GET` request.
```b++
export async fn get(url: string) -> Result[Response, string]
```

### 2.3 `post`
Shortcut function to execute an asynchronous `POST` request.
```b++
export async fn post(url: string, body: string) -> Result[Response, string]
```

---

## 3. Server API

### 3.1 `Server`
An actor that listens for and dispatches HTTP requests:
```b++
export actor Server {
    port: int
    handler: fn(Request) -> Response

    export fn new(port: int, handler: fn(Request) -> Response) -> Self
    export async fn start(mut self) -> Result[nil, string]
    export fn stop(mut self)
}
```
Example:
```b++
let server = Server(8080, |req| {
    Response {
        status_code: 200,
        headers: Map(),
        body: "Hello, World!",
    }
})
await server.start()
```
