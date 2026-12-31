"""Validate normalized copy traces for a single XDND source, in time order."""
import argparse
import json
from pathlib import Path


def validate(events):
    generation = 0
    state = "idle"
    outcomes = []
    for index, event in enumerate(events, 1):
        def require(condition):
            if not condition:
                raise ValueError(f"event {index} invalid in {state}: {event!r}")

        require(isinstance(event, dict))
        action = event.get("event")
        token = event.get("generation")
        require(type(token) is int)
        if action == "enter":
            require(state == "idle" and token > generation)
            generation = token
            state = "entered"
            accepted = requested = ready = False
            virtual = event.get("virtual")
            require(type(virtual) is bool)
            continue
        require(state != "idle" and token == generation)
        if action == "position":
            require(state in ("entered", "hover"))
            state = "hover"
            accepted = False
        elif action == "status":
            require(state == "hover" and type(event.get("accepted")) is bool)
            accepted = event["accepted"]
        elif action == "request":
            require(state in ("hover", "dropped") and not requested)
            requested = True
        elif action == "data":
            require(requested and not ready and state in ("hover", "released", "dropped"))
            require(not virtual or state != "hover")
            require(type(event.get("source_generation")) is int and
                    event["source_generation"] == generation)
            ready = True
        elif action == "release":
            require(state == "hover" and accepted)
            state = "released"
        elif action == "drop":
            require(state == "released")
            state = "dropped"
        elif action == "finished":
            require(state == "dropped" and type(event.get("success")) is bool)
            require(not event["success"] or ready)
            outcomes.append("copy" if event["success"] else "refused")
            state = "terminal"
        elif action == "cancel":
            require(state in ("entered", "hover", "released"))
            outcomes.append("cancel")
            state = "terminal"
        elif action == "clear":
            require(state == "terminal")
            state = "idle"
        else:
            require(False)
    if state != "idle" or not outcomes:
        raise ValueError("incomplete or empty trace")
    return outcomes


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trace", type=Path)
    args = parser.parse_args()
    print(json.dumps(validate(json.loads(args.trace.read_text(encoding="utf8")))))
