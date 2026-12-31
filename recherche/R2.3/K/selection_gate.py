"""R2.3-K: a deterministic, fail-closed model of asynchronous XDND selection replies.

Not a driver: the X11 server has one owner per XDND selection/display.
The gate rejects delayed callbacks from an obsolete owner or generation.
Payload may be read only after OLE accepted the drop; hover is metadata-only.
"""
from dataclasses import dataclass
from offer_model import Offers, Phase


@dataclass(frozen=True)
class RequestToken:
    display: str
    epoch: int
    generation: int
    request_id: int
    content_id: str


class SelectionGate:
    def __init__(self, offers: Offers):
        self.offers = offers
        self._epochs: dict[str, int] = {}
        self._active: dict[str, int] = {}
        self._request_id = 0
        self._pending: set[RequestToken] = set()

    def activate(self, display: str, generation: int) -> None:
        if not display:
            raise ValueError('display required')
        offer = self.offers.snapshot(generation)
        if not offer.published or offer.phase is not Phase.OFFERED:
            raise ValueError('selection activation requires a published active offer')
        # Increment even if generation is unchanged: callbacks from the previous
        # ownership cycle must never be accepted after reacquisition.
        self._epochs[display] = self._epochs.get(display, 0) + 1
        self._active[display] = generation
        self._pending = {p for p in self._pending if p.display != display}

    def request_payload(self, display: str) -> RequestToken:
        generation = self._active.get(display)
        if generation is None:
            raise ValueError('no current selection owner')
        offer = self.offers.snapshot(generation)
        if offer.phase is not Phase.DROPPED or not offer.published or offer.content_id is None:
            raise ValueError('payload unavailable before accepted drop')
        self._request_id += 1
        token = RequestToken(display, self._epochs[display], generation,
                             self._request_id, offer.content_id)
        self._pending.add(token)
        return token

    def accept_payload(self, token: RequestToken, content_id: str) -> bool:
        """True only for an outstanding request bound to the live selection.

        This models the identity check; the actual bytes must be independently
        validated by the real data path and final SHA-256 verifier.
        """
        if token not in self._pending:
            return False
        # One-shot even on a bad response, so a stale reply cannot retry later.
        self._pending.remove(token)
        if self._epochs.get(token.display) != token.epoch:
            return False
        if self._active.get(token.display) != token.generation:
            return False
        try:
            offer = self.offers.snapshot(token.generation)
        except ValueError:
            return False
        if offer.phase not in (Phase.DROPPED, Phase.FINISHED):
            return False
        return offer.published and token.content_id == content_id == offer.content_id

    def invalidate(self, display: str) -> None:
        # Increment even when no owner exists; stale X11 SelectionNotify after
        # a cancellation still cannot match a future ownership cycle.
        self._epochs[display] = self._epochs.get(display, 0) + 1
        self._active.pop(display, None)
        self._pending = {p for p in self._pending if p.display != display}

    def is_owner(self, display: str, generation: int) -> bool:
        return self._active.get(display) == generation
