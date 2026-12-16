"""Build a `.px` / `# coding: jsx` module into a `velo_ast::View` payload."""

from __future__ import annotations

import json
import sys
import types
from collections.abc import Iterable, Mapping
from pathlib import Path
from typing import Any

from .ast import (
    AST_VERSION,
    ComponentRef,
    Expr,
    For,
    Show,
    VeloError,
    VNode,
    _declare_handler,
    _ensure_signal,
    current_context,
    reset_context,
    to_node,
    value_json,
)
from .jsx import jsx as _velo_jsx


def _walk(value: Any):
    if isinstance(value, dict):
        yield value
        for item in value.values():
            yield from _walk(item)
    elif isinstance(value, (list, tuple)):
        for item in value:
            yield from _walk(item)


def _declarations(value: Any) -> tuple[list[str], list[str], list[str]]:
    reads: list[str] = []
    writes: list[str] = []
    calls: list[str] = []

    for item in _walk(value):
        if item.get("e") == "Signal":
            signal_id = item.get("v", {}).get("id")
            if signal_id and signal_id not in reads:
                reads.append(signal_id)
        op = item.get("op")
        payload = item.get("v")
        if isinstance(payload, dict):
            if op in {"Set", "Update", "Toggle", "Push", "Clear"}:
                target = payload.get("target")
                if target and target not in writes:
                    writes.append(target)
            elif op == "Call":
                handler = payload.get("handler")
                if handler and handler not in calls:
                    calls.append(handler)

    return reads, writes, calls


def build_view(
    name: str,
    root: Any,
    *,
    payload: Mapping[str, Any] | None = None,
) -> dict[str, Any]:
    """Serialize a root value into the exact `View` JSON `velo_ast` expects."""

    root_node = to_node(root)
    ctx = current_context()

    reads, writes, calls = _declarations(root_node.to_json())
    for handler in ctx.handlers.values():
        if handler.get("writes"):
            writes.append(handler["writes"])
        route = handler.get("server")
        if route:
            route_reads, route_writes, route_calls = _declarations(route)
            reads.extend(route_reads)
            writes.extend(route_writes)
            calls.extend(route_calls)

    for signal_id in dict.fromkeys(reads + writes):
        _ensure_signal(signal_id)
    for handler_id in dict.fromkeys(calls):
        _declare_handler(handler_id)

    combined_payload = dict(ctx.payload)
    if payload:
        combined_payload.update(payload)

    return {
        "version": AST_VERSION,
        "name": name,
        "root": root_node.to_json(),
        "signals": list(ctx.signals.values()),
        "handlers": list(ctx.handlers.values()),
        "payload": {
            str(key): value_json(value) for key, value in combined_payload.items()
        },
    }


def _resolve(module: types.ModuleType, entry: str) -> Any:
    target: Any = module
    for part in entry.split("."):
        if not hasattr(target, part):
            raise AttributeError(
                f"entry {entry!r} not found on module {module.__name__!r}"
            )
        target = getattr(target, part)
    return target


def load_module(path: Path) -> types.ModuleType:
    """Transpile and execute one entry file, registering PyJSX's import hook."""

    import pyjsx  # type: ignore[import-not-found]
    import pyjsx.auto_setup  # type: ignore[import-not-found]

    path = path.resolve()
    source = path.read_text(encoding="utf-8")
    code = pyjsx.transpile(source)

    module_name = f"_velo_pyjsx_{abs(hash(path)):x}"
    module = types.ModuleType(module_name)
    module.__file__ = str(path)
    module.__package__ = ""
    module.__dict__["jsx"] = _velo_jsx
    sys.modules[module_name] = module

    directory = str(path.parent)
    inserted = directory not in sys.path
    if inserted:
        sys.path.insert(0, directory)
    try:
        exec(compile(code, str(path), "exec"), module.__dict__)  # noqa: S102
        if module.__dict__.get("jsx") is not _velo_jsx:
            raise VeloError(
                "this module replaced `jsx`; import it from velo_pyjsx, not pyjsx"
            )
    finally:
        if inserted:
            try:
                sys.path.remove(directory)
            except ValueError:
                pass
    return module


def build_file(
    path: str | Path,
    *,
    entry: str = "App",
    name: str | None = None,
    payload: Mapping[str, Any] | None = None,
) -> dict[str, Any]:
    """Build the view exported by `entry` in a Python/JSX source file."""

    source_path = Path(path)
    reset_context()
    module = load_module(source_path)
    root = _resolve(module, entry)

    node_types = (VNode, Expr, ComponentRef, type(For), type(Show))
    if callable(root) and not isinstance(root, node_types):
        root = root()

    return build_view(name or source_path.stem, root, payload=payload)


def validate_view(view: Mapping[str, Any]) -> list[str]:
    """Check the declarations a Rust client would otherwise discover at mount."""

    problems: list[str] = []
    declared_signals = {item["id"] for item in view.get("signals", [])}
    declared_handlers = {item["id"] for item in view.get("handlers", [])}

    reads: list[str] = []
    writes: list[str] = []
    calls: list[str] = []
    for item in view.get("handlers", []):
        if item.get("writes"):
            writes.append(item["writes"])

    sources: list[Any] = [view.get("root")]
    sources.extend(
        item["server"] for item in view.get("handlers", []) if item.get("server")
    )
    for source in sources:
        source_reads, source_writes, source_calls = _declarations(source)
        reads.extend(source_reads)
        writes.extend(source_writes)
        calls.extend(source_calls)

    for signal_id in reads + writes:
        if signal_id not in declared_signals:
            problems.append(f"undeclared signal: {signal_id}")
    for handler_id in calls:
        if handler_id not in declared_handlers:
            problems.append(f"undeclared handler: {handler_id}")

    for item in _walk(view.get("root")):
        node = item.get("n")
        if node == "Raw":
            problems.append(
                "Node::Raw is server-only; View::is_portable() will be false"
            )
        elif node == "Native":
            problems.append("Node::Native is client-only and cannot be serialized")

    return problems


def to_json(view: Mapping[str, Any], *, pretty: bool = False) -> str:
    if pretty:
        return json.dumps(view, ensure_ascii=False, indent=2)
    return json.dumps(view, ensure_ascii=False, separators=(",", ":"))


def parse_payload(items: Iterable[str]) -> dict[str, Any]:
    payload: dict[str, Any] = {}
    for item in items:
        key, separator, raw = item.partition("=")
        if not separator or not key:
            raise ValueError(f"payload must be KEY=VALUE, got {item!r}")
        try:
            payload[key] = json.loads(raw)
        except json.JSONDecodeError:
            payload[key] = raw
    return payload
