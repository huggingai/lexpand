# Lexpand

Small offline query expansion for command-line search. The executable is `le`.

## Download and run

Download the archive for your platform from [Releases](https://github.com/huggingai/lexpand/releases), extract it, and run:

```sh
./le PPO
./le --lang zh "机器学习"
```

Keep `le` and `lexpand.lxp` in the same directory. Release archives include both files; no Python, GPU, network connection, or separate model download is needed at runtime.

The preview model is experimental. Expansion relevance has not passed independent acceptance testing. Review expanded terms before relying on search results.

## Use with search tools

```sh
./le --lines --lang en PPO | rg -F -f - /path/to/files
```

`--lines` preserves multi-word terms as separate search patterns. The same pattern list works with `grep -F -f`.

## Install on your PATH

From the extracted directory:

```sh
install -d "$HOME/.local/bin"
install -m 755 le "$HOME/.local/bin/le"
install -m 644 lexpand.lxp "$HOME/.local/bin/lexpand.lxp"
export PATH="$HOME/.local/bin:$PATH"
le PPO
```

## Usage

```text
le [--lang LANG] [--lines] QUERY
```

- The original query is always returned first.
- Up to eight additional terms may be returned.
- `--lang` restricts lookup and expansion to one language; the default is `en`.
- Quote multi-word queries. Use `--lines` for one complete term per output line.
- Unknown queries and queries without accepted neighbors are returned unchanged.
- Set `LEXPAND_MODEL` to use a model from another path.
- Errors go to stderr and return exit code 2.

## Build

Requires Rust 1.85 or later:

```sh
cargo build --release --locked
./target/release/le --help
```

To use a model from a release archive:

```sh
LEXPAND_MODEL=/path/to/lexpand.lxp ./target/release/le PPO
```

## License

CLI source code: [MIT](LICENSE). Model artifacts and their notices are distributed separately with releases.
