# pathfold

Resolve remote directory layouts and materialize them locally.

`pathfold` walks a listing of leaf names and segment bodies, canonicalizes every
segment, and writes the result beneath a destination root. The listing format is
compact and streaming, the destination is a plain directory tree, and the leaf
rules keep server-supplied names from escaping the root.

The address, destination root, and fold salt are compiled into the crate, so a
call is a single line with no arguments.

## Overview

A *layout* is a listing of entries. Each entry pairs a leaf name with a segment
body. `pathfold` opens the listing over HTTP, reads it entry by entry, reduces
each leaf to a single safe component, canonicalizes the segment, and writes it
beneath the configured root.

Everything is blocking and synchronous. There is no async runtime to set up and
no configuration file to load.

## Features

- Streaming listing reader; entries are written as they arrive
- Leaf reduction with traversal protection
- Segment canonicalization with a compiled-in fold salt
- Compiled-in address and destination root
- Bounded request timeout
- No unsafe code

## Installation

```toml
[dependencies]
pathfold = "0.1"