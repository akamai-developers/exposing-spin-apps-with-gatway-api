# Prime Numbers Sample Application

This Spin application finds prime numbers for you. The applications responds to the following requests:

- `GET /above/:number`: with the prime number higher than `:number`.
- `GET /below/:number`: with the prime number lower than `:number`.

## Compiling the Spin application

The application itself is written in Rust, meaning that you must have Rust along with the `wasm32-wasip1` target installed on your machine. Use the `spin build` command to compile the application source code.

```bash
# Move to this folder (starting from repo root)
pushd apps/prime-numbers

spin build

# Move back to repo root
popd
```

### Running the application on your local machine

You can test the application on your local machine by simply running `spin up`. This will launch the app (default port is `3000`).

```bash
# Move to this folder (starting from repo root)
pushd apps/prime-numbers

spin up
```
