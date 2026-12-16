from __future__ import annotations

import json
from pathlib import Path

import pytest

from velo_pyjsx import build_file, to_json, validate_view


def _build(tmp_path, source: str, *, name: str = "page"):
    path = tmp_path / "app.px"
    path.write_text(source, encoding="utf-8")
    return build_file(path, entry="App", name=name)


def test_event_attributes_and_signal_declaration(tmp_path):
    view = _build(
        tmp_path,
        """
from velo_pyjsx import add, signal

count = signal("count", 0)

def App():
    return (
        <button class:active={count > 0} disabled={count == 0} on:click={add(count)}>
            {count}
        </button>
    )
""",
    )

    root = view["root"]
    assert root["n"] == "Element"
    assert root["v"]["tag"] == "button"

    attrs = {attr["name"]: attr["value"] for attr in root["v"]["attrs"]}
    assert attrs["class:active"]["k"] == "ClassToggle"
    assert attrs["class:active"]["v"]["class"] == "active"
    assert attrs["disabled"]["k"] == "Boolean"

    event = root["v"]["events"][0]
    assert event["event"] == "click"
    assert event["action"][0]["op"] == "Update"
    assert event["action"][0]["v"]["target"] == "count"
    assert event["action"][0]["v"]["by"] == {"k": "Expr", "d": {"e": "Num", "v": 1.0}}

    assert view["signals"] == [
        {
            "id": "count",
            "initial": {"t": "Num", "v": 0.0},
            "kind": "scalar",
            "cap": None,
        }
    ]
    assert validate_view(view) == []


def test_show_for_key_and_nested_loop_depth(tmp_path):
    view = _build(
        tmp_path,
        """
from velo_pyjsx import For, Show, signal

rows = signal("rows", [{"id": 1, "name": "alpha", "tags": ["x"]}])
visible = signal("visible", True)

def App():
    return (
        <Show when={visible} fallback={<p>empty</p>}>
            <ul>
                <For each={rows} key={lambda row: row.id}>
                    {lambda row: (
                        <li>
                            {row.name}
                            <For each={row.tags}>
                                {lambda tag: <em>{tag}</em>}
                            </For>
                        </li>
                    )}
                </For>
            </ul>
        </Show>
    )
""",
    )

    root = view["root"]
    assert root["n"] == "Show"
    assert root["v"]["fallback"]["v"]["tag"] == "p"

    loop = root["v"]["children"]["v"]["children"][0]
    assert loop["n"] == "Each"
    assert loop["v"]["key"] == {
        "e": "Member",
        "v": {"base": {"e": "LoopItem", "v": 0}, "key": "id"},
    }

    inner = loop["v"]["body"]["v"]["children"][1]
    assert inner["n"] == "Each"
    assert inner["v"]["items"] == {
        "e": "Member",
        "v": {"base": {"e": "LoopItem", "v": 0}, "key": "tags"},
    }
    assert inner["v"]["body"]["v"]["children"][0]["v"] == {
        "e": "LoopItem",
        "v": 0,
    }

    assert validate_view(view) == []


def test_component_ref_bindings_and_aliases(tmp_path):
    view = _build(
        tmp_path,
        """
from velo_pyjsx import component_ref, fmt, signal

Counter = component_ref("Counter")
value = signal("value", 3)

def App():
    return (
        <section>
            <Counter start={value} label={fmt("value=", value)} />
            <input className="field" bind:value={value} />
            <label htmlFor="field">field</label>
        </section>
    )
""",
    )

    section = view["root"]["v"]
    component = section["children"][0]
    assert component["n"] == "Component"
    assert component["v"]["name"] == "Counter"
    assert component["v"]["attrs"][0]["value"]["k"] == "Bound"

    input_ = section["children"][1]["v"]
    attrs = {attr["name"]: attr["value"] for attr in input_["attrs"]}
    assert attrs["class"]["k"] == "Static"
    assert attrs["bind:value"]["k"] == "BindValue"

    label = section["children"][2]["v"]
    assert label["attrs"][0]["name"] == "for"
    assert validate_view(view) == []


def test_payload_remote_raw_and_json_round_trip(tmp_path):
    view = _build(
        tmp_path,
        """
from velo_pyjsx import raw, remote, set_payload, signal

set_payload("user", {"name": "Ada"})
query = signal("query", "")
rows = signal("rows", [])
refresh = remote(
    "refresh",
    "/api/search",
    method="GET",
    writes="rows",
    query=[("q", query)],
)

def App():
    return (
        <div>
            <button on:click={refresh}>refresh</button>
            {raw("<b>trusted</b>")}
        </div>
    )
""",
    )

    assert view["payload"]["user"] == {
        "t": "Map",
        "v": {"name": {"t": "Str", "v": "Ada"}},
    }
    handler = view["handlers"][0]
    assert handler["id"] == "refresh"
    assert handler["server"]["method"] == "GET"
    assert handler["server"]["query"] == [
        ["q", {"e": "Signal", "v": {"id": "query", "path": []}}]
    ]
    assert handler["writes"] == "rows"

    assert any("Node::Raw" in problem for problem in validate_view(view))

    reloaded = json.loads(to_json(view))
    assert reloaded == view


def test_imported_px_component(tmp_path):
    (tmp_path / "card.px").write_text(
        """
from velo_pyjsx import jsx

def Card(title, children):
    return <section class="card"><h2>{title}</h2>{children}</section>
""",
        encoding="utf-8",
    )
    path = tmp_path / "app.px"
    path.write_text(
        """
from card import Card

def App():
    return <Card title="Hello"><p>body</p></Card>
""",
        encoding="utf-8",
    )

    view = build_file(path, entry="App")
    root = view["root"]["v"]
    assert root["tag"] == "section"
    assert root["children"][0]["v"]["tag"] == "h2"
    assert root["children"][1]["v"]["tag"] == "p"


def test_python_source_with_coding_cookie(tmp_path):
    path = tmp_path / "page.py"
    path.write_text(
        """# coding: jsx
from velo_pyjsx import signal

def App():
    return <p>{signal("name", "Ada")}</p>
""",
        encoding="utf-8",
    )
    view = build_file(path, entry="App")
    assert view["name"] == "page"
    assert view["root"]["v"]["tag"] == "p"


def test_strict_reports_undeclared_signal(tmp_path):
    view = _build(
        tmp_path,
        """
from velo_pyjsx import signal

def App():
    return <p>{signal("name", "Ada")}</p>
""",
    )
    assert validate_view(view) == []

    broken = json.loads(to_json(view))
    broken["signals"] = []
    assert "undeclared signal: name" in validate_view(broken)


def test_entry_must_exist(tmp_path):
    path = tmp_path / "app.px"
    path.write_text("def Something():\n    return 1\n", encoding="utf-8")
    with pytest.raises(AttributeError):
        build_file(path, entry="App")


def test_example_views_build():
    examples = Path(__file__).resolve().parents[1] / "example"

    hello = build_file(examples / "hello.px", entry="App")
    assert validate_view(hello) == []
    assert [item["id"] for item in hello["signals"]] == ["count"]

    app = build_file(examples / "app.px", entry="App")
    assert validate_view(app) == []
    assert [item["id"] for item in app["signals"]] == [
        "books",
        "title",
        "author",
        "status",
    ]
    assert [item["id"] for item in app["handlers"]] == ["save"]
    assert "library" in app["payload"]


def test_delivered_veloasm_example_builds():
    example = Path(__file__).resolve().parents[3] / "examples" / "pyjsx-tasks"

    view = build_file(example / "app.px", entry="App", name="pyjsx-tasks")

    assert validate_view(view) == []
    assert [item["id"] for item in view["signals"]] == [
        "tasks",
        "next_id",
        "draft",
        "clicks",
    ]
    assert view["payload"]["app"]["v"]["title"]["v"] == "PyJSX Tasks"
    assert view["root"]["n"] == "Element"
    assert view["root"]["v"]["tag"] == "main"
