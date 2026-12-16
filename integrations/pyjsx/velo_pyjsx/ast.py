"""Python builders for the `velo_ast` wire schema.

The classes here are deliberately thin: every value becomes the tagged JSON the
`velo_ast` crate already deserializes. Nothing in this module knows how to
render; rendering stays in Rust.
"""

from __future__ import annotations

from collections.abc import Callable, Iterable, Mapping, Sequence
from contextvars import ContextVar
from typing import Any

AST_VERSION = 1

BOOLEAN_ATTRIBUTES = {
    "allowfullscreen",
    "async",
    "autofocus",
    "autoplay",
    "checked",
    "controls",
    "default",
    "defer",
    "disabled",
    "formnovalidate",
    "hidden",
    "inert",
    "ismap",
    "itemscope",
    "loop",
    "multiple",
    "muted",
    "nomodule",
    "novalidate",
    "open",
    "playsinline",
    "readonly",
    "required",
    "reversed",
    "selected",
}

_PAYLOAD_PATH = object()


class VeloError(ValueError):
    """Raised when Python input cannot be represented in the Velo AST."""


class BuildContext:
    """Per-build declarations: signals, handlers, payload."""

    __slots__ = ("handlers", "loop_level", "payload", "signals")

    def __init__(self) -> None:
        self.signals: dict[str, dict[str, Any]] = {}
        self.handlers: dict[str, dict[str, Any]] = {}
        self.payload: dict[str, Any] = {}
        self.loop_level = -1


_DEFAULT_CONTEXT = BuildContext()
_CURRENT: ContextVar[BuildContext | None] = ContextVar(
    "velo_pyjsx_context", default=None
)
_CURRENT.set(_DEFAULT_CONTEXT)


def current_context() -> BuildContext:
    ctx = _CURRENT.get()
    if ctx is None:
        ctx = BuildContext()
        _CURRENT.set(ctx)
    return ctx


def reset_context() -> BuildContext:
    ctx = BuildContext()
    _CURRENT.set(ctx)
    return ctx


def value_json(value: Any) -> dict[str, Any]:
    """Lower a plain Python value to `velo_ast::Value`'s wire shape."""

    if isinstance(value, Expr):
        raise VeloError("a signal seed or payload cannot be a reactive Expr")
    if value is None:
        return {"t": "Null"}
    if isinstance(value, bool):
        return {"t": "Bool", "v": value}
    if isinstance(value, (int, float)):
        return {"t": "Num", "v": float(value)}
    if isinstance(value, str):
        return {"t": "Str", "v": value}
    if isinstance(value, (list, tuple)):
        return {"t": "List", "v": [value_json(item) for item in value]}
    if isinstance(value, Mapping):
        return {
            "t": "Map",
            "v": {str(key): value_json(item) for key, item in value.items()},
        }
    raise VeloError(f"value of type {type(value).__name__} is not JSON-shaped")


def _path_json(path: str | Sequence[Any]) -> list[dict[str, Any]]:
    if isinstance(path, str):
        segments: Sequence[Any] = [path] if path else []
    else:
        segments = path
    out: list[dict[str, Any]] = []
    for segment in segments:
        if isinstance(segment, bool):
            raise VeloError("a path segment cannot be a bool")
        if isinstance(segment, int):
            out.append({"t": "Index", "v": segment})
        else:
            out.append({"t": "Key", "v": str(segment)})
    return out


class Expr:
    """A value position in the AST."""

    __slots__ = ("_data",)

    def __init__(self, data: dict[str, Any]) -> None:
        self._data = data

    def to_json(self) -> dict[str, Any]:
        return self._data

    def field(self, key: str) -> Expr:
        return Expr({"e": "Member", "v": {"base": self.to_json(), "key": str(key)}})

    def at(self, key: Any) -> Expr:
        return index(self, key)

    def coalesce(self, *others: Any) -> Expr:
        return coalesce(self, *others)

    def fmt(self, *parts: Any, sep: str = "") -> Expr:
        return fmt(self, *parts, sep=sep)

    def not_(self) -> Expr:
        return not_(self)

    def and_(self, *others: Any) -> Expr:
        return and_(self, *others)

    def or_(self, *others: Any) -> Expr:
        return or_(self, *others)

    def _arith(self, op: str, other: Any) -> Expr:
        return arith(op, self, other)

    def __add__(self, other: Any) -> Expr:
        return self._arith("add", other)

    def __radd__(self, other: Any) -> Expr:
        return arith("add", other, self)

    def __sub__(self, other: Any) -> Expr:
        return self._arith("sub", other)

    def __rsub__(self, other: Any) -> Expr:
        return arith("sub", other, self)

    def __mul__(self, other: Any) -> Expr:
        return self._arith("mul", other)

    def __rmul__(self, other: Any) -> Expr:
        return arith("mul", other, self)

    def __truediv__(self, other: Any) -> Expr:
        return self._arith("div", other)

    def __rtruediv__(self, other: Any) -> Expr:
        return arith("div", other, self)

    def __mod__(self, other: Any) -> Expr:
        return self._arith("rem", other)

    def __rmod__(self, other: Any) -> Expr:
        return arith("rem", other, self)

    def __eq__(self, other: object) -> Expr:  # type: ignore[override]
        return cmp("eq", self, other)

    def __ne__(self, other: object) -> Expr:  # type: ignore[override]
        return cmp("ne", self, other)

    def __lt__(self, other: Any) -> Expr:
        return cmp("lt", self, other)

    def __le__(self, other: Any) -> Expr:
        return cmp("le", self, other)

    def __gt__(self, other: Any) -> Expr:
        return cmp("gt", self, other)

    def __ge__(self, other: Any) -> Expr:
        return cmp("ge", self, other)

    def __neg__(self) -> Expr:
        return Expr({"e": "Neg", "v": self.to_json()})

    def __invert__(self) -> Expr:
        return not_(self)

    def __and__(self, other: Any) -> Expr:
        return and_(self, other)

    def __rand__(self, other: Any) -> Expr:
        return and_(other, self)

    def __or__(self, other: Any) -> Expr:
        return or_(self, other)

    def __ror__(self, other: Any) -> Expr:
        return or_(other, self)

    def __getitem__(self, key: Any) -> Expr:
        if isinstance(key, str):
            return self.field(key)
        return index(self, key)

    def __getattr__(self, name: str) -> Expr:
        if name.startswith("_"):
            raise AttributeError(name)
        return self.field(name)

    def __bool__(self) -> bool:
        raise VeloError(
            "a reactive expression has no build-time truth value; "
            "use show(...) for a reactive condition or .not_() / and_() / or_()"
        )

    def __iter__(self):
        raise VeloError("cannot iterate a reactive expression; use For/each(...)")

    def __len__(self) -> int:
        raise VeloError("a reactive expression has no build-time length")

    def __str__(self) -> str:
        return f"<velo Expr {self.to_json().get('e', '?')}>"

    def __format__(self, spec: str) -> str:
        raise VeloError(
            "cannot interpolate a reactive expression into an f-string; "
            "use fmt(...) to build Expr::Format"
        )

    def __repr__(self) -> str:
        return f"Expr({self.to_json()!r})"


class _LoopItemExpr(Expr):
    __slots__ = ("level",)

    def __init__(self, level: int) -> None:
        super().__init__({})
        self.level = level

    def _depth(self) -> int:
        return max(0, current_context().loop_level - self.level)

    def to_json(self) -> dict[str, Any]:
        return {"e": "LoopItem", "v": self._depth()}


class _LoopIndexExpr(Expr):
    __slots__ = ("level",)

    def __init__(self, level: int) -> None:
        super().__init__({})
        self.level = level

    def _depth(self) -> int:
        return max(0, current_context().loop_level - self.level)

    def to_json(self) -> dict[str, Any]:
        return {"e": "LoopIndex", "v": self._depth()}


class VNode:
    """A node in the view tree."""

    __slots__ = ("data",)

    def __init__(self, data: dict[str, Any]) -> None:
        self.data = data

    def to_json(self) -> dict[str, Any]:
        return self.data

    def __repr__(self) -> str:
        return f"VNode({self.data.get('n', '?')})"


class ComponentRef:
    """A reference to a component registered by the Rust/WASM client."""

    __slots__ = ("name",)

    def __init__(self, name: str) -> None:
        self.name = name

    def __call__(self, *args: Any, **kwargs: Any) -> Any:
        raise VeloError(
            f"{self.name!r} is a client component reference; use it as a JSX tag"
        )


class _ForTag:
    def __call__(self, *args: Any, **kwargs: Any) -> Any:
        raise VeloError("use For as a JSX tag: <For each={rows}>...</For>")


class _ShowTag:
    def __call__(self, *args: Any, **kwargs: Any) -> Any:
        raise VeloError("use Show as a JSX tag: <Show when={flag}>...</Show>")


For = _ForTag()
Show = _ShowTag()


class EventOp:
    __slots__ = ("data",)

    def __init__(self, data: dict[str, Any]) -> None:
        self.data = data

    def to_json(self) -> dict[str, Any]:
        return self.data


class Action:
    __slots__ = ("ops",)

    def __init__(self, ops: Sequence[EventOp]) -> None:
        self.ops = list(ops)

    def to_json(self) -> list[dict[str, Any]]:
        return [op.to_json() for op in self.ops]


class EventValue:
    __slots__ = ("data",)

    def __init__(self, data: dict[str, Any]) -> None:
        self.data = data

    def to_json(self) -> dict[str, Any]:
        return self.data


class Handler:
    __slots__ = ("name",)

    def __init__(self, name: str) -> None:
        self.name = name

    def __call__(self, *args: Any, **kwargs: Any) -> Any:
        raise VeloError(f"handler {self.name!r} is a value, not a Python call")


def as_expr(value: Any) -> Expr:
    if isinstance(value, Expr):
        return value
    if value is None:
        return Expr({"e": "Null"})
    if isinstance(value, bool):
        return Expr({"e": "Bool", "v": value})
    if isinstance(value, (int, float)):
        return Expr({"e": "Num", "v": float(value)})
    if isinstance(value, str):
        return Expr({"e": "Str", "v": value})
    if isinstance(value, (list, tuple)):
        return Expr({"e": "List", "v": [as_expr(item).to_json() for item in value]})
    if isinstance(value, Mapping):
        return Expr(
            {
                "e": "Map",
                "v": [
                    [str(key), as_expr(item).to_json()] for key, item in value.items()
                ],
            }
        )
    raise VeloError(f"cannot use {type(value).__name__} as a reactive expression")


def _expr_json(value: Any) -> dict[str, Any]:
    return as_expr(value).to_json()


def arith(op: str, left: Any, right: Any) -> Expr:
    if op not in {"add", "sub", "mul", "div", "rem"}:
        raise VeloError(f"unknown arithmetic op {op!r}")
    return Expr(
        {
            "e": "Arith",
            "v": {"op": op, "l": _expr_json(left), "r": _expr_json(right)},
        }
    )


def cmp(op: str, left: Any, right: Any) -> Expr:
    if op not in {"eq", "ne", "lt", "le", "gt", "ge"}:
        raise VeloError(f"unknown comparison op {op!r}")
    return Expr(
        {
            "e": "Cmp",
            "v": {"op": op, "l": _expr_json(left), "r": _expr_json(right)},
        }
    )


def not_(value: Any) -> Expr:
    return Expr({"e": "Not", "v": _expr_json(value)})


def and_(*values: Any) -> Expr:
    return Expr({"e": "And", "v": [_expr_json(value) for value in values]})


def or_(*values: Any) -> Expr:
    return Expr({"e": "Or", "v": [_expr_json(value) for value in values]})


def coalesce(*values: Any) -> Expr:
    return Expr({"e": "Coalesce", "v": [_expr_json(value) for value in values]})


def cond(test: Any, then: Any, otherwise: Any) -> Expr:
    return Expr(
        {
            "e": "Cond",
            "v": {
                "test": _expr_json(test),
                "then": _expr_json(then),
                "otherwise": _expr_json(otherwise),
            },
        }
    )


def fmt(*parts: Any, sep: str = "") -> Expr:
    return Expr(
        {
            "e": "Format",
            "v": {"parts": [_expr_json(part) for part in parts], "sep": str(sep)},
        }
    )


def concat(*parts: Any) -> Expr:
    return fmt(*parts)


def member(base: Any, key: str) -> Expr:
    return Expr({"e": "Member", "v": {"base": _expr_json(base), "key": str(key)}})


def index(base: Any, key: Any) -> Expr:
    return Expr({"e": "Index", "v": {"base": _expr_json(base), "key": _expr_json(key)}})


def payload(key: str) -> Expr:
    return Expr({"e": "Payload", "v": _path_json(key)})


def payload_path(*segments: Any) -> Expr:
    return Expr({"e": "Payload", "v": _path_json(segments)})


def route_param(name: str) -> Expr:
    return Expr({"e": "RouteParam", "v": name})


def query(name: str) -> Expr:
    return Expr({"e": "Query", "v": name})


def route() -> Expr:
    return Expr({"e": "Route"})


def loop_item() -> Expr:
    ctx = current_context()
    return _LoopItemExpr(ctx.loop_level)


def loop_index() -> Expr:
    ctx = current_context()
    return _LoopIndexExpr(ctx.loop_level)


_UNSET = object()


def _ensure_signal(
    name: str,
    initial: Any = _UNSET,
    *,
    kind: str | None = None,
    cap: int | None = None,
) -> dict[str, Any]:
    ctx = current_context()
    existing = ctx.signals.get(name)
    explicit = initial is not _UNSET

    if existing is None:
        if not explicit:
            initial = None
        inferred = kind or (
            "list"
            if isinstance(initial, (list, tuple))
            else "map"
            if isinstance(initial, Mapping)
            else "scalar"
        )
        if inferred == "list" and initial is None:
            initial = []
        if inferred == "map" and initial is None:
            initial = {}
        existing = {
            "id": name,
            "initial": value_json(initial),
            "kind": inferred,
            "cap": cap,
        }
        ctx.signals[name] = existing
        return existing

    if explicit:
        existing["initial"] = value_json(initial)
    if kind is not None:
        existing["kind"] = kind
    if cap is not None:
        existing["cap"] = cap
    return existing


def _ensure_signal_default(
    name: str,
    initial: Any,
    *,
    kind: str | None = None,
) -> None:
    """Declare a signal only when no explicit declaration exists yet."""

    if name not in current_context().signals:
        _ensure_signal(name, initial, kind=kind)


def signal(
    name: str,
    initial: Any = _UNSET,
    *,
    kind: str | None = None,
    cap: int | None = None,
) -> Expr:
    """Read a signal, declaring it on first use."""

    if kind is not None and kind not in {"scalar", "list", "map"}:
        raise VeloError(f"unknown signal kind {kind!r}")
    _ensure_signal(name, initial, kind=kind, cap=cap)
    return Expr({"e": "Signal", "v": {"id": name, "path": []}})


def signal_at(name: str, *path: Any) -> Expr:
    return Expr({"e": "Signal", "v": {"id": name, "path": _path_json(path)}})


def set_payload(key: str, value: Any) -> None:
    current_context().payload[key] = value


def _node(data: dict[str, Any]) -> VNode:
    return VNode(data)


def missing() -> VNode:
    return _node({"n": "Missing"})


def text(value: Any) -> VNode:
    return _node({"n": "Text", "v": _expr_json(value)})


def element(
    tag: str,
    attrs: Iterable[dict[str, Any]] = (),
    events: Iterable[dict[str, Any]] = (),
    children: Iterable[VNode] = (),
) -> VNode:
    return _node(
        {
            "n": "Element",
            "v": {
                "tag": tag,
                "attrs": list(attrs),
                "events": list(events),
                "children": [child.to_json() for child in children],
            },
        }
    )


def fragment(children: Iterable[VNode]) -> VNode:
    return _node({"n": "Fragment", "v": [child.to_json() for child in children]})


def raw(html: str) -> VNode:
    """Insert trusted markup verbatim. The resulting view is not portable."""

    return _node({"n": "Raw", "v": str(html)})


def slot(name: str = "") -> VNode:
    return _node({"n": "Slot", "v": {"name": str(name)}})


def component_ref(name: str) -> ComponentRef:
    return ComponentRef(name)


def component_node(
    name: str,
    attrs: Iterable[dict[str, Any]] = (),
    children: Iterable[VNode] = (),
) -> VNode:
    return _node(
        {
            "n": "Component",
            "v": {
                "name": name,
                "attrs": list(attrs),
                "children": [child.to_json() for child in children],
            },
        }
    )


def show(when: Any, children: Any, fallback: Any = None) -> VNode:
    return _node(
        {
            "n": "Show",
            "v": {
                "when": _expr_json(when),
                "children": to_node(children).to_json(),
                "fallback": (
                    to_node(fallback) if fallback is not None else missing()
                ).to_json(),
            },
        }
    )


def each(
    items: Any,
    body: Callable[[Expr], Any] | VNode,
    *,
    key: Callable[[Expr], Any] | Any | None = None,
) -> VNode:
    ctx = current_context()
    ctx.loop_level += 1
    try:
        proxy = _LoopItemExpr(ctx.loop_level)
        body_node = to_node(body(proxy) if callable(body) else body)
        key_expr = None
        if key is not None:
            key_value = key(proxy) if callable(key) else key
            key_expr = _expr_json(key_value)
    finally:
        ctx.loop_level -= 1
    return _node(
        {
            "n": "Each",
            "v": {
                "items": _expr_json(items),
                "key": key_expr,
                "body": body_node.to_json(),
            },
        }
    )


def _to_nodes(values: Iterable[Any]) -> list[VNode]:
    out: list[VNode] = []
    for value in values:
        if value is None:
            continue
        if isinstance(value, (list, tuple)):
            out.extend(_to_nodes(value))
            continue
        if isinstance(value, VNode):
            if value.data.get("n") != "Missing":
                out.append(value)
            continue
        out.append(to_node(value))
    return out


def to_node(value: Any) -> VNode:
    if value is None:
        return missing()
    if isinstance(value, VNode):
        return value
    if isinstance(value, Expr):
        return text(value)
    if isinstance(value, bool):
        return text(value)
    if isinstance(value, (int, float)):
        return text(value)
    if isinstance(value, str):
        if type(value).__name__ == "HTMLDontEscape":
            return raw(str(value))
        return text(value)
    if isinstance(value, (list, tuple)):
        nodes = _to_nodes(value)
        return nodes[0] if len(nodes) == 1 else fragment(nodes)
    if isinstance(value, ComponentRef):
        return component_node(value.name)
    raise VeloError(f"cannot use {type(value).__name__} as a view node")


def _signal_id(value: Any) -> str:
    if isinstance(value, str):
        return value
    if isinstance(value, Expr):
        data = value.to_json()
        if data.get("e") == "Signal" and not data["v"].get("path"):
            return data["v"]["id"]
    raise VeloError("an event target must be a signal name or a root signal expression")


def _event_value(value: Any) -> dict[str, Any]:
    if isinstance(value, EventValue):
        return value.data
    return {"k": "Expr", "d": _expr_json(value)}


def target(prop: str = "value") -> EventValue:
    return EventValue({"k": "TargetProperty", "d": str(prop)})


target_text = EventValue({"k": "TargetText"})
response = EventValue({"k": "Response"})


def value_expr(value: Any) -> EventValue:
    return EventValue({"k": "Expr", "d": _expr_json(value)})


def add(signal_name: Any, by: Any = 1) -> EventOp:
    name = _signal_id(signal_name)
    _ensure_signal_default(name, 0.0)
    return EventOp(
        {
            "op": "Update",
            "v": {"target": name, "op": "add", "by": _event_value(by)},
        }
    )


def sub(signal_name: Any, by: Any = 1) -> EventOp:
    name = _signal_id(signal_name)
    _ensure_signal_default(name, 0.0)
    return EventOp(
        {
            "op": "Update",
            "v": {"target": name, "op": "sub", "by": _event_value(by)},
        }
    )


def toggle(signal_name: Any) -> EventOp:
    name = _signal_id(signal_name)
    _ensure_signal_default(name, False)
    return EventOp({"op": "Toggle", "v": {"target": name}})


def set_value(signal_name: Any, value: Any) -> EventOp:
    name = _signal_id(signal_name)
    _ensure_signal(name)
    return EventOp({"op": "Set", "v": {"target": name, "value": _event_value(value)}})


def push(signal_name: Any, value: Any) -> EventOp:
    name = _signal_id(signal_name)
    _ensure_signal_default(name, [], kind="list")
    return EventOp({"op": "Push", "v": {"target": name, "value": _event_value(value)}})


def clear(signal_name: Any) -> EventOp:
    name = _signal_id(signal_name)
    _ensure_signal_default(name, [], kind="list")
    return EventOp({"op": "Clear", "v": {"target": name}})


def _declare_handler(name: str) -> dict[str, Any]:
    ctx = current_context()
    return ctx.handlers.setdefault(name, {"id": name, "server": None, "writes": None})


def handler(name: str) -> Handler:
    _declare_handler(name)
    return Handler(name)


def remote(
    name: str,
    path: str,
    *,
    method: str = "POST",
    writes: str | None = None,
    body: Any = None,
    query: Sequence[tuple[str, Any]] = (),
) -> Handler:
    ctx = current_context()
    ctx.handlers[name] = {
        "id": name,
        "server": {
            "method": method.upper(),
            "path": path,
            "body": None if body is None else _expr_json(body),
            "query": [[str(key), _expr_json(value)] for key, value in query],
        },
        "writes": writes,
    }
    return Handler(name)


def call(handler_name: str | Handler) -> EventOp:
    name = handler_name.name if isinstance(handler_name, Handler) else str(handler_name)
    _declare_handler(name)
    return EventOp({"op": "Call", "v": {"handler": name}})


def navigate(to: Any) -> EventOp:
    return EventOp({"op": "Navigate", "v": {"to": _expr_json(to)}})


def debounce(ms: int, *ops: EventOp) -> EventOp:
    return EventOp(
        {"op": "Debounce", "v": {"ms": int(ms), "ops": [op.to_json() for op in ops]}}
    )


def allow_default() -> EventOp:
    return EventOp({"op": "AllowDefault"})


def action(*ops: EventOp) -> Action:
    return Action(ops)


def as_action(value: Any) -> Action:
    if isinstance(value, Action):
        return value
    if isinstance(value, EventOp):
        return Action([value])
    if isinstance(value, Handler):
        return Action([call(value)])
    if isinstance(value, (list, tuple)):
        flat: list[EventOp] = []
        for item in value:
            flat.extend(as_action(item).ops)
        return Action(flat)
    if isinstance(value, str):
        return Action([call(value)])
    if callable(value):
        name = getattr(value, "__name__", None)
        if not name:
            raise VeloError("an event handler callable needs a __name__")
        return Action([call(name)])
    raise VeloError(f"cannot use {type(value).__name__} as an event action")
