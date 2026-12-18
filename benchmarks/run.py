"""Measure native processes outside Cargo. Run from repository root on Linux."""
import json
import os
from pathlib import Path
import subprocess
import sys

def run(binary, dest):
    with open(dest,"w") as stream,open("benchmarks/search.txt","w") if "generate" in binary else open(os.devnull,"w") as logs:
        child = subprocess.Popen([binary],stdout=stream,stderr=logs)
        _,status,stats = os.wait4(child.pid,0)
        child.returncode = os.waitstatus_to_exitcode(status)
        if child.returncode:
            sys.exit(child.returncode)
        return stats.ru_maxrss

subprocess.run(["cargo","build","--locked","--release","--example","generate"],check=True)
subprocess.run(["cargo","build","--locked","--release","--manifest-path","integrations/Cargo.toml","--example","measure"],check=True)
Path("output").mkdir(exist_ok=True)
memory={
    "measure_peak_kib": run("integrations/target/release/examples/measure","benchmarks/cpu.csv"),
    "generate_peak_kib": run("target/release/examples/generate","output/candidates.csv"),
}
Path("benchmarks/memory.json").write_text(json.dumps(memory,indent=2)+"\n")
