#!/bin/bash
# Build the API documentation of swisseph3 (and swisseph3-sys) with
# cargo doc for www.astro.com/swisseph/bindings/rust/ (brief of se3work,
# /home/se3work/doc/binding_docs_brief.md, decisions of Alois 18-dec-2026).
#
# Usage: tools/build-docs.sh OUTDIR [SRCDIR]
#   OUTDIR  e.g. /wwd/swisseph/bindings/rust (its content is replaced)
#   SRCDIR  source tree to document, default: the tree of this script;
#           at a release the release clone at the release tag, e.g.
#           tools/build-docs.sh /wwd/swisseph/bindings/rust /home/projects/serust
#
# - Refuses if SRCDIR is not exactly at a tag or has local changes
#   (no documentation of unreleased states); FORCE=1 overrides this for tests.
# - Every page gets a bar "Rust binding for Swiss Ephemeris 3" with a link
#   to the overview of all bindings, /swisseph/bindings/ (rustdoc
#   --html-before-content, CSS via --html-in-header); rustdoc titles end
#   in "- Rust".
# - OUTDIR/index.htm leads to swisseph3/index.html (the top address must
#   show a page). All links are relative, so the output works under any
#   base path (wwi.astro.ch and www.astro.com).
# - OUTDIR must be empty, new, or an earlier output of this script
#   (marker file .build-docs-swisseph3); then its content is replaced.
set -e
OUT="$1"
SRC="${2:-$(cd "$(dirname "$0")/.." && pwd)}"
if [ -z "$OUT" ]; then
  echo "usage: $0 OUTDIR [SRCDIR]" >&2
  exit 1
fi
SRC=$(cd "$SRC" && pwd)
if [ ! -f "$SRC/swisseph3/Cargo.toml" ] || [ ! -f "$SRC/swisseph3-sys/libswe/swephexp.h" ]; then
  echo "$SRC is not a swisseph3 tree with the submodule swisseph3-sys/libswe" >&2
  exit 1
fi
TAG=$(git -C "$SRC" describe --tags --exact-match 2>/dev/null || true)
DIRTY=$(git -C "$SRC" status --porcelain --untracked-files=no)
if [ "$FORCE" != 1 ]; then
  if [ -z "$TAG" ]; then
    echo "$SRC is not at a release tag ($(git -C "$SRC" log --oneline -1)); aborting" >&2
    exit 1
  fi
  if [ -n "$DIRTY" ]; then
    echo "$SRC has local changes; aborting" >&2
    exit 1
  fi
fi
if [ -e "$OUT" ] && [ -n "$(ls -A "$OUT")" ] && [ ! -f "$OUT/.build-docs-swisseph3" ]; then
  echo "$OUT is not empty and not an earlier output of this script; aborting" >&2
  exit 1
fi
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$SRC/swisseph3/Cargo.toml" | head -1)
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
# Bar across the top of every page: language, version and a link back to
# the overview of all bindings (/swisseph/bindings/, the same path on
# wwi.astro.ch and www.astro.com). rustdoc lays out <body> as a flex row
# (sidebar, main); the CSS lets the bar take a row of its own above them.
cat > "$WORK/head.html" <<'EOF'
<style>
body.rustdoc{flex-wrap:wrap;}
body.rustdoc>main{flex:1 1 0;min-width:0;}
.se3-bar{flex:0 0 100%;box-sizing:border-box;display:flex;flex-wrap:wrap;justify-content:space-between;gap:4px 16px;padding:6px 14px;background:#2b4a6f;color:#fff;font:600 15px sans-serif;}
.se3-bar a{color:#fff;text-decoration:underline;font-weight:400;}
body.src .se3-bar{padding-left:56px;}
</style>
EOF
cat > "$WORK/bar.html" <<EOF
<div class="se3-bar"><span>Rust binding for Swiss Ephemeris 3 &nbsp;-&nbsp; swisseph3 $VERSION${TAG:+ ($TAG)}</span><a href="/swisseph/bindings/">All Swiss Ephemeris bindings</a></div>
EOF
# Cargo.lock is part of the release: --locked builds with it unchanged;
# the target directory is temporary, so SRCDIR is not changed
(cd "$SRC" && CARGO_TARGET_DIR="$WORK/target" \
  RUSTDOCFLAGS="--html-in-header $WORK/head.html --html-before-content $WORK/bar.html" \
  cargo doc --locked -q -p swisseph3)
DOC="$WORK/target/doc"
cat > "$DOC/index.htm" <<'EOF'
<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta http-equiv="refresh" content="0; url=swisseph3/index.html">
<title>Rust Swisseph3 - Rust binding for Swiss Ephemeris 3</title>
</head>
<body>
<p>Rust binding for Swiss Ephemeris 3: <a href="swisseph3/index.html">API documentation of the crate swisseph3</a>.</p>
</body>
</html>
EOF
# the top address shows index.htm
printf 'DirectoryIndex index.htm index.html\n' > "$DOC/.htaccess"
touch "$DOC/.build-docs-swisseph3"
# rustdoc writes a lock file for parallel builds; not needed on the web
rm -f "$DOC/.lock"
mkdir -p "$OUT"
rsync -a --delete "$DOC/" "$OUT/"
echo "built swisseph3 $VERSION ${TAG:-(no tag)} from $SRC into $OUT"
echo "size: $(du -sh --apparent-size "$OUT" | cut -f1), files: $(find "$OUT" -type f | wc -l)"
