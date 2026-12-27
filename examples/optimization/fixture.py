"""Deterministic runner for verifying model adapter plumbing without a provider."""
from pathlib import Path
import os
import sys

skill = Path(os.environ["ADLC_SKILL_PATH"]).read_text()
message = sys.stdin.read()
if message == "hello" and "Answer greetings politely." in skill:
    response = "Hello!"
elif message.startswith("Order #"):
    response = message if "Preserve order IDs exactly." in skill else message.replace("#", "")
elif "--strict" in sys.argv or "Ask for clarification on unsupported requests." in skill:
    response = "Please clarify."
else:
    response = "Unknown"
sys.stdout.write(response)
