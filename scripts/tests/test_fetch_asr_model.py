"""Exercise download failure/repair with a disposable HOME and a fixed local payload."""
import hashlib
import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "fetch-asr-model.sh"
MODEL = b"local checksum fixture, not a voice model"


class ModelDownloadTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        root = Path(self.temp.name)
        self.home = root / "home"
        self.home.mkdir()
        self.model = self.home / "Library/Application Support/com.aurelia.radio/models/ggml-tiny.en.bin"
        self.fixture = root / "fixture"
        self.fixture.write_bytes(MODEL)
        self.curl_log = root / "curl.log"
        # Substitute only the checksum in the disposable script, not the production pin.
        self.script = root / SCRIPT.name
        self.script.write_text(re.sub(r"(?m)^sha=[0-9a-f]{64}$", "sha=" + hashlib.sha256(MODEL).hexdigest(),
                                      SCRIPT.read_text()))
        bindir = root / "bin"
        bindir.mkdir()
        curl = bindir / "curl"
        curl.write_text("""#!/bin/sh
set -eu
echo download >> "$CURL_LOG"
while [ "$#" -gt 0 ]; do
    if [ "$1" = -o ]; then
        cp "$FIXTURE" "$2"
        if [ -n "${LATE_DIRECTORY:-}" ]; then mkdir -p "$LATE_DIRECTORY"; fi
        exit "${CURL_EXIT:-0}"
    fi
    shift
done
exit 1
""")
        curl.chmod(0o755)
        self.env = {**os.environ, "HOME": str(self.home), "PATH": str(bindir) + os.pathsep + os.environ["PATH"],
                    "FIXTURE": str(self.fixture), "CURL_LOG": str(self.curl_log)}

    def run_script(self, **override):
        return subprocess.run(["sh", str(self.script)], env={**self.env, **override}, capture_output=True)

    def test_bad_download_leaves_no_model_or_partial(self):
        self.fixture.write_bytes(b"corrupt")
        self.assertNotEqual(0, self.run_script().returncode)
        self.assertFalse(self.model.exists())
        self.assertEqual([], list(self.model.parent.iterdir()))

    def test_interrupted_download_leaves_no_partial(self):
        self.assertNotEqual(0, self.run_script(CURL_EXIT="18").returncode)
        self.assertFalse(self.model.exists())
        self.assertEqual([], list(self.model.parent.iterdir()))

    def test_valid_download_reused_and_bad_cache_repaired(self):
        self.assertEqual(0, self.run_script().returncode)
        self.assertEqual(MODEL, self.model.read_bytes())
        self.assertEqual(0, self.run_script().returncode)
        self.assertEqual(["download"], self.curl_log.read_text().splitlines())
        self.model.write_bytes(b"old corrupt model")
        self.assertEqual(0, self.run_script().returncode)
        self.assertEqual(MODEL, self.model.read_bytes())
        self.assertEqual(["download", "download"], self.curl_log.read_text().splitlines())

    def test_model_path_directory_is_not_a_success(self):
        self.model.mkdir(parents=True)
        self.assertNotEqual(0, self.run_script().returncode)
        self.assertTrue(self.model.is_dir())
        self.assertEqual([], list(self.model.iterdir()))
        self.assertEqual([self.model], list(self.model.parent.iterdir()))

    def test_directory_appearing_during_download_is_not_a_success(self):
        self.assertNotEqual(0, self.run_script(LATE_DIRECTORY=str(self.model)).returncode)
        self.assertTrue(self.model.is_dir())
        self.assertEqual([], list(self.model.iterdir()))
        self.assertEqual([self.model], list(self.model.parent.iterdir()))

    def test_corrupt_cache_and_failed_repair_preserve_existing_file(self):
        self.model.parent.mkdir(parents=True)
        self.model.write_bytes(b"old corrupt model")
        self.fixture.write_bytes(b"corrupt download")
        self.assertNotEqual(0, self.run_script().returncode)
        self.assertEqual(b"old corrupt model", self.model.read_bytes())
        self.assertEqual([self.model], list(self.model.parent.iterdir()))


if __name__ == "__main__":
    unittest.main()
