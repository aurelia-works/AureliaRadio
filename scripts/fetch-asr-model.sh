#!/bin/sh
# Downloads whisper.cpp's tiny English weights (75 MB) into the app's data folder and checks the hash.
set -eu
dest="$HOME/Library/Application Support/com.aurelia.radio/models"
file="$dest/ggml-tiny.en.bin"
sha=921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f
mkdir -p "$dest"

check_model() {
  printf '%s  %s\n' "$sha" "$1" | shasum -a 256 -c -
}

if [ -d "$file" ]; then
  echo "Model path is a directory: $file" >&2
  exit 1
fi

if [ -f "$file" ] && check_model "$file"; then
  exit 0
fi

# Keep an existing file intact unless a replacement has passed verification.
# A unique part file also prevents concurrent downloads clobbering each other.
part="$(mktemp "$file.part.XXXXXX")"
trap 'rm -f "$part"' EXIT
curl -fL --progress-bar -o "$part" \
  https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin
check_model "$part"
# Use rename(2), not mv: if a directory appears at the destination
# during the download, mv would put the file *inside* it and report success.
perl -e 'rename($ARGV[0], $ARGV[1]) or die "Model replacement failed: $!\n"' "$part" "$file"
