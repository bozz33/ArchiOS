"""R2.3-K: reference state model for *independent* XDND offers.

This is a test oracle, NOT a Wine driver implementation or an X11 test.
It intentionally refuses to reclaim data while any consumer may still use it.
"""
from dataclasses import dataclass
from enum import Enum, auto


class Phase(Enum):
    OFFERED = auto()
    DROPPED = auto()
    FINISHED = auto()
    CANCELLED = auto()


@dataclass
class Offer:
    generation: int
    source: str
    target: str
    phase: Phase = Phase.OFFERED
    readers: int = 0
    published: bool = False
    content_id: str | None = None
    released: bool = False


class Offers:
    def __init__(self):
        self._next = 0
        self._offers: dict[int, Offer] = {}

    def begin(self, source: str, target: str) -> int:
        if not source or not target:
            raise ValueError("source and target required")
        self._next += 1
        self._offers[self._next] = Offer(self._next, source, target)
        return self._next

    def _get(self, generation: int) -> Offer:
        try:
            offer = self._offers[generation]
        except KeyError:
            raise ValueError("unknown offer") from None
        if offer.released:
            raise ValueError("offer already reclaimed")
        return offer

    def publish(self, generation: int, content_id: str) -> None:
        offer = self._get(generation)
        if offer.phase is not Phase.OFFERED or offer.published or not content_id:
            raise ValueError("invalid publication")
        offer.content_id = content_id
        offer.published = True

    def drop(self, generation: int, content_id: str) -> None:
        offer = self._get(generation)
        if offer.phase is not Phase.OFFERED or not offer.published or content_id != offer.content_id:
            raise ValueError("stale or unavailable content")
        offer.phase = Phase.DROPPED

    def acquire(self, generation: int, content_id: str) -> None:
        offer = self._get(generation)
        if not offer.published or content_id != offer.content_id or offer.phase not in (Phase.DROPPED, Phase.FINISHED):
            raise ValueError("invalid reader acquisition")
        offer.readers += 1

    def release_reader(self, generation: int) -> None:
        offer = self._get(generation)
        if not offer.readers:
            raise ValueError("unbalanced reader release")
        offer.readers -= 1

    def finish(self, generation: int) -> None:
        offer = self._get(generation)
        if offer.phase is not Phase.DROPPED:
            raise ValueError("finish without drop")
        offer.phase = Phase.FINISHED

    def cancel(self, generation: int) -> None:
        offer = self._get(generation)
        if offer.phase not in (Phase.OFFERED, Phase.DROPPED):
            raise ValueError("too late to cancel")
        offer.phase = Phase.CANCELLED

    def reclaim(self, generation: int, *, source_dead: bool, target_released: bool) -> None:
        """Only a supervisor may call this after proving consumers quiescent.

        source_dead and target_released are externally verified evidence, not
        inferred from XDND Finished, timeout or absence of a window.
        """
        offer = self._get(generation)
        terminal = offer.phase in (Phase.FINISHED, Phase.CANCELLED)
        if not terminal or offer.readers or not source_dead or not target_released:
            raise ValueError("cannot safely reclaim")
        offer.released = True
        offer.content_id = None
        offer.published = False

    def snapshot(self, generation: int) -> Offer:
        from dataclasses import replace
        return replace(self._get(generation))
