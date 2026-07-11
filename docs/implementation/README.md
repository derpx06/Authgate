# Implementation Records

This directory records verified Face Unlock vertical slices as they are delivered. It is not a plan and not a chronological work diary.

Create records as `docs/implementation/<phase>/<slice>.md` using the `maintaining-faceunlock-docs` skill. A record states delivered behavior, interfaces/persistent data, security and recovery behavior, actual verification commands/results, documentation updates, limitations, and the next gate.

Status may be `planned`, `in-progress`, `verified`, or `blocked`. Only mark `verified` when the referenced tests and phase exit gate have actual passing evidence. Never include keys, biometric templates, raw frames, raw confidence scores, or secrets.
