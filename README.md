# Lexpand

Small offline query expansion for command-line search. The executable is `le`.

## Download and run

Download the archive for your platform from [Releases](https://github.com/huggingai/lexpand/releases), extract it, and install:

```sh
sh install.sh
export PATH="$HOME/.local/bin:$PATH"
le PPO
le --lang zh 客户端
```

By default, keep `le` and `lexpand.lxp` in the same directory. Release archives include both files; no Python, GPU, network connection, or separate model download is needed at runtime.

The macOS executable is ad-hoc signed and is not Apple-notarized. After you choose to install it, `install.sh` removes the quarantine attribute only from the installed `le` executable. For direct use from the extracted directory, run `xattr -d com.apple.quarantine ./le` once if macOS blocks it.

The included model supports English and Chinese. Expansion is conservative: a query may return no additional terms. Review the terms for your search context.

## Use with search tools

```sh
le PPO | rg -F -f - /path/to/files
```

Output contains one complete term per line, preserving multi-word search patterns. `--lines` remains available as a compatibility flag. The same pattern list works with `grep -F -f`.

## Install on your PATH

From the extracted directory:

```sh
sh install.sh
export PATH="$HOME/.local/bin:$PATH"
le PPO
```

## Choose a model

```sh
le --model /path/to/lexpand.lxp PPO
le --model /path/to/lexpand.lxp --lang zh 客户端
```

## Usage

```text
le [--model PATH] [--lang LANG] [--lines] QUERY
```

- The original query is always returned first.
- Each complete term occupies its own line.
- Up to eight additional terms may be returned.
- `--lang` restricts lookup and expansion to one language; the default is `en`.
- Quote multi-word queries. `--lines` is accepted for compatibility.
- Unknown queries and queries without accepted neighbors are returned unchanged.
- Model path priority: `--model PATH`, then `LEXPAND_MODEL`, then `lexpand.lxp` beside the executable. An invalid explicit path returns an error.
- Errors go to stderr and return exit code 2.

## Build

Requires Rust 1.85 or later:

```sh
cargo build --release --locked
./target/release/le --help
```

To use a model from a release archive:

```sh
./target/release/le --model /path/to/lexpand.lxp PPO
```

## License

CLI source code: [MIT](LICENSE). Model artifacts and their notices are distributed separately with releases.
