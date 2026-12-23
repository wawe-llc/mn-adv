# WebAssembly Template (`templates/web/`)

Build the WASM bundle and copy it next to these template files:

```sh
cargo build --release -p mn-adv-engine --bin mn-adv --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir dist-web --out-name mn-adv target/wasm32-unknown-unknown/release/mn-adv.wasm
```

Then copy `templates/web/{index.html,bootstrap.js,landscape.css}` and your
project's `assets/` directory into `dist-web/` and serve over HTTP.
