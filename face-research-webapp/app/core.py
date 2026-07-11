from __future__ import annotations

from dataclasses import dataclass, field
from datetime import datetime, timezone
from pathlib import Path
from typing import Protocol
from uuid import uuid4

import numpy as np
from pydantic import BaseModel, Field


def normalize_embedding(vector: np.ndarray) -> np.ndarray:
    array = np.asarray(vector, dtype=np.float32)
    norm = float(np.linalg.norm(array))
    if norm == 0.0:
        raise ValueError("embedding cannot be all zeros")
    return array / norm


def cosine_similarity(left: np.ndarray, right: np.ndarray) -> float:
    left_normalized = normalize_embedding(left)
    right_normalized = normalize_embedding(right)
    return float(np.dot(left_normalized, right_normalized))


class TemplateRecord(BaseModel):
    identity: str
    embedding: list[float]
    source: str
    created_at: str = Field(default_factory=lambda: datetime.now(timezone.utc).isoformat())
    record_id: str = Field(default_factory=lambda: str(uuid4()))


class TemplateRepository(Protocol):
    def save(self, record: TemplateRecord) -> None:
        ...

    def get(self, identity: str) -> TemplateRecord | None:
        ...

    def list(self) -> list[TemplateRecord]:
        ...

    def delete(self, identity: str) -> bool:
        ...


class InMemoryTemplateRepository:
    def __init__(self) -> None:
        self._records: dict[str, TemplateRecord] = {}

    def save(self, record: TemplateRecord) -> None:
        self._records[record.identity] = record

    def get(self, identity: str) -> TemplateRecord | None:
        return self._records.get(identity)

    def list(self) -> list[TemplateRecord]:
        return sorted(self._records.values(), key=lambda record: record.identity)

    def delete(self, identity: str) -> bool:
        return self._records.pop(identity, None) is not None


class JsonTemplateRepository:
    def __init__(self, path: Path) -> None:
        self.path = path
        self.path.parent.mkdir(parents=True, exist_ok=True)

    def _load_list(self) -> dict[str, TemplateRecord]:
        if not self.path.exists():
            return {}
        import json

        data = json.loads(self.path.read_text(encoding="utf-8") or "[]")
        return {item["identity"]: TemplateRecord.model_validate(item) for item in data}

    def _write_list(self, records: dict[str, TemplateRecord]) -> None:
        import json

        tmp_path = self.path.with_suffix(".tmp")
        payload = [record.model_dump() for record in sorted(records.values(), key=lambda item: item.identity)]
        tmp_path.write_text(json.dumps(payload, indent=2), encoding="utf-8")
        tmp_path.replace(self.path)

    def save(self, record: TemplateRecord) -> None:
        records = self._load_list()
        records[record.identity] = record
        self._write_list(records)

    def get(self, identity: str) -> TemplateRecord | None:
        return self._load_list().get(identity)

    def list(self) -> list[TemplateRecord]:
        return sorted(self._load_list().values(), key=lambda record: record.identity)

    def delete(self, identity: str) -> bool:
        records = self._load_list()
        existed = records.pop(identity, None) is not None
        if existed:
            self._write_list(records)
        return existed


class EnrollmentStore:
    def __init__(self, repository: TemplateRepository) -> None:
        self.repository = repository

    def save(self, identity: str, embedding: list[float] | np.ndarray, source: str) -> TemplateRecord:
        if not identity.strip():
            raise ValueError("identity is required")
        normalized = normalize_embedding(np.asarray(embedding, dtype=np.float32))
        record = TemplateRecord(identity=identity.strip(), embedding=normalized.tolist(), source=source)
        self.repository.save(record)
        return record


@dataclass(frozen=True)
class MatchResult:
    identity: str
    matched: bool
    score: float
    threshold: float


class FaceMatchService:
    def __init__(self, repository: TemplateRepository, threshold: float = 0.55) -> None:
        self.repository = repository
        self.threshold = threshold

    def enroll(self, identity: str, embedding: np.ndarray, source: str = "test") -> TemplateRecord:
        return EnrollmentStore(self.repository).save(identity, embedding, source=source)

    def verify(self, identity: str, probe_embedding: np.ndarray) -> MatchResult:
        record = self.repository.get(identity)
        if record is None:
            return MatchResult(identity=identity, matched=False, score=0.0, threshold=self.threshold)
        score = cosine_similarity(np.asarray(record.embedding, dtype=np.float32), probe_embedding)
        return MatchResult(identity=identity, matched=score >= self.threshold, score=score, threshold=self.threshold)


@dataclass(frozen=True)
class SensorReport:
    blink: bool
    yaw_degrees: float
    depth_ok: bool | None = None
    quality: float = 1.0


@dataclass(frozen=True)
class ChallengeResult:
    passed: bool
    reason: str


@dataclass(frozen=True)
class ChallengeState:
    kind: str
    require_depth: bool = False
    min_turn_degrees: float = 12.0

    def evaluate(self, report: SensorReport) -> ChallengeResult:
        if self.require_depth and report.depth_ok is not True:
            return ChallengeResult(False, "depth sensor did not confirm a 3D subject")
        if report.quality < 0.35:
            return ChallengeResult(False, "face quality is too low")
        if self.kind == "blink":
            return ChallengeResult(report.blink, "blink detected" if report.blink else "blink not detected")
        if self.kind == "turn_left":
            passed = report.yaw_degrees <= -self.min_turn_degrees
            return ChallengeResult(passed, "left turn detected" if passed else "turn farther left")
        if self.kind == "turn_right":
            passed = report.yaw_degrees >= self.min_turn_degrees
            return ChallengeResult(passed, "right turn detected" if passed else "turn farther right")
        if self.kind == "still":
            return ChallengeResult(True, "no active challenge required")
        return ChallengeResult(False, f"unknown challenge: {self.kind}")


@dataclass(frozen=True)
class FaceObservation:
    embedding: np.ndarray
    face_count: int
    quality: float
    sensor_report: SensorReport = field(default_factory=lambda: SensorReport(False, 0.0, None, 1.0))


class FaceEngine(Protocol):
    name: str

    def observe(self, image: np.ndarray) -> FaceObservation:
        ...
