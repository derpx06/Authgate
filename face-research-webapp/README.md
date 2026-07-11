# Face Research Webapp

Local Python research demo for face enrollment, matching, browser camera capture, and liveness/sensor experiments.

This is separate from the Rust Face Unlock authentication product. It does not integrate with PAM, does not authenticate Linux sessions, and should not be treated as production security.

## Model Path

- Recognition: InsightFace `buffalo_l` through ONNX Runtime CPU.
- Liveness cues: MediaPipe Face Mesh blink and yaw estimates.
- Sensor hook: optional depth confirmation can be supplied to the challenge endpoint for RealSense/OAK-D style experiments.

InsightFace model packs may have research/non-commercial licensing constraints. Check the upstream license before any production or commercial use.

## Run

```bash
cd face-research-webapp
python3 -m venv .venv
source .venv/bin/activate
pip install -e ".[test]"
pytest
uvicorn app.main:app --reload --host 127.0.0.1 --port 8090
```

Then open `http://127.0.0.1:8090`.

The first real model run may download InsightFace model files into the normal InsightFace cache.
