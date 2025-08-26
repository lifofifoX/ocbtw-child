# OCBTW Child

A factory contract used by the OCBTW collection contract for creating individual OCBTW.

## Building

```bash
cargo build --target wasm32-unknown-unknown --release
```

The compiled WASM binary will be available in `target/wasm32-unknown-unknown/release/ocbtw_child.wasm`. 

## Deployment

```bash
oyl alkane new-contract -c ./target/alkanes/wasm32-unknown-unknown/release/ocbtw_child.wasm -data 3,333 -p bitcoin -feeRate 0.5
```

## Tracing

```bash
oyl provider alkanes --method trace -params '{"txid":"65aad90243ade83a08a6643f2d8663d6aa8e49325d3b3fc49717852efdff7a23", "vout":3}' -p oylnet
``` 