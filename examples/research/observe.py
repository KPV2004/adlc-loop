"""Emit observations from the actual binary, independently of the expected results."""
import json
import subprocess
import sys


def dispatch(depth):
    return json.loads(subprocess.check_output(
        [sys.argv[1], "dispatch", "--research", depth, "--json"]
    ))


print("R1", len(dispatch("deep")["spawn"]), sep="\t")
print("R2", dispatch("focused")["mode"], sep="\t")
