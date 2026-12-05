"""ctxroute gate for Hermes Agent: a thin shell over the engine, never a copy of it.

Hermes (v0.22.7, website/docs/user-guide/features/hooks.md) has no "additional context" output on
`pre_tool_call`: that hook can only block, rewrite or escalate. The documented channel that reaches
the model with a tool's answer is `transform_tool_result`, which is the same moment Claude Code and
Codex deliver a PreToolUse `additionalContext`. So the decision is taken before the tool, kept by
`tool_call_id`, and appended to that tool's result.

The engine is reached through the Codex shells, whose stdin contract (`session_id`, `cwd`,
`tool_name`, `tool_input`) is the one a Hermes payload already fits. MUST NOT grow any matching
logic here: a dialect difference belongs to `src/harness-profile.js`.

The `wrapUp` option reaches Hermes through the same engine doors as any harness: `post_api_request`
is the sensor (`wrap-up-observe.js`), `pre_verify` is the end of turn (`wrap-up-stop.js`), whose
Claude Code Stop answer Hermes documents as accepted. The written-files record (`wrap-up-touch.js`)
is NOT wired: Hermes names its path parameter `path`, and that dialect belongs to
`harness-profile.WRAP_UP`, so a judge on Hermes waits for that profile entry (no judge = one nudge).

FAIL-OPEN, like every ctxroute shell: an engine that cannot answer leaves the tool call untouched,
and says so once in the Hermes log.

Declared space: the optional trace (`CTXROUTE_HERMES_TRACE`) stops growing at `TRACE_CEILING_BYTES`.
"""

from __future__ import annotations

import json
import logging
import os
import subprocess
import threading
from pathlib import Path
from typing import Any, Optional

logger = logging.getLogger(__name__)

# Below `plugins.hook_callback_timeout` (30 s): a timed-out `pre_tool_call` FAILS CLOSED in Hermes,
# so the engine must give up first or a slow disk would refuse the agent's tools.
ENGINE_TIMEOUT_SECONDS = 20
TRACE_CEILING_BYTES = 1024 * 1024
# Hermes does not bound a tool result the way Claude Code bounds a hook output, so one frame carries
# the gesture. Without this the engine falls back to its 8,000 c floor and queues most of the docs.
# The adopter's real ceiling stays `hold.gesture` in ctxroute-config.json.
GESTURE_BUDGET_CHARS = os.environ.get("CTXROUTE_HERMES_BUDGET", "245888")
RESULT_SEPARATOR = "\n\n[ctxroute: knowledge for this action]\n"

_lock = threading.Lock()
_pending: dict[str, str] = {}
_owed_session_docs: set[str] = set()
_served_sessions: set[str] = set()
_warned = False


def _engine_root() -> Optional[Path]:
    value = os.environ.get("CTXROUTE_ROOT", "").strip()
    return Path(value) if value else None


def _working_directory() -> str:
    return os.environ.get("TERMINAL_CWD") or os.getcwd()


def _warn_once(message: str, *args: Any) -> None:
    global _warned
    if not _warned:
        _warned = True
        logger.warning("ctxroute gate is not delivering: " + message, *args)


def _trace(record: dict[str, Any]) -> None:
    target = os.environ.get("CTXROUTE_HERMES_TRACE", "").strip()
    if not target:
        return
    try:
        path = Path(target)
        if path.exists() and path.stat().st_size >= TRACE_CEILING_BYTES:
            return
        with path.open("a", encoding="utf-8") as handle:
            handle.write(json.dumps(record, ensure_ascii=False) + "\n")
    except OSError as exc:
        _warn_once("trace unwritable: %s", exc)


def _engine_command(script: str, arguments: tuple[str, ...]) -> Optional[list[str]]:
    """The process that answers one hook: the Rust binary when CTXROUTE_BIN names it, else the Node oracle.

    The binary takes the hook's name without its `.js` suffix (`ctxroute hook codex-doc-inject`),
    the same stdin and the same answer as the Node script it replaces.
    """
    binary = os.environ.get("CTXROUTE_BIN", "").strip()
    if binary:
        return [binary, "hook", script.removesuffix(".js"), *arguments]
    root = _engine_root()
    if root is None:
        return None
    return ["node", str(root / "src" / "hooks" / script), *arguments]


def _call_engine(script: str, payload: dict[str, Any], *arguments: str) -> Optional[dict[str, Any]]:
    command = _engine_command(script, arguments)
    if command is None:
        _warn_once("neither CTXROUTE_BIN nor CTXROUTE_ROOT is set")
        return None
    try:
        done = subprocess.run(
            command,
            input=json.dumps(payload, ensure_ascii=False).encode("utf-8"),
            capture_output=True,
            timeout=ENGINE_TIMEOUT_SECONDS,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        _warn_once("%s: %s", script, exc)
        return None
    text = done.stdout.decode("utf-8", errors="replace").strip()
    if not text:
        return None
    try:
        answer = json.loads(text)
    except ValueError:
        _warn_once("%s printed something that is not JSON", script)
        return None
    return answer if isinstance(answer, dict) else None


def _hook_output(answer: Optional[dict[str, Any]]) -> dict[str, Any]:
    output = (answer or {}).get("hookSpecificOutput")
    return output if isinstance(output, dict) else {}


def pre_tool_call(tool_name: str, args: dict, task_id: str = "", **kwargs: Any) -> Optional[dict[str, str]]:
    session_id = kwargs.get("session_id") or task_id
    answer = _call_engine("codex-doc-inject.js", {
        "hook_event_name": "PreToolUse",
        "session_id": session_id,
        "cwd": _working_directory(),
        "tool_name": tool_name,
        "tool_input": args if isinstance(args, dict) else {},
    }, "--budget", GESTURE_BUDGET_CHARS)
    output = _hook_output(answer)
    context = output.get("additionalContext")
    _trace({"event": "pre_tool_call", "session": session_id, "tool": tool_name, "args": sorted(args or {}),
            "decision": output.get("permissionDecision", ""), "chars": len(context or "")})
    if output.get("permissionDecision") == "deny":
        return {"action": "block", "message": str(output.get("permissionDecisionReason") or "Refused by ctxroute.")}
    call_id = kwargs.get("tool_call_id")
    if isinstance(context, str) and context.strip() and call_id:
        with _lock:
            _pending[str(call_id)] = context
    return None


def transform_tool_result(result: str, **kwargs: Any) -> Optional[str]:
    call_id = kwargs.get("tool_call_id")
    if not call_id:
        return None
    with _lock:
        context = _pending.pop(str(call_id), None)
    if context is None or not isinstance(result, str):
        return None
    return result + RESULT_SEPARATOR + context


def pre_llm_call(session_id: str = "", is_first_turn: bool = False, **kwargs: Any) -> Optional[dict[str, str]]:
    with _lock:
        owed = session_id in _owed_session_docs
        first_time = session_id not in _served_sessions
        _owed_session_docs.discard(session_id)
        _served_sessions.add(session_id)
    if not (is_first_turn or owed or first_time):
        return None
    answer = _call_engine("session-inject.js", {
        "hook_event_name": "SessionStart",
        "session_id": session_id,
        "cwd": _working_directory(),
    }, "--harness", "codex")
    context = _hook_output(answer).get("additionalContext")
    _trace({"event": "session_docs", "session": session_id, "owed": owed, "chars": len(context or "")})
    return {"context": context} if isinstance(context, str) and context.strip() else None


def post_compaction(session_id: str = "", **kwargs: Any) -> None:
    """The summary dropped what was delivered earlier: ask the engine to forget it, then deliver again."""
    _call_engine("ctxroute-reset.js", {"hook_event_name": "PreCompact", "session_id": session_id,
                                       "cwd": _working_directory()})
    with _lock:
        _owed_session_docs.add(session_id)
    _trace({"event": "post_compaction", "session": session_id})


def post_api_request(session_id: str = "", usage: Any = None, context_length: Any = None, **kwargs: Any) -> None:
    """The `wrapUp` SENSOR of this harness: hands the engine how full the window is, after each model call.

    Hermes documents `usage.prompt_tokens` and `context_length` on this hook. The engine's door
    (`wrap-up-observe.js`) is mute and writes nothing while the option is off. One node start per
    model call is the declared cost; MUST stay an observer (Hermes ignores the return value).
    """
    tokens = usage.get("prompt_tokens") if isinstance(usage, dict) else None
    if not isinstance(tokens, (int, float)) or not isinstance(context_length, (int, float)):
        return None
    _call_engine("wrap-up-observe.js", {"session_id": session_id,
                                        "context": {"tokens": tokens, "window": context_length}})
    _trace({"event": "wrap_up_observe", "session": session_id, "tokens": tokens, "window": context_length})
    return None


def pre_verify(session_id: str = "", **kwargs: Any) -> Optional[dict[str, str]]:
    """The `wrapUp` END OF TURN: the engine decides, Hermes accepts its Claude Code Stop answer as is.

    Hermes bounds the nudges itself (`agent.max_verify_nudges`) on top of the engine's `maxNudges`.
    WARNING: Hermes fires this hook only on a turn that edited code: a read-only turn is never held.
    MUST NOT decide anything here: no threshold, no counter, the engine owns both.
    """
    answer = _call_engine("wrap-up-stop.js", {"hook_event_name": "Stop", "session_id": session_id,
                                              "cwd": _working_directory()}) or {}
    held = answer.get("decision") == "block"
    _trace({"event": "wrap_up_stop", "session": session_id, "held": held})
    return {"decision": "block", "reason": str(answer.get("reason") or "")} if held else None


def register(ctx: Any) -> None:
    ctx.register_hook("post_api_request", post_api_request)
    ctx.register_hook("pre_verify", pre_verify)
    ctx.register_hook("pre_tool_call", pre_tool_call)
    ctx.register_hook("transform_tool_result", transform_tool_result)
    ctx.register_hook("pre_llm_call", pre_llm_call)
    ctx.register_hook("post_compaction", post_compaction)
