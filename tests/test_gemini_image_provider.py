#!/usr/bin/env python3
import base64
import email.message
import importlib.util
import json
import os
import pathlib
import tempfile
import unittest
from unittest import mock
import urllib.error

ROOT = pathlib.Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("ai_visuals", ROOT / "scripts/generate-ai-visuals-v2.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

PNG = b"\x89PNG\r\n\x1a\n" + b"x" * 13_000


class FakeResponse:
    def __init__(self, payload):
        self.payload = payload
    def __enter__(self):
        return self
    def __exit__(self, *args):
        return False
    def read(self, *args):
        return json.dumps(self.payload).encode()


def response():
    return FakeResponse({"candidates": [{
        "finishReason": "STOP",
        "content": {"parts": [{"inlineData": {
            "mimeType": "image/png",
            "data": base64.b64encode(PNG).decode()
        }}]}
    }]})


class GeminiImageProviderTests(unittest.TestCase):
    def setUp(self):
        self.env = mock.patch.dict(os.environ, {"GEMINI_API_KEY": "test-key"}, clear=False)
        self.env.start()
        self.addCleanup(self.env.stop)

    def test_gemini_sends_image_generation_request_and_saves_png(self):
        with tempfile.TemporaryDirectory() as directory:
            output = pathlib.Path(directory) / "generated.png"
            with mock.patch.object(MODULE.urllib.request, "urlopen", return_value=response()) as request:
                provider = MODULE.gemini("A cinematic city at blue hour", output)
            self.assertEqual(provider, "gemini")
            self.assertTrue(MODULE.valid(output))
            payload = json.loads(request.call_args.args[0].data)
            self.assertEqual(payload["generationConfig"]["responseModalities"], ["TEXT", "IMAGE"])
            self.assertIn("Generate one finished cinematic image", payload["contents"][0]["parts"][0]["text"])

    def test_character_and_location_references_are_both_sent(self):
        with tempfile.TemporaryDirectory() as directory:
            character = pathlib.Path(directory) / "character-master.png"
            location = pathlib.Path(directory) / "location-master.png"
            character.write_bytes(PNG)
            location.write_bytes(PNG)
            output = pathlib.Path(directory) / "shot.png"
            with mock.patch.object(MODULE.urllib.request, "urlopen", return_value=response()) as request:
                MODULE.gemini("Keep both references consistent", output, [character, location])
            parts = json.loads(request.call_args.args[0].data)["contents"][0]["parts"]
            inline = [part["inlineData"] for part in parts if "inlineData" in part]
            self.assertEqual(len(inline), 2)
            self.assertIn("canonical character identity", parts[1]["text"])
            self.assertIn("canonical location", parts[3]["text"])

    def test_quota_rate_limit_retries_then_succeeds(self):
        headers = email.message.Message()
        headers["Retry-After"] = "0"
        limited = urllib.error.HTTPError("https://example.invalid", 429, "quota", headers, None)
        with tempfile.TemporaryDirectory() as directory:
            output = pathlib.Path(directory) / "shot.png"
            with mock.patch.object(MODULE.urllib.request, "urlopen", side_effect=[limited, response()]) as request, \
                 mock.patch.object(MODULE.time, "sleep"):
                MODULE.gemini("Retry quota response", output)
            self.assertEqual(request.call_count, 2)
            self.assertTrue(MODULE.valid(output))

    def test_non_retryable_error_fails_without_sleeping(self):
        headers = email.message.Message()
        error = urllib.error.HTTPError("https://example.invalid", 400, "bad request", headers, None)
        with tempfile.TemporaryDirectory() as directory:
            with mock.patch.object(MODULE.urllib.request, "urlopen", side_effect=error), \
                 mock.patch.object(MODULE.time, "sleep") as sleep:
                with self.assertRaisesRegex(RuntimeError, "Gemini HTTP 400"):
                    MODULE.gemini("Invalid prompt", pathlib.Path(directory) / "shot.png")
            sleep.assert_not_called()

    def test_missing_image_payload_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            empty = FakeResponse({"candidates": [{"finishReason": "STOP", "content": {"parts": [{"text": "No image"}]}}]})
            with mock.patch.object(MODULE.urllib.request, "urlopen", return_value=empty):
                with self.assertRaisesRegex(RuntimeError, "no image data"):
                    MODULE.gemini("Return an image", pathlib.Path(directory) / "shot.png")

    def test_successful_image_is_assigned_to_scene_shot(self):
        source = (ROOT / "scripts/generate-ai-visuals-v2.py").read_text()
        self.assertIn('shot["asset"] = target.relative_to(SCENE.parent).as_posix()', source)
        self.assertIn('shot["media_type"] = "image"', source)
        self.assertIn('shot["ai_generated"] = True', source)

    def test_default_provider_order_is_gemini_first(self):
        self.assertIn('"gemini,openai,stability"', (ROOT / "scripts/generate-ai-visuals-v2.py").read_text())

    def test_3d_fallback_does_not_overwrite_generated_ai_still(self):
        source = (ROOT / "scripts/apply-3d-plates.py").read_text()
        self.assertIn('if shot.get("ai_generated") and selected.is_file():', source)
        self.assertIn('shot["media_type"] = "image"', source)
        self.assertIn('preserved_ai += 1', source)


if __name__ == "__main__":
    unittest.main(verbosity=2)
