import base64
import importlib.util
import json
import pathlib
import tempfile
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread

MODULE_PATH = pathlib.Path(__file__).with_name("generate-ai-visuals.py")
SPEC = importlib.util.spec_from_file_location("generate_ai_visuals", MODULE_PATH)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class ImageHandler(BaseHTTPRequestHandler):
    requests = 0
    authorization = None

    def do_POST(self):
        type(self).requests += 1
        type(self).authorization = self.headers.get("Authorization")
        length = int(self.headers.get("Content-Length", "0"))
        json.loads(self.rfile.read(length))
        image = b"\x89PNG\r\n\x1a\n" + (b"x" * 24_000)
        body = json.dumps({"data": [{"b64_json": base64.b64encode(image).decode("ascii")}]}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_args):
        pass


class GenerateVisualsTests(unittest.TestCase):
    def setUp(self):
        ImageHandler.requests = 0
        ImageHandler.authorization = None
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), ImageHandler)
        self.thread = Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.base = f"http://127.0.0.1:{self.server.server_port}/v1"
        self.temp = tempfile.TemporaryDirectory()
        self.scene_path = pathlib.Path(self.temp.name) / "scene.json"
        self.scene = {"story": {"prompt": "A quiet city"}, "shots": [{"title": "The reveal", "purpose": "A distant skyline", "asset": "licensed.mp4", "media_type": "video"}]}
        self.scene_path.write_text(json.dumps(self.scene), encoding="utf-8")

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=2)
        self.temp.cleanup()

    def test_cache_identity_includes_provider_endpoint(self):
        prompt = "same shot"
        first = MODULE.visual_cache_name(1, "model", "https://provider-a.test/v1", prompt)
        second = MODULE.visual_cache_name(1, "model", "https://provider-b.test/v1", prompt)
        self.assertNotEqual(first, second)

    def test_cache_identity_includes_model_and_shot(self):
        prompt = "same shot"
        baseline = MODULE.visual_cache_name(1, "model-a", self.base, prompt)
        self.assertNotEqual(baseline, MODULE.visual_cache_name(1, "model-b", self.base, prompt))
        self.assertNotEqual(baseline, MODULE.visual_cache_name(2, "model-a", self.base, prompt))

    def test_normalize_base_url_rejects_credentials_and_non_http(self):
        with self.assertRaises(ValueError):
            MODULE.normalize_base_url("file:///tmp/provider")
        with self.assertRaises(ValueError):
            MODULE.normalize_base_url("https://user:password@example.test/v1")

    def test_generates_and_reuses_cached_image(self):
        first = MODULE.generate(self.scene_path, "test-secret", self.base, "test-model")
        second = MODULE.generate(self.scene_path, "test-secret", self.base, "test-model")
        saved = json.loads(self.scene_path.read_text(encoding="utf-8"))
        self.assertEqual(first, 1)
        self.assertEqual(second, 1)
        self.assertEqual(ImageHandler.requests, 1)
        self.assertEqual(ImageHandler.authorization, "Bearer test-secret")
        self.assertEqual(saved["shots"][0]["media_type"], "image")
        self.assertTrue((self.scene_path.parent / saved["shots"][0]["asset"]).is_file())

    def test_missing_key_keeps_original_fallback_without_network(self):
        original = self.scene_path.read_text(encoding="utf-8")
        self.assertEqual(MODULE.generate(self.scene_path, "", self.base, "test-model"), 0)
        self.assertEqual(ImageHandler.requests, 0)
        self.assertEqual(self.scene_path.read_text(encoding="utf-8"), original)


if __name__ == "__main__":
    unittest.main()
