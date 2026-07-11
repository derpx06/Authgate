from __future__ import annotations

import math
from dataclasses import dataclass

import cv2
import numpy as np

from app.core import FaceObservation, SensorReport


def _eye_aspect_ratio(points: list[tuple[float, float]]) -> float:
    vertical = np.linalg.norm(np.array(points[1]) - np.array(points[5])) + np.linalg.norm(np.array(points[2]) - np.array(points[4]))
    horizontal = np.linalg.norm(np.array(points[0]) - np.array(points[3]))
    if horizontal == 0.0:
        return 0.0
    return float(vertical / (2.0 * horizontal))


class MediaPipeSensorAnalyzer:
    def __init__(self) -> None:
        try:
            import mediapipe as mp
        except ImportError as exc:
            raise RuntimeError("mediapipe is not installed") from exc
        self._face_mesh = mp.solutions.face_mesh.FaceMesh(
            static_image_mode=True,
            max_num_faces=1,
            refine_landmarks=True,
            min_detection_confidence=0.5,
        )

    def analyze(self, image_bgr: np.ndarray, depth_ok: bool | None = None) -> SensorReport:
        rgb = cv2.cvtColor(image_bgr, cv2.COLOR_BGR2RGB)
        result = self._face_mesh.process(rgb)
        if not result.multi_face_landmarks:
            return SensorReport(blink=False, yaw_degrees=0.0, depth_ok=depth_ok, quality=0.0)
        landmarks = result.multi_face_landmarks[0].landmark
        height, width = image_bgr.shape[:2]

        def point(index: int) -> tuple[float, float]:
            landmark = landmarks[index]
            return landmark.x * width, landmark.y * height

        left_eye = [point(index) for index in [33, 160, 158, 133, 153, 144]]
        right_eye = [point(index) for index in [263, 387, 385, 362, 380, 373]]
        ear = (_eye_aspect_ratio(left_eye) + _eye_aspect_ratio(right_eye)) / 2.0
        blink = ear < 0.19

        nose_x = point(1)[0]
        face_center_x = (point(234)[0] + point(454)[0]) / 2.0
        face_width = max(abs(point(454)[0] - point(234)[0]), 1.0)
        yaw_degrees = math.degrees(math.atan2(nose_x - face_center_x, face_width / 2.0))

        return SensorReport(blink=blink, yaw_degrees=float(yaw_degrees), depth_ok=depth_ok, quality=1.0)


@dataclass
class InsightFaceEngine:
    model_name: str = "buffalo_l"
    detection_size: tuple[int, int] = (640, 640)
    use_mediapipe: bool = True

    name: str = "insightface-buffalo-l"

    def __post_init__(self) -> None:
        self._app = None
        self._sensor: MediaPipeSensorAnalyzer | None = None

    def _load(self):
        if self._app is not None:
            return self._app
        try:
            from insightface.app import FaceAnalysis
        except ImportError as exc:
            raise RuntimeError("insightface is not installed. Run `pip install -e .` in this project.") from exc
        app = FaceAnalysis(name=self.model_name, providers=["CPUExecutionProvider"])
        app.prepare(ctx_id=-1, det_size=self.detection_size)
        self._app = app
        if self.use_mediapipe:
            try:
                self._sensor = MediaPipeSensorAnalyzer()
            except RuntimeError:
                self._sensor = None
        return app

    def observe(self, image: np.ndarray) -> FaceObservation:
        app = self._load()
        faces = app.get(image)
        if len(faces) != 1:
            return FaceObservation(
                embedding=np.zeros(512, dtype=np.float32),
                face_count=len(faces),
                quality=0.0,
                sensor_report=SensorReport(blink=False, yaw_degrees=0.0, depth_ok=None, quality=0.0),
            )
        face = faces[0]
        embedding = np.asarray(face.normed_embedding, dtype=np.float32)
        quality = float(getattr(face, "det_score", 0.0))
        report = self._sensor.analyze(image) if self._sensor is not None else SensorReport(False, 0.0, None, quality)
        return FaceObservation(embedding=embedding, face_count=1, quality=quality, sensor_report=report)
