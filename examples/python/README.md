# TaskDB Python Example (`uniffi`)

This directory contains the UniFFI-generated Python bindings (`taskdb_sdk.py` + `libtaskdb_sdk.so`), an example multi-instance synchronization client (`client.py`), and a local HTTP bridge (`bridge.py`) for the web UI.

## Regenerating the UniFFI Bindings

```bash
cargo build -p nyd-sdk --release
cargo run -p nyd-sdk --bin uniffi-bindgen -- generate \
    --library target/release/libtaskdb_sdk.so \
    --language python \
    --out-dir examples/python/
cp target/release/libtaskdb_sdk.so examples/python/libtaskdb_sdk.so
```

## Running Two Separate Instances Interactively

Ensure `nyd-server` is running (defaults to `http://127.0.0.1:4000`):

```bash
cargo run -p nyd-server
```

Open two terminals and launch `examples/python/client.py` in each. When `--db` / `--instance` is omitted in interactive mode, each running process automatically locks its own SQLite database file (`client-instance-1.db`, `client-instance-2.db`, etc.):

### Terminal 1 (Instance #1)
```bash
python3 examples/python/client.py
# Or explicitly: python3 examples/python/client.py --instance 1
```
Inside the REPL:
```text
taskdb[client-instance-1]> add "Replace plumbing" -d "Replace the bathroom plumbing." -p 2
taskdb[client-instance-1*1]> sync
```

### Terminal 2 (Instance #2)
```bash
python3 examples/python/client.py
# Or explicitly: python3 examples/python/client.py --instance 2
```
Inside the REPL:
```text
taskdb[client-instance-2]> sync
taskdb[client-instance-2]> edit 1 -d "Replace the bathroom plumbing before December." -s InProgress
taskdb[client-instance-2*1]> sync
```

Now run `sync` in Terminal 1 to receive the merged Automerge CRDT state.

## One-Shot CLI Commands

```bash
# Create a task on Instance 1 and sync to server
python3 examples/python/client.py -i 1 add "Write architecture RFC" -d "Initial draft" -p 1
python3 examples/python/client.py -i 1 sync

# Sync Instance 2 and list tasks
python3 examples/python/client.py -i 2 sync
python3 examples/python/client.py -i 2 list

# Automated two-instance CRDT sync & merge self-test
python3 examples/python/client.py test-two-instances
```
