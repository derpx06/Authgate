import base64

import cv2
import numpy as np
from fastapi.testclient import TestClient

from app.core import FaceObservation, SensorReport
from app.main import create_app


class FakeEngine:
    name = "fake"

    def observe(self, image: np.ndarray) -> FaceObservation:
        mean = float(np.mean(image))
        embedding = np.array([1.0, 0.0, 0.0], dtype=np.float32) if mean > 10 else np.array([0.0, 1.0, 0.0])
        return FaceObservation(
            embedding=embedding,
            face_count=1,
            quality=0.9,
            sensor_report=SensorReport(blink=True, yaw_degrees=0.0, depth_ok=True),
        )


def image_payload(value: int) -> str:
    image = np.full((32, 32, 3), value, dtype=np.uint8)
    ok, encoded = cv2.imencode(".jpg", image)
    assert ok
    payload = base64.b64encode(encoded.tobytes()).decode("ascii")
    return f"data:image/jpeg;base64,{payload}"


def test_enroll_then_verify_with_fake_engine():
    client = TestClient(create_app(engine=FakeEngine(), data_path=None))

    enroll = client.post("/api/enroll", json={"identity": "alice", "image": image_payload(255), "source": "test"})
    assert enroll.status_code == 200

    verify = client.post("/api/verify", json={"identity": "alice", "image": image_payload(255)})

    assert verify.status_code == 200
    assert verify.json()["matched"] is True


def test_verify_reports_not_matched_for_different_embedding():
    client = TestClient(create_app(engine=FakeEngine(), data_path=None))

    client.post("/api/enroll", json={"identity": "alice", "image": image_payload(255), "source": "test"})
    verify = client.post("/api/verify", json={"identity": "alice", "image": image_payload(0)})

    assert verify.status_code == 200
    assert verify.json()["matched"] is False


def test_engine_runtime_error_returns_json_response():
    class BrokenEngine:
        name = "broken"

        def observe(self, image: np.ndarray) -> FaceObservation:
            raise RuntimeError("model package is missing")

    client = TestClient(create_app(engine=BrokenEngine(), data_path=None))

    response = client.post("/api/enroll", json={"identity": "alice", "image": image_payload(255), "source": "test"})

    assert response.status_code == 503
    assert response.json()["detail"] == "model package is missing"
