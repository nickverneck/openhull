"""Stage the browser host from the same Cargo package that built the WASM."""
import json
from pathlib import Path
import shutil
import subprocess

metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--manifest-path", "integrations/Cargo.toml", "--locked", "--format-version", "1",
    "--filter-platform", "wasm32-unknown-unknown",
]))
adapter, = (p for p in metadata["packages"] if p["name"] == "bevy_wxr")
source = Path(adapter["manifest_path"]).parent / "web"
output = Path("web/pkg/xr")
output.mkdir(parents=True, exist_ok=True)
for name in ("runtime.js", "blit.js"):
    shutil.copyfile(source / name, output / name)
