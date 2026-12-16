"""The `jsx()` target PyJSX compiles tags into.

PyJSX emits `jsx(tag, props, children)` and leaves `jsx` to the module. Import
this object instead of `pyjsx.jsx` and every tag becomes a `velo_ast` node.
"""

from __future__ import annotations

from collections.abc import Callable, Mapping, Sequence
from typing import Any

from .ast import (
    BOOLEAN_ATTRIBUTES,
    ComponentRef,
    Expr,
    For,
    Show,
    VeloError,
    VNode,
    _expr_json,
    _to_nodes,
    as_action,
    as_expr,
    component_node,
    each,
    element,
    fmt,
    fragment,
    missing,
    show,
    to_node,
)


class _FragmentTag:
    __slots__ = ()


Fragment = _FragmentTag()

_EVENT_ALIASES = {
    "doubleclick": "dblclick",
    "dblclick": "dblclick",
}


def _normalize_name(name: str) -> str:
    if name == "className":
        return "class"
    if name == "htmlFor":
        return "for"
    if name.startswith(("on:", "class:", "style:")):
        return name
    if name.startswith("bind:"):
        return name
    if name.startswith("on") and len(name) > 2 and name[2].isupper():
        event = name[2:].lower()
        event = _EVENT_ALIASES.get(event, event)
        return f"on:{event}"
    return name


def _static(value: Any) -> dict[str, Any]:
    return as_expr(value).to_json()


def _bound(value: Any) -> dict[str, Any]:
    return {"k": "Bound", "v": _expr_json(value)}


def _class_value(value: Any) -> dict[str, Any]:
    if isinstance(value, (list, tuple)):
        parts: list[Any] = []
        has_expr = False
        for item in value:
            if item is None or item is False:
                continue
            if isinstance(item, Expr):
                has_expr = True
            parts.append(item)
        if not has_expr:
            return {"k": "Static", "v": _static(" ".join(str(item) for item in parts))}
        return {"k": "Bound", "v": _expr_json(fmt(*parts, sep=" "))}
    if isinstance(value, Expr):
        return _bound(value)
    return {"k": "Static", "v": _static(str(value))}


def _style_value(value: Any) -> dict[str, Any]:
    if isinstance(value, Mapping):
        parts: list[Any] = []
        has_expr = False
        for key, item in value.items():
            if item is None:
                continue
            if isinstance(item, Expr):
                has_expr = True
                parts.extend((f"{key}: ", item, "; "))
            else:
                parts.append(f"{key}: {item}; ")
        if has_expr:
            return {"k": "Bound", "v": _expr_json(fmt(*parts))}
        return {"k": "Static", "v": _static("".join(str(part) for part in parts))}
    if isinstance(value, Expr):
        return _bound(value)
    return {"k": "Static", "v": _static(str(value))}


def _attrs(
    props: Mapping[str, Any],
) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    attrs: list[dict[str, Any]] = []
    events: list[dict[str, Any]] = []

    for raw_name, value in props.items():
        if value is None:
            continue
        name = _normalize_name(str(raw_name))

        if name.startswith("on:"):
            event = name[3:]
            if not event:
                raise VeloError("an on: attribute needs an event name")
            action = as_action(value)
            events.append({"event": event, "action": action.to_json()})
            continue

        if name.startswith("class:"):
            class_name = name[6:]
            if not class_name:
                raise VeloError("a class: attribute needs a class name")
            attrs.append(
                {
                    "name": name,
                    "value": {
                        "k": "ClassToggle",
                        "v": {"class": class_name, "when": _expr_json(value)},
                    },
                }
            )
            continue

        if name.startswith("style:"):
            prop = name[6:]
            if not prop:
                raise VeloError("a style: attribute needs a property name")
            attrs.append(
                {
                    "name": name,
                    "value": {
                        "k": "StyleProp",
                        "v": {"prop": prop, "value": _expr_json(value)},
                    },
                }
            )
            continue

        if name in {"bind:value", "bind:checked"}:
            expr = as_expr(value)
            if expr.to_json().get("e") != "Signal":
                raise VeloError(f"{name} needs a signal expression")
            kind = "BindValue" if name == "bind:value" else "BindChecked"
            attrs.append({"name": name, "value": {"k": kind, "v": expr.to_json()}})
            continue

        if name == "ref":
            if isinstance(value, Expr):
                literal = value.to_json()
                if literal.get("e") != "Str":
                    raise VeloError("ref must be a string name")
                name_value = literal["v"]
            elif isinstance(value, str):
                name_value = value
            else:
                raise VeloError("ref must be a string name")
            attrs.append({"name": "ref", "value": {"k": "Ref", "v": name_value}})
            continue

        if name == "class":
            attrs.append({"name": "class", "value": _class_value(value)})
            continue

        if name == "style":
            attrs.append({"name": "style", "value": _style_value(value)})
            continue

        if name in BOOLEAN_ATTRIBUTES:
            attrs.append(
                {"name": name, "value": {"k": "Boolean", "v": _expr_json(value)}}
            )
            continue

        if isinstance(value, Expr):
            attrs.append({"name": name, "value": _bound(value)})
            continue

        attrs.append({"name": name, "value": {"k": "Static", "v": _static(value)}})

    return attrs, events


def _children_node(children: Sequence[Any]) -> VNode:
    nodes = _to_nodes(children)
    if not nodes:
        return missing()
    if len(nodes) == 1:
        return nodes[0]
    return fragment(nodes)


def _call_component(
    tag: Callable[..., Any], props: Mapping[str, Any], children: Sequence[Any]
) -> VNode:
    result = tag(**dict(props), children=list(children))
    return to_node(result)


class _JSX:
    Fragment = Fragment

    def __call__(
        self,
        tag: Any,
        props: Mapping[str, Any] | None = None,
        children: Sequence[Any] | None = None,
    ) -> VNode:
        props = {} if props is None else props
        children = [] if children is None else children

        if tag is Fragment:
            return fragment(_to_nodes(children))

        if tag is For:
            return _for_node(props, children)

        if tag is Show:
            return _show_node(props, children)

        if isinstance(tag, ComponentRef):
            attrs, events = _attrs(props)
            if events:
                raise VeloError("a component reference cannot carry event bindings")
            return component_node(tag.name, attrs, _to_nodes(children))

        if isinstance(tag, str):
            attrs, events = _attrs(props)
            return element(tag, attrs, events, _to_nodes(children))

        if callable(tag):
            return _call_component(tag, props, children)

        raise VeloError(f"invalid JSX tag: {tag!r}")


def _for_node(props: Mapping[str, Any], children: Sequence[Any]) -> VNode:
    rest = dict(props)
    items = rest.pop("each", None)
    if items is None:
        items = rest.pop("items", None)
    if items is None:
        raise VeloError("<For> needs an each={...} prop")
    key = rest.pop("key", None)
    body = rest.pop("body", None)
    if rest:
        raise VeloError(f"<For> does not understand props: {', '.join(rest)}")
    if body is None:
        candidates = [child for child in children if child is not None]
        if len(candidates) == 1:
            body = candidates[0]
        elif candidates:
            body = lambda _item: candidates
        else:
            raise VeloError("<For> needs a body child or a body={...} prop")
    return each(items, body, key=key)


def _show_node(props: Mapping[str, Any], children: Sequence[Any]) -> VNode:
    rest = dict(props)
    if "when" not in rest:
        raise VeloError("<Show> needs a when={...} prop")
    when = rest.pop("when")
    fallback = rest.pop("fallback", None)
    if rest:
        raise VeloError(f"<Show> does not understand props: {', '.join(rest)}")
    return show(when, _children_node(children), fallback)


jsx = _JSX()
