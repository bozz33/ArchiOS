import unittest

from protocol import validate


def trace(sequence, generation=1, virtual=True):
    extra = {"enter": {"virtual": virtual}, "data": {"source_generation": generation},
             "status": {"accepted": True}, "finished": {"success": True}}
    return [dict(event=name, generation=generation, **extra.get(name, {}))
            for name in sequence.split()]


class ProtocolTest(unittest.TestCase):
    sequence = "enter position request status release data drop finished clear"

    def test_staged(self):
        self.assertEqual(validate(trace(self.sequence)), ["copy"])

    def test_late_request(self):
        self.assertEqual(validate(trace("enter position status release drop request data finished clear")), ["copy"])

    def test_early_physical_only(self):
        events = "enter position request data status release drop finished clear"
        self.assertEqual(validate(trace(events, virtual=False)), ["copy"])
        with self.assertRaises(ValueError):
            validate(trace(events))

    def test_cancel_then_copy(self):
        self.assertEqual(validate(trace("enter position request cancel clear") +
                                  trace(self.sequence, 2)), ["cancel", "copy"])

    def test_stale_payload(self):
        events = trace("enter position request cancel clear") + trace(self.sequence, 2)
        events[-4]["source_generation"] = 1
        with self.assertRaises(ValueError):
            validate(events)

    def test_reused_generation(self):
        with self.assertRaises(ValueError):
            validate(trace("enter cancel clear") + trace(self.sequence))

    def test_interrupted_or_premature(self):
        for events in ("", "enter position", "enter position status release drop",
                       "enter position status release drop finished clear",
                       "enter position request status release data finished clear",
                       "enter position status position release drop finished clear",
                       "enter cancel clear", "enter position request cancel data clear"):
            with self.subTest(events=events), self.assertRaises(ValueError):
                validate([] if not events else trace(events)[:-1] if events == "enter cancel clear" else trace(events))

    def test_explicit_refusal(self):
        events = trace("enter position status release drop finished clear")
        events[-2]["success"] = False
        self.assertEqual(validate(events), ["refused"])
