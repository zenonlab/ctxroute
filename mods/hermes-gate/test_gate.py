"""Unit tests of the Hermes shell. The engine is faked: its decisions have their own judges."""

import importlib.util
import json
import pathlib
import subprocess
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).parent
SPEC = importlib.util.spec_from_file_location("hermes_gate", HERE / "__init__.py")
gate = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gate)


def engine_says(payload):
    text = json.dumps(payload).encode("utf-8") if payload is not None else b""
    return subprocess.CompletedProcess(args=[], returncode=0, stdout=text, stderr=b"")


class GateTest(unittest.TestCase):
    def setUp(self):
        gate._pending.clear()
        gate._owed_session_docs.clear()
        gate._served_sessions.clear()
        gate._warned = False
        patcher = mock.patch.dict("os.environ", {"CTXROUTE_ROOT": "engine"}, clear=False)
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_refusal_blocks_the_tool(self):
        answer = {"hookSpecificOutput": {"permissionDecision": "deny", "permissionDecisionReason": "no"}}
        with mock.patch.object(gate.subprocess, "run", return_value=engine_says(answer)):
            self.assertEqual(gate.pre_tool_call("terminal", {"command": "x"}, tool_call_id="1"),
                             {"action": "block", "message": "no"})

    def test_context_reaches_the_result_of_its_own_call_once(self):
        answer = {"hookSpecificOutput": {"additionalContext": "RULE"}}
        with mock.patch.object(gate.subprocess, "run", return_value=engine_says(answer)):
            self.assertIsNone(gate.pre_tool_call("read_file", {"path": "a"}, tool_call_id="7"))
        self.assertIsNone(gate.transform_tool_result("out", tool_call_id="8"))
        self.assertEqual(gate.transform_tool_result("out", tool_call_id="7"), "out" + gate.RESULT_SEPARATOR + "RULE")
        self.assertIsNone(gate.transform_tool_result("out", tool_call_id="7"))

    def test_engine_failure_leaves_the_tool_alone(self):
        with mock.patch.object(gate.subprocess, "run", side_effect=subprocess.TimeoutExpired("node", 1)):
            self.assertIsNone(gate.pre_tool_call("terminal", {"command": "x"}, tool_call_id="1"))
        self.assertEqual(gate._pending, {})

    def test_non_json_answer_leaves_the_tool_alone(self):
        broken = subprocess.CompletedProcess(args=[], returncode=0, stdout=b"oops", stderr=b"")
        with mock.patch.object(gate.subprocess, "run", return_value=broken):
            self.assertIsNone(gate.pre_tool_call("terminal", {"command": "x"}, tool_call_id="1"))

    def test_session_docs_come_once_and_return_after_compaction(self):
        answer = {"hookSpecificOutput": {"additionalContext": "SESSION"}}
        with mock.patch.object(gate.subprocess, "run", return_value=engine_says(answer)) as run:
            self.assertEqual(gate.pre_llm_call(session_id="s", is_first_turn=True), {"context": "SESSION"})
            self.assertIsNone(gate.pre_llm_call(session_id="s", is_first_turn=False))
            gate.post_compaction(session_id="s")
            self.assertEqual(gate.pre_llm_call(session_id="s", is_first_turn=False), {"context": "SESSION"})
        self.assertEqual(run.call_count, 3)

    def test_window_fill_reaches_the_engine_sensor_door(self):
        with mock.patch.object(gate.subprocess, "run", return_value=engine_says(None)) as run:
            self.assertIsNone(gate.post_api_request(session_id="s", usage={"prompt_tokens": 90000},
                                                    context_length=204800))
        self.assertTrue(run.call_args.args[0][1].endswith("wrap-up-observe.js"))
        self.assertEqual(json.loads(run.call_args.kwargs["input"]),
                         {"session_id": "s", "context": {"tokens": 90000, "window": 204800}})

    def test_a_call_without_a_measure_costs_no_engine_start(self):
        with mock.patch.object(gate.subprocess, "run", return_value=engine_says(None)) as run:
            gate.post_api_request(session_id="s", usage=None, context_length=204800)
            gate.post_api_request(session_id="s", usage={"prompt_tokens": 1}, context_length=None)
        self.assertEqual(run.call_count, 0)

    def test_end_of_turn_is_held_only_when_the_engine_refuses(self):
        refusal = {"decision": "block", "reason": "write it down", "systemMessage": "notice"}
        with mock.patch.object(gate.subprocess, "run", return_value=engine_says(refusal)) as run:
            self.assertEqual(gate.pre_verify(session_id="s", attempt=0),
                             {"decision": "block", "reason": "write it down"})
        self.assertTrue(run.call_args.args[0][1].endswith("wrap-up-stop.js"))
        self.assertEqual(json.loads(run.call_args.kwargs["input"])["hook_event_name"], "Stop")
        for quiet in (None, {"systemMessage": "notice"}):
            with mock.patch.object(gate.subprocess, "run", return_value=engine_says(quiet)):
                self.assertIsNone(gate.pre_verify(session_id="s"))

    def test_missing_engine_root_is_not_a_crash(self):
        with mock.patch.dict("os.environ", {"CTXROUTE_ROOT": "", "CTXROUTE_BIN": ""}):
            self.assertIsNone(gate.pre_tool_call("terminal", {"command": "x"}, tool_call_id="1"))

    def test_the_rust_binary_answers_when_named(self):
        with mock.patch.dict("os.environ", {"CTXROUTE_BIN": "ctxroute.exe"}):
            self.assertEqual(
                gate._engine_command("codex-doc-inject.js", ("--client",)),
                ["ctxroute.exe", "hook", "codex-doc-inject", "--client"],
            )

    def test_the_node_oracle_answers_without_the_binary(self):
        with mock.patch.dict("os.environ", {"CTXROUTE_BIN": "", "CTXROUTE_ROOT": "engine"}):
            self.assertEqual(gate._engine_command("session-inject.js", ())[0], "node")


if __name__ == "__main__":
    unittest.main()
