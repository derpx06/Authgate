from __future__ import annotations

import random
from pathlib import Path

from fastapi import FastAPI, HTTPException
from fastapi.responses import FileResponse
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel, Field

from app.core import ChallengeState, EnrollmentStore, FaceEngine, FaceMatchService, InMemoryTemplateRepository, JsonTemplateRepository
from app.engines import InsightFaceEngine
from app.images import decode_data_url


class ImageRequest(BaseModel):
    identity: str = Field(min_length=1, max_length=80)
    image: str
    source: str = "camera"


class VerifyRequest(BaseModel):
    identity: str = Field(min_length=1, max_length=80)
    image: str


class ChallengeRequest(BaseModel):
    image: str
    kind: str
    require_depth: bool = False
    depth_ok: bool | None = None


def create_app(engine: FaceEngine | None = None, data_path: Path | None = Path("data/templates.json")) -> FastAPI:
    app = FastAPI(title="Face Research Webapp", version="0.1.0")
    repository = InMemoryTemplateRepository() if data_path is None else JsonTemplateRepository(data_path)
    face_engine = engine or InsightFaceEngine()
    store = EnrollmentStore(repository)
    matcher = FaceMatchService(repository=repository, threshold=0.55)
    static_dir = Path(__file__).parent / "static"

    app.mount("/static", StaticFiles(directory=static_dir), name="static")

    @app.get("/")
    def index():
        return FileResponse(static_dir / "index.html")

    @app.get("/api/health")
    def health():
        return {"engine": face_engine.name, "identities": len(repository.list())}

    @app.get("/api/identities")
    def identities():
        return [{"identity": record.identity, "source": record.source, "created_at": record.created_at} for record in repository.list()]

    @app.delete("/api/identities/{identity}")
    def delete_identity(identity: str):
        return {"deleted": repository.delete(identity)}

    @app.post("/api/enroll")
    def enroll(request: ImageRequest):
        image = _decode_or_400(request.image)
        observation = face_engine.observe(image)
        if observation.face_count != 1:
            raise HTTPException(status_code=422, detail=f"expected exactly one face, found {observation.face_count}")
        if observation.quality < 0.35:
            raise HTTPException(status_code=422, detail="face quality is too low")
        record = store.save(request.identity, observation.embedding, source=request.source)
        return {"identity": record.identity, "record_id": record.record_id, "quality": observation.quality}

    @app.post("/api/verify")
    def verify(request: VerifyRequest):
        image = _decode_or_400(request.image)
        observation = face_engine.observe(image)
        if observation.face_count != 1:
            raise HTTPException(status_code=422, detail=f"expected exactly one face, found {observation.face_count}")
        result = matcher.verify(request.identity, observation.embedding)
        return {
            "identity": result.identity,
            "matched": result.matched,
            "score": round(result.score, 4),
            "threshold": result.threshold,
            "quality": observation.quality,
            "sensor": observation.sensor_report.__dict__,
        }

    @app.post("/api/challenge/new")
    def new_challenge():
        return {"kind": random.choice(["blink", "turn_left", "turn_right"])}

    @app.post("/api/challenge/evaluate")
    def evaluate_challenge(request: ChallengeRequest):
        image = _decode_or_400(request.image)
        observation = face_engine.observe(image)
        report = observation.sensor_report
        if request.depth_ok is not None:
            report = type(report)(blink=report.blink, yaw_degrees=report.yaw_degrees, depth_ok=request.depth_ok, quality=report.quality)
        result = ChallengeState(kind=request.kind, require_depth=request.require_depth).evaluate(report)
        return {"passed": result.passed, "reason": result.reason, "sensor": report.__dict__}

    return app


def _decode_or_400(payload: str):
    try:
        return decode_data_url(payload)
    except ValueError as exc:
        raise HTTPException(status_code=400, detail=str(exc)) from exc


app = create_app()
