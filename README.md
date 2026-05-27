# EAF CLI

Command-line utility for managing [EAF](https://github.com/j3rr7/eaf).

> [!TIP]
> Make sure to align your workspace with the [original repo](https://github.com/j3rr7/eaf). Your `Cargo.toml` should point to the core dependency like this:
> ```toml
> eaf-core = { path = "../eaf-core" }
> ```
---

## Features

* **Fast & Flexible:** Easily handles files, nested folders. Comes with three compression modes: `fast`, `normal`, and `hard`.
* **Live Feedback:** Includes real-time progress bars tracking file count, data transferred, speed, and ETA.
* **Targeted Extraction:** Unpack specific files by their unique ID.
* **Smart Updates:** Modify or incrementally update your existing archives on the fly.

---

## Installation & Build

### Prerequisites

Ensure you have [Rust and Cargo](https://rustup.rs/) installed.

### Build from Source

To compile the release binary:

```bash
cargo build --release
```

The compiled binary will be located at `target/release/eaf` (or `eaf.exe` on Windows).

### Running Tests

Run the integration and CLI lifecycle test suite:

```bash
cargo test
```

---

## CLI Reference

### Commands

| Command | Alias | Description |
| :--- | :--- | :--- |
| `pack` | `p` | Pack a directory or file into an `.eaf` archive |
| `list` | `l` | List items and compression details in an archive |
| `unpack` | `u` | Extract some or all items from an archive |

### Global Flags

* `-v`, `--verbose`
  * Enables debug logs (`log::LevelFilter::Debug`).
  * Disables interactive progress bars to keep terminal logs clean and readable.

---

### Command Details & Examples

#### 1. Pack (`pack` / `p`)

Create a new archive or update an existing one.

```bash
eaf pack --input <PATH> [OPTIONS]
```

**Options:**
- `-i, --input <PATH>`: The source folder or file to archive. *(Required)*
- `-o, --output <PATH>`: Destination archive path. Defaults to `<INPUT_NAME>.eaf`.
- `--press <fast|normal|hard>`: Select compression level. Defaults to `normal`.

**Examples:**
```bash
# Archive a folder with default normal compression
eaf pack -i ./projects

# Archive a folder using high compression and custom name
eaf pack -i ./projects -o back_2026.eaf --press hard
```

---

#### 2. List (`list` / `l`)

Displays a table showing contents of the archive, compression savings, and folder structure.

```bash
eaf list --input <PATH>
```

**Options:**
- `-i, --input <PATH>`: Path to the archive. *(Required)*

**Example Output:**
```text
ID    Parent     Kind       Uncompressed Compressed   Ratio  Name
--------------------------------------------------------------------------------
1     0          Folder     -            -            -      projects
2     1          File       2.45 MB      1.10 MB      44.9%  projects/report.pdf
3     1          Symlink    -            -            -      projects/latest_link
--------------------------------------------------------------------------------
Summary: 1 Files | Total Uncompressed: 2.45 MB | Actual Disk Size: 1.11 MB | Ratio: 45.3% | Saved: 54.7%
```

---

#### 3. Unpack (`unpack` / `u`)

Extract files and directories from the archive.

```bash
eaf unpack --input <PATH> [OPTIONS]
```

**Options:**
- `-i, --input <PATH>`: Path to the `.eaf` archive to unpack. *(Required)*
- `-o, --output <PATH>`: Destination output directory. Defaults to the current directory (`.`). Use `-` to stream to standard output.
- `-f, --file <ID>`: Extract a specific file from the archive matching the given ID instead of extracting the entire archive.

**Examples:**
```bash
# Extract the whole archive into a folder
eaf unpack -i archive.eaf -o ./extracted_files

# Extract only a single file by its ID
eaf unpack -i archive.eaf -o ./extracted_files --file 2

# Stream file ID 2 directly to stdout or pipe to another utility
eaf unpack -i archive.eaf -o - --file 2 > output.pdf
```
