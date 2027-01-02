#!/usr/bin/env python3
"""Generate optional, scene-specific stills through an OpenAI-compatible image API.

Generated files are content-addressed by the provider endpoint, model, shot index,
and complete prompt. Provider failures leave the selected licensed footage intact.
"""
from __future__ import annotations

import base64
import hashlib
import json
import os
import pathlib
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
from typing import Any

MIN_IMAGE_BYTES = 20_000
MAX_RESPONSE_BYTES = 48 * 1024 * 1024
MAX_SHOTS = 8
REQUEST_TIMEOUT_SECONDS = 100
MAX_ATTEMPTS = 2


def normalize_base_url(value: str) -> str:
    """Validate and normalize the configured API origin/path."""
    parsed = urllib.parse.urlsplit(value.strip().rstrip("/"))
    if parsed.scheme not in {"http", "https"} or not parsed.netloc:
        raise ValueError("OPENAI_BASE_URL must be an absolute HTTP(S) URL")
    if parsed.username or parsed.password or parsed.query or parsed.fragment:
        raise ValueError("OPENAI_BASE_URL must not contain credentials, a query, or a fragment")
    return urllib.parse.urlunsplit((parsed.scheme.lower(), parsed.netloc.lower(), parsed.path.rstrip("/"), "", ""))


def visual_cache_name(index: int, model: str, base_url: str, prompt: str) -> str:
    """Keep cache entries isolated between providers and model configurations."""
    identity = "\0".join((base_url, model, str(index), prompt)).encode("utf-8")
    digest = hashlib.sha256(identity).hexdigest()[:20]
    return f"ai-shot-{index:02d}-{digest}.png"


def build_prompt(scene: dict[str, Any], shot: dict[str, Any]) -> str:
    return (
        "Create a premium cinematic film still, not a poster and with absolutely no text, "
        "letters, logos, watermarks or UI. Wide landscape composition, photorealistic material "
        "detail, intentional foreground/midground/background depth, strong motivated lighting, "
        "rich but controlled contrast, natural film grain, bold composition with a clear subject. "
        f"Film concept: {scene.get('story', {}).get('prompt', '')}. "
        f"Story beat: {shot.get('title', '')}. "
        f"Visual direction: {shot.get('purpose', '')}. "
        "Make this shot visually distinct while preserving the same film's visual world."
    )


def request_image(base_url: str, model: str, prompt: str, key: str) -> bytes:
    payload = json.dumps({
        "model": model,
        "prompt": prompt,
        "size": "1536x1024",
        "quality": "low",
        "n": 1,
    }).encode("utf-8")
    request = urllib.request.Request(
        base_url + "/images/generations",
        data=payload,
        headers={
            "Authorization": "Bearer " + key,
            "Content-Type": "application/json",
            "User-Agent": "Coded-Videos/1.0",
        },
    )

    for attempt in range(MAX_ATTEMPTS):
        try:
            with urllib.request.urlopen(request, timeout=REQUEST_TIMEOUT_SECONDS) as response:
                body = response.read(MAX_RESPONSE_BYTES + 1)
            if len(body) > MAX_RESPONSE_BYTES:
                raise ValueError("image provider response exceeded the 48 MiB safety limit")
            result = json.loads(body)
            entries = result.get("data")
            encoded = entries[0].get("b64_json") if isinstance(entries, list) and entries and isinstance(entries[0], dict) else None
            if not isinstance(encoded, str) or not encoded:
                raise ValueError("image provider returned no base64 image")
            raw = base64.b64decode(encoded, validate=True)
            if len(raw) < MIN_IMAGE_BYTES:
                raise ValueError("generated image is unexpectedly small")
            return raw
        except urllib.error.HTTPError as error:
            retryable = error.code == 429 or 500 <= error.code <= 599
            if not retryable or attempt + 1 == MAX_ATTEMPTS:
                raise RuntimeError(f"image provider returned HTTP {error.code}") from error
        except (urllib.error.URLError, TimeoutError) as error:
            if attempt + 1 == MAX_ATTEMPTS:
                raise RuntimeError(f"image provider request failed: {error.reason if isinstance(error, urllib.error.URLError) else 'timed out'}") from error
        if attempt + 1 < MAX_ATTEMPTS:
            time.sleep(2 ** attempt)
    raise RuntimeError("image provider request failed after retries")


def atomic_write(path: pathlib.Path, content: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary_name = None
    try:
        with tempfile.NamedTemporaryFile(dir=path.parent, prefix=path.name + ".", suffix=".tmp", delete=False) as temporary:
            temporary_name = temporary.name
            temporary.write(content)
            temporary.flush()
            os.fsync(temporary.fileno())
        os.replace(temporary_name, path)
    finally:
        if temporary_name and os.path.exists(temporary_name):
            os.unlink(temporary_name)


def generate(scene_path: pathlib.Path, key: str, base_url: str, model: str) -> int:
    scene = json.loads(scene_path.read_text(encoding="utf-8"))
    shots = scene.get("shots")
    if not isinstance(shots, list):
        raise ValueError("scene must contain a shots array")
    if not key:
        print("AI visuals: no OPENAI_API_KEY configured; keeping selected licensed footage and procedural fallback.")
        return 0

    endpoint = normalize_base_url(base_url)
    if not model.strip():
        raise ValueError("OPENAI_IMAGE_MODEL must not be empty")
    asset_dir = scene_path.parent / "assets"
    asset_dir.mkdir(parents=True, exist_ok=True)
    success = 0

    for index, shot in enumerate(shots[:MAX_SHOTS], 1):
        if not isinstance(shot, dict):
            print(f"AI visual {index}: invalid shot entry; retaining fallback.")
            continue
        prompt = build_prompt(scene, shot)
        target = asset_dir / visual_cache_name(index, model.strip(), endpoint, prompt)
        if target.is_file() and target.stat().st_size >= MIN_IMAGE_BYTES:
            shot["asset"] = "assets/" + target.name
            shot["media_type"] = "image"
            success += 1
            continue

        try:
            raw = request_image(endpoint, model.strip(), prompt, key)
            atomic_write(target, raw)
            shot["asset"] = "assets/" + target.name
            shot["media_type"] = "image"
            success += 1
            print(f"AI visual {index}/{min(MAX_SHOTS, len(shots))} generated.")
        except Exception as error:
            # Do not print request headers, credentials, or provider response bodies.
            print(f"AI visual {index}/{min(MAX_SHOTS, len(shots))} unavailable ({error}); retaining selected footage.")

    atomic_write(scene_path, (json.dumps(scene, indent=2) + "\n").encode("utf-8"))
    print(f"AI visual generation complete: {success}/{min(MAX_SHOTS, len(shots))} scene-specific images available.")
    return success


def main(argv: list[str] | None = None) -> int:
    args = argv if argv is not None else sys.argv[1:]
    scene_path = pathlib.Path(args[0] if args else "scenes/forged-in-code/generated-scene.json")
    key = os.environ.get("OPENAI_API_KEY", "").strip()
    base_url = os.environ.get("OPENAI_BASE_URL", "https://api.openai.com/v1")
    model = os.environ.get("OPENAI_IMAGE_MODEL", "gpt-image-1").strip() or "gpt-image-1"
    try:
        generate(scene_path, key, base_url, model)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"AI visuals configuration or scene error: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
