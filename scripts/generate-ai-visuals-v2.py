#!/usr/bin/env python3
"""Gemini-first image generation with canonical character/location references and safe fallbacks."""
from __future__ import annotations

import base64
import email.utils
import hashlib
import json
import os
import pathlib
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid

SCENE = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "scenes/forged-in-code/generated-scene.json")
MIN_IMAGE_BYTES = 12_000
MAX_IMAGE_BYTES = 25_000_000
GEMINI_RETRIES = 3
RETRYABLE_HTTP = {408, 409, 425, 429, 500, 502, 503, 504}


def valid(path: pathlib.Path) -> bool:
    try:
        with path.open("rb") as handle:
            return path.stat().st_size > MIN_IMAGE_BYTES and handle.read(8) == b"\x89PNG\r\n\x1a\n"
    except OSError:
        return False


def multipart(fields: dict, files: dict):
    boundary = "----CV" + uuid.uuid4().hex
    parts = []
    for key, value in fields.items():
        parts.append(f'--{boundary}\r\nContent-Disposition: form-data; name="{key}"\r\n\r\n{value}\r\n'.encode())
    for key, (name, data, mime) in files.items():
        parts.extend([
            f'--{boundary}\r\nContent-Disposition: form-data; name="{key}"; filename="{name}"\r\nContent-Type: {mime}\r\n\r\n'.encode(),
            data, b"\r\n",
        ])
    parts.append(f"--{boundary}--\r\n".encode())
    return b"".join(parts), "multipart/form-data; boundary=" + boundary


def _reference_parts(references: list[pathlib.Path]) -> list[dict]:
    parts = []
    for index, path in enumerate(references, 1):
        if valid(path):
            parts.append({"text": f"Reference image {index}: " + ("the canonical character identity; preserve face, age, hair, skin and wardrobe." if "character" in path.name else "the canonical location; preserve architecture, geography, time of day, weather and lighting direction.")})
            parts.append({"inlineData": {"mimeType": "image/png", "data": base64.b64encode(path.read_bytes()).decode("ascii")}})
    return parts


def gemini(prompt: str, output: pathlib.Path, references: list[pathlib.Path] | None = None) -> str:
    key = os.getenv("GEMINI_API_KEY", "").strip()
    if not key:
        raise RuntimeError("Gemini key missing")
    model = os.getenv("GEMINI_IMAGE_MODEL", "gemini-2.5-flash-image").strip() or "gemini-2.5-flash-image"
    model = urllib.parse.quote(model, safe="-._")
    url = f"https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent?key={urllib.parse.quote(key, safe='')}"
    parts = [{"text": prompt + "\nGenerate one finished cinematic image. Return an image, not text-only output."}]
    parts.extend(_reference_parts(references or []))
    payload = {
        "contents": [{"role": "user", "parts": parts}],
        "generationConfig": {"responseModalities": ["TEXT", "IMAGE"]},
    }
    request = urllib.request.Request(
        url,
        data=json.dumps(payload).encode("utf-8"),
        headers={"Content-Type": "application/json", "User-Agent": "Coded-Videos/1.0"},
    )

    for attempt in range(GEMINI_RETRIES):
        try:
            with urllib.request.urlopen(request, timeout=150) as response:
                body = response.read(32 * 1024 * 1024 + 1)
            if len(body) > 32 * 1024 * 1024:
                raise RuntimeError("Gemini response exceeded the 32 MiB safety limit")
            result = json.loads(body)
            candidates = result.get("candidates") or []
            if not candidates:
                feedback = result.get("promptFeedback", {})
                raise RuntimeError("Gemini returned no image candidate" + (": " + str(feedback.get("blockReason")) if feedback else ""))
            candidate = candidates[0]
            finish = candidate.get("finishReason", "STOP")
            if finish not in ("STOP", "FINISH_REASON_UNSPECIFIED"):
                raise RuntimeError("Gemini image generation stopped: " + str(finish))
            image_data = None
            mime_type = None
            for part in candidate.get("content", {}).get("parts", []):
                if part.get("thought"):
                    continue
                inline = part.get("inlineData") or part.get("inline_data")
                if inline and inline.get("data"):
                    image_data = inline["data"]
                    mime_type = inline.get("mimeType") or inline.get("mime_type", "image/png")
                    break
            if not image_data:
                raise RuntimeError("Gemini returned text but no image data")
            if mime_type != "image/png":
                raise RuntimeError("Gemini returned unsupported image format: " + str(mime_type))
            raw = base64.b64decode(image_data, validate=True)
            if not MIN_IMAGE_BYTES < len(raw) < MAX_IMAGE_BYTES or not raw.startswith(b"\x89PNG\r\n\x1a\n"):
                raise RuntimeError("Gemini returned an invalid or unexpectedly sized PNG")
            output.write_bytes(raw)
            return "gemini"
        except urllib.error.HTTPError as error:
            detail = ""
            try:
                data = json.loads(error.read().decode("utf-8", "replace"))
                detail = str(data.get("error", {}).get("message", ""))[:240]
            except Exception:
                pass
            if error.code not in RETRYABLE_HTTP or attempt + 1 == GEMINI_RETRIES:
                raise RuntimeError(f"Gemini HTTP {error.code}" + (f": {detail}" if detail else "")) from error
            retry_after = error.headers.get("Retry-After", "")
            try:
                delay = min(20.0, max(0.0, float(retry_after))) if retry_after else min(12.0, 2.0 ** (attempt + 1))
            except ValueError:
                try:
                    parsed = email.utils.parsedate_to_datetime(retry_after).timestamp()
                    delay = min(20.0, max(0.0, parsed - time.time()))
                except Exception:
                    delay = min(12.0, 2.0 ** (attempt + 1))
            print(f"Gemini temporarily unavailable (HTTP {error.code}); retry {attempt + 2}/{GEMINI_RETRIES} in {delay:.0f}s.")
            time.sleep(delay)
        except (urllib.error.URLError, TimeoutError) as error:
            if attempt + 1 == GEMINI_RETRIES:
                raise RuntimeError("Gemini network request failed after retries") from error
            delay = min(12.0, 2.0 ** (attempt + 1))
            print(f"Gemini network timeout; retry {attempt + 2}/{GEMINI_RETRIES} in {delay:.0f}s.")
            time.sleep(delay)
    raise RuntimeError("Gemini image generation failed after retries")


def openai(prompt: str, output: pathlib.Path, references: list[pathlib.Path] | None = None) -> str:
    key = os.getenv("OPENAI_API_KEY", "").strip()
    if not key:
        raise RuntimeError("OpenAI key missing")
    fields = {"model": os.getenv("OPENAI_IMAGE_MODEL", "").strip() or "gpt-image-1",
              "prompt": prompt, "size": "1536x1024", "quality": "low", "n": "1"}
    reference = next((path for path in (references or []) if valid(path)), None)
    if reference:
        body, content_type = multipart(fields, {"image": (reference.name, reference.read_bytes(), "image/png")})
        endpoint = "/images/edits"
    else:
        body, content_type = json.dumps(fields).encode(), "application/json"
        endpoint = "/images/generations"
    base = os.getenv("OPENAI_BASE_URL", "").strip().rstrip("/") or "https://api.openai.com/v1"
    request = urllib.request.Request(base + endpoint, data=body,
        headers={"Authorization": "Bearer " + key, "Content-Type": content_type})
    with urllib.request.urlopen(request, timeout=110) as response:
        data = json.loads(response.read())
    raw = base64.b64decode(data["data"][0]["b64_json"], validate=True)
    if not MIN_IMAGE_BYTES < len(raw) < MAX_IMAGE_BYTES or not raw.startswith(b"\x89PNG\r\n\x1a\n"):
        raise RuntimeError("OpenAI image output is invalid")
    output.write_bytes(raw)
    return "openai"


def stability(prompt: str, output: pathlib.Path, references: list[pathlib.Path] | None = None) -> str:
    key = os.getenv("STABILITY_API_KEY", "").strip()
    if not key:
        raise RuntimeError("Stability key missing")
    fields = {"prompt": prompt, "output_format": "png", "aspect_ratio": "16:9"}
    reference = next((path for path in (references or []) if valid(path)), None)
    files = {}
    if reference:
        fields["strength"] = "0.62"
        files["image"] = (reference.name, reference.read_bytes(), "image/png")
    body, content_type = multipart(fields, files)
    request = urllib.request.Request("https://api.stability.ai/v2beta/stable-image/generate/ultra",
        data=body, headers={"Authorization": "Bearer " + key, "Accept": "image/*", "Content-Type": content_type})
    with urllib.request.urlopen(request, timeout=110) as response:
        raw = response.read()
    if not MIN_IMAGE_BYTES < len(raw) < MAX_IMAGE_BYTES or not raw.startswith(b"\x89PNG\r\n\x1a\n"):
        raise RuntimeError("Stability image output is invalid")
    output.write_bytes(raw)
    return "stability"


def generate(prompt: str, output: pathlib.Path, references: list[pathlib.Path] | None = None) -> str | None:
    order = [item.strip().lower() for item in
             (os.getenv("AI_IMAGE_PROVIDER_ORDER", "").strip() or "gemini,openai,stability").split(",") if item.strip()]
    providers = {"gemini": gemini, "openai": openai, "stability": stability}
    output.parent.mkdir(parents=True, exist_ok=True)
    for name in order:
        provider = providers.get(name)
        if provider is None:
            print("Unknown image provider skipped:", name)
            continue
        for attempt in range(2):
            temporary = output.with_suffix(".tmp.png")
            try:
                provider_name = provider(prompt, temporary, references)
                if not valid(temporary):
                    raise RuntimeError("provider output failed PNG validation")
                temporary.replace(output)
                print(output.name, "via", provider_name)
                return provider_name
            except Exception as error:
                temporary.unlink(missing_ok=True)
                if "key missing" in str(error).lower():
                    break
                print(name, "fallback:", type(error).__name__, str(error)[:240])
                if attempt == 0 and name != "gemini":
                    time.sleep(1)
    print("No provider succeeded; retain licensed footage/3D plate for", output.name)
    return None


def main() -> int:
    try:
        scene = json.loads(SCENE.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        print("Cannot read scene:", error, file=sys.stderr)
        return 1

    credentials = ("GEMINI_API_KEY", "OPENAI_API_KEY", "STABILITY_API_KEY")
    if not any(os.getenv(key, "").strip() for key in credentials):
        print("No AI image credentials; licensed footage and procedural 3D remain active.")
        return 0

    assets = SCENE.parent / "assets"
    references_dir = assets / "references"
    references_dir.mkdir(parents=True, exist_ok=True)
    story_data = scene.get("story", {})
    continuity = scene.get("continuity", {})
    story = str(story_data.get("prompt", ""))[:12000]
    character = str(continuity.get("character_description", story_data.get("character_description", "")))[:3000]
    location = str(continuity.get("location_description", story_data.get("location_description", "")))[:3000]
    character_ref = references_dir / "character-master.png"
    location_ref = references_dir / "location-master.png"

    if character and not valid(character_ref):
        generate("Create one canonical photorealistic character reference sheet: one person shown as a clean head portrait and full-body view on a neutral studio background. Preserve a single identity, face, age, hair, skin and wardrobe. No text. Character: " + character, character_ref)
    if location and not valid(location_ref):
        generate("Create one canonical wide cinematic location reference. Establish consistent architecture, geography, skyline, time of day, weather, materials and motivated light direction. No text. Location: " + location, location_ref)

    refs = [path for path in (character_ref, location_ref) if valid(path)]
    successes = 0
    shots = scene.get("shots", [])
    for index, shot in enumerate(shots[:8], 1):
        title = str(shot.get("title", ""))
        purpose = str(shot.get("purpose", ""))[:3000]
        identity = ("CHARACTER CONTINUITY: use the same person as reference image 1; do not invent a replacement identity. " + character) if character_ref in refs else ""
        place = ("LOCATION CONTINUITY: match the same place shown in the location reference; preserve layout, architecture, weather and light direction. " + location) if location_ref in refs else ""
        prompt = (f"Photoreal feature-film frame, wide 16:9 composition, no text, logos or UI. "
                  f"Story: {story}. Shot {index}: {title}. Purpose: {purpose}. "
                  f"{identity} {place} Cinematic low three-quarter camera, 40mm lens, motivated upper-left key light, "
                  "cool ambient fill, realistic depth, detailed materials, foreground/midground/background separation.")
        identity_hash = hashlib.sha256(json.dumps(
            [story, title, purpose, character, location, os.getenv("GEMINI_IMAGE_MODEL", "gemini-2.5-flash-image"),
             os.getenv("AI_IMAGE_PROVIDER_ORDER", "gemini,openai,stability")], ensure_ascii=False).encode()).hexdigest()[:16]
        target = assets / f"ai-shot-{index:02d}-{identity_hash}.png"
        if valid(target):
            provider_result = "cache"
        else:
            provider_result = generate(prompt, target, refs)
        if provider_result and valid(target):
            shot["asset"] = target.relative_to(SCENE.parent).as_posix()
            shot["media_type"] = "image"
            shot["ai_generated"] = True
            successes += 1
        else:
            # Keep the original licensed-footage/procedural 3D asset unchanged.
            shot.pop("ai_generated", None)

    SCENE.write_text(json.dumps(scene, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Gemini-first AI visual results: {successes}/{min(8, len(shots))}; failed shots retain their existing footage/3D fallback.")
    print("Canonical references:", "character" if valid(character_ref) else "no character", "/",
          "location" if valid(location_ref) else "no location")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
