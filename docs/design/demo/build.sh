#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Builds the single self-contained index.html from src/.
set -euo pipefail
cd "$(dirname "$0")"
{
  printf '<!doctype html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n<title>Raul'"'"'s Toolbox</title>\n<style>\n'
  cat src/style.css
  printf '</style>\n</head>\n<body>\n'
  cat src/body.html
  printf '<script>\n"use strict";\n'
  for f in icons data core art pages wizard overlays lists nexus import extras game actions calm v2 filterbar mine; do cat "src/$f.js"; printf '\n'; done
  printf '</script>\n</body>\n</html>\n'
} > index.html
# the component gallery: the same CSS and the same component code, plus the gallery harness and its sections
{
  printf '<!doctype html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1">\n<title>Raul'"'"'s Toolbox components</title>\n'
  printf '<meta name="claude:search" content="A living gallery of Raul'"'"'s Toolbox UI components with every variant and state side by side: buttons, inputs, lists, groups, drag and drop, progress bars, filter bar, paginator, dialogs, and page shells.">\n<style>\n'
  # the app grid is styled on #app; the gallery's whole-window mocks use .gapp, so every #app rule applies to both.
  # calm-look.css is the calm direction's CSS scoped under .calm-look (scripts/scope-calm.js), for the Calm toggle.
  cat src/style.css src/gallery/calm-look.css | perl -pe 's/#app\b/:is(#app,.gapp)/g'
  cat src/gallery/gallery.css
  printf '</style>\n</head>\n<body>\n<div hidden><span id="tbi"></span><div id="win"></div></div><div id="app"></div>\n<script>\n"use strict";\n'
  for f in icons data core art pages wizard overlays lists nexus import extras game actions calm v2 filterbar mine; do cat "src/$f.js"; printf '\n'; done
  cat src/gallery/_harness.js; printf '\n'
  for f in src/gallery/*.js; do case "$f" in */_harness.js) ;; *) cat "$f"; printf '\n';; esac; done
  printf '</script>\n</body>\n</html>\n'
} > components.html
echo "built components.html ($(wc -c < components.html) bytes)"
echo "built index.html ($(wc -c < index.html) bytes)"
