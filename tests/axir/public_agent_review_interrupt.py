"""One deterministic, local capture interruption check; no real child or signal."""
import contextlib
import importlib.util
import io
import json
from pathlib import Path
import signal
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import MagicMock, Mock, patch


def module():
    path = Path(__file__).resolve().parents[2] / "scripts" / "axir_review.py"
    spec = importlib.util.spec_from_file_location("review_under_test", path)
    review = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(review)
    return review


class InterruptTest(unittest.TestCase):
    def test_one_interruption_after_partial_stdout(self):
        review = module()
        with tempfile.TemporaryDirectory(prefix="axir-interrupt-mock-") as directory:
            parent = Path(directory).resolve()
            exe, base, delta, item = [parent / name for name in
                                      ("fake-exe", "base", "patch", "input")]
            # The executable is never launched; Popen is replaced below.
            for path in (exe, base, delta, item):
                path.write_bytes(b"{}")
            exe.chmod(0o700)
            output = parent / "output"
            output.mkdir()
            child = Mock(pid=12345)
            child.stdout.fileno.return_value = 101
            child.stderr.fileno.return_value = 102
            selector = MagicMock()
            selector.__enter__.return_value = selector
            selector.select.side_effect = [
                [(SimpleNamespace(data=0, fd=101), 1)], KeyboardInterrupt()
            ]
            signals = []
            terminated = False

            def killpg(pid, sig):
                nonlocal terminated
                self.assertEqual(pid, child.pid)
                signals.append(sig)
                if sig == signal.SIGTERM:
                    terminated = True
                elif sig == signal.SIGKILL or sig == 0:
                    # Simulated termination already observed; never a real signal.
                    raise ProcessLookupError()
                else:
                    self.fail("unexpected simulated signal")

            child.poll.side_effect = lambda: -signal.SIGTERM if terminated else None
            tool = review.Review()
            stdout, stderr = io.StringIO(), io.StringIO()
            with patch.object(review.subprocess, "Popen", return_value=child) as launch, \
                    patch.object(review.selectors, "DefaultSelector", return_value=selector), \
                    patch.object(review.os, "set_blocking") as blocking, \
                    patch.object(review.os, "read", return_value=b"{") as read, \
                    patch.object(review.os, "killpg", side_effect=killpg), \
                    contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
                result = tool.run([str(exe), str(base), str(delta), str(output), str(item)])

            self.assertEqual(result, 1)
            self.assertEqual(tool.counts, dict(attempted=1, launched=1, exited=1,
                                               captured=0, accepted=0, pairs=0, changed=0))
            launch.assert_called_once_with(
                [str(tool.w / "executable"), "axir", "validate", str(tool.w / "base.json")],
                cwd=tool.w, stdin=review.subprocess.DEVNULL,
                stdout=review.subprocess.PIPE, stderr=review.subprocess.PIPE,
                start_new_session=True, shell=False)
            self.assertEqual(blocking.call_count, 2)
            self.assertEqual(selector.select.call_count, 2)
            read.assert_called_once_with(101, 4096)
            self.assertEqual(signals, [signal.SIGTERM, 0, signal.SIGKILL, 0])
            child.stdout.close.assert_called_once_with()
            child.stderr.close.assert_called_once_with()
            self.assertEqual(stdout.getvalue(), "INCOMPLETE: " + str(tool.w) + "\n")
            self.assertEqual(stderr.getvalue(), "")
            self.assertEqual((tool.w / "call-001.stdout.bin").read_bytes(), b"{")
            self.assertEqual((tool.w / "call-001.stderr.bin").read_bytes(), b"")
            meta = dict((key, json.loads(value)) for key, value in
                        (line.split(": ", 1) for line in
                         (tool.w / "call-001.meta.txt").read_text().splitlines()))
            self.assertEqual(meta["terminal kind"], "signal")
            self.assertEqual(meta["terminal value"], int(signal.SIGTERM))
            self.assertEqual(meta["EOF"], [False, False])
            self.assertIs(meta["capture complete"], False)
            self.assertEqual(meta["capture fault"],
                             ["capture interrupted by user", "signal 15"])
            self.assertIsNone(meta["persistence fault"])
            report_lines = (tool.w / "report.txt").read_text().splitlines()
            self.assertEqual(report_lines[0], "INCOMPLETE")
            report = dict(line.split(": ", 1) for line in report_lines[2:])
            self.assertEqual(json.loads(report["faults"]),
                             ["V0: capture interrupted by user", "V0: signal 15"])
            self.assertEqual(json.loads(report["rows"]), [])
            self.assertEqual(set(p.name for p in tool.w.iterdir()), {
                "executable", "base.json", "patch.json", "input-001.json",
                "call-001.stdout.bin", "call-001.stderr.bin", "call-001.meta.txt", "report.txt"
            })
            for path in (exe, base, delta, item):
                self.assertEqual(path.read_bytes(), b"{}")


if __name__ == "__main__":
    unittest.main(verbosity=2)
