import base64

import numpy as np
import pytest

from app.core import (
    ChallengeState,
    EnrollmentStore,
    FaceMatchService,
    InMemoryTemplateRepository,
    SensorReport,
)


def test_match_service_accepts_near_embedding_and_rejects_distant_embedding():
    repository = InMemoryTemplateRepository()
    service = FaceMatchService(repository=repository, threshold=0.65)

    service.enroll("alice", np.array([1.0, 0.0, 0.0], dtype=np.float32))

    assert service.verify("alice", np.array([0.95, 0.05, 0.0], dtype=np.float32)).matched
    assert not service.verify("alice", np.array([0.0, 1.0, 0.0], dtype=np.float32)).matched


def test_enrollment_store_replaces_existing_identity_atomically():
    repository = InMemoryTemplateRepository()
    store = EnrollmentStore(repository)

    store.save("alice", [1.0, 0.0, 0.0], source="upload")
    store.save("alice", [0.0, 1.0, 0.0], source="camera")

    record = repository.get("alice")

    assert record is not None
    assert record.source == "camera"
    assert record.embedding == [0.0, 1.0, 0.0]


def test_challenge_requires_blink_when_blink_challenge_selected():
    state = ChallengeState(kind="blink")

    assert not state.evaluate(SensorReport(blink=False, yaw_degrees=0.0, depth_ok=True)).passed
    assert state.evaluate(SensorReport(blink=True, yaw_degrees=0.0, depth_ok=True)).passed


def test_challenge_requires_head_turn_direction():
    left = ChallengeState(kind="turn_left")
    right = ChallengeState(kind="turn_right")

    assert left.evaluate(SensorReport(blink=False, yaw_degrees=-18.0, depth_ok=True)).passed
    assert not left.evaluate(SensorReport(blink=False, yaw_degrees=18.0, depth_ok=True)).passed
    assert right.evaluate(SensorReport(blink=False, yaw_degrees=18.0, depth_ok=True)).passed


def test_challenge_fails_when_depth_sensor_reports_flat_subject():
    state = ChallengeState(kind="blink", require_depth=True)

    assert not state.evaluate(SensorReport(blink=True, yaw_degrees=0.0, depth_ok=False)).passed


def test_base64_image_payload_must_be_decodable():
    payload = base64.b64encode(b"not-an-image").decode("ascii")

    from app.images import decode_data_url

    with pytest.raises(ValueError, match="not a valid image"):
        decode_data_url(f"data:image/jpeg;base64,{payload}")
