# Greeter Sample Application

This Spin applications responds to incoming HTTP requests with a simple greeting. The applications responds to the following requests:

- `GET /hello`: with a general "Hello, from Spin!"
- `GET /hello/:name`: with a customizable greeting "Hello, {name}!". The value provided as `:name` route parameter will be URL decoded.

## Compiling the Spin application

The application itself is written in Rust, meaning that you must have Rust along with the `wasm32-wasip1` target installed on your machine. Use the `spin build` command to compile the application source code.

```bash
# Move to this folder (starting from repo root)
pushd apps/greeter

spin build

# Move back to repo root
popd
```

### Running the application on your local machine

You can test the application on your local machine by simply running `spin up`. This will launch the app (default port is `3000`).

```bash
# Move to this folder (starting from repo root)
pushd apps/greeter

spin up
```
